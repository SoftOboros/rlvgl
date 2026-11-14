#!/usr/bin/env python3
"""ci_lanes.py - Run and check CI compiler-lane membership (CRATES-CI-00 section 5 item 7).

`scripts/ci_lanes.json` is the single record of which set each CI build unit
belongs to: intersection (stable and nightly), nightly-only, or quarantine.
Workflows execute units through `run`; they never restate the commands.

    ci_lanes.py run --channel nightly --job build
    ci_lanes.py run --channel stable --set intersection
    ci_lanes.py list [--channel stable]
    ci_lanes.py check            # membership and workflow invariants (needs PyYAML)
"""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
LANES = ROOT / "scripts" / "ci_lanes.json"
WORKFLOWS = ROOT / ".github" / "workflows"
CI = WORKFLOWS / "ci.yml"
SETS = ("intersection", "nightly-only", "quarantine")
CHANNELS = ("stable", "nightly")
# Markers of a nightly-only compiler dependency (INV-C8).
NIGHTLY_MARKERS = (
    (re.compile(r"(^|\s)-Z"), "-Z flag"),
    (re.compile(r"\+nightly"), "+nightly toolchain"),
    (re.compile(r"--cfg\s+nightly"), "--cfg nightly"),
    (re.compile(r"build-std"), "build-std"),
    (re.compile(r"RUSTC_BOOTSTRAP"), "RUSTC_BOOTSTRAP"),
)
DIRECT_CARGO = re.compile(r"(^|[\s;&|(])cargo\s")
LANE_CALL = re.compile(r"ci_lanes\.py\s+run\s+(?P<args>[^\n]*)")
ERRATA_REF = re.compile(r"(?P<path>[^#]+)#(?P<id>ERRATA-\d{3})")


def load(path=LANES):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def runs_on(unit, channel):
    """Whether a unit executes on a lane. Quarantine runs on nightly only."""
    if unit["set"] == "intersection":
        return True
    return channel == "nightly"


def select(doc, channel, job=None, set_name=None):
    units = [u for u in doc["units"] if runs_on(u, channel)]
    if job is not None:
        units = [u for u in units if u["job"] == job]
    if set_name is not None:
        units = [u for u in units if u["set"] == set_name]
    return units


def nightly_markers(text):
    return [label for pattern, label in NIGHTLY_MARKERS if pattern.search(text)]


def errata_status(root, ref):
    """Return the status line of an errata entry, or None when absent."""
    match = ERRATA_REF.fullmatch(ref or "")
    if not match:
        return None
    path = root / match["path"]
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").splitlines()
    heading = "## " + match["id"] + " "
    for index, line in enumerate(lines):
        if line.startswith(heading):
            for follow in lines[index + 1:index + 12]:
                if follow.startswith("**Status:**"):
                    return follow
            return ""
    return None


def validate_doc(doc, root=ROOT):
    """Membership-record checks that need no workflow parser."""
    errors = []
    if doc.get("schema") != 1:
        errors.append("schema must be 1")
    units = doc.get("units")
    if not isinstance(units, list) or not units:
        return errors + ["units must be a non-empty list"]
    seen = set()
    by_id = {}
    for unit in units:
        uid = unit.get("id")
        where = "unit %r" % uid
        if not isinstance(uid, str) or not uid:
            errors.append("unit without id")
            continue
        if uid in seen:
            errors.append(where + ": duplicate id")
        seen.add(uid)
        by_id[uid] = unit
        if unit.get("set") not in SETS:
            errors.append(where + ": set must be one of %s" % ", ".join(SETS))
        if not isinstance(unit.get("job"), str) or not unit["job"]:
            errors.append(where + ": job is required")
        run = unit.get("run")
        if not isinstance(run, list) or not run or not all(isinstance(c, str) and c for c in run):
            errors.append(where + ": run must be a non-empty list of commands")
            run = []
        setup = unit.get("setup", [])
        if not isinstance(setup, list) or not all(isinstance(c, str) and c for c in setup):
            errors.append(where + ": setup must be a list of commands")
            setup = []
        env = unit.get("env", {})
        if not isinstance(env, dict) or not all(isinstance(k, str) and isinstance(v, str)
                                                for k, v in env.items()):
            errors.append(where + ": env must map strings to strings")
            env = {}
        feature = unit.get("nightly_feature")
        if unit.get("set") == "nightly-only":
            if not isinstance(feature, str) or not feature.strip():
                errors.append(where + ": nightly-only unit must name its nightly feature (INV-C8)")
        elif feature is not None:
            errors.append(where + ": only nightly-only units name a nightly feature")
        if unit.get("set") == "intersection":
            text = "\n".join(list(setup) + list(run) + ["%s=%s" % kv for kv in env.items()])
            found = nightly_markers(text)
            if found:
                errors.append(where + ": intersection unit uses nightly-only %s (INV-C8)"
                              % ", ".join(found))
        if unit.get("set") == "quarantine":
            status = errata_status(root, unit.get("errata"))
            if status is None:
                errors.append(where + ": quarantine unit must cite an existing errata entry")
            elif "\U0001F7E2" in status:
                errors.append(where + ": cited errata is resolved; leave quarantine")
        elif "errata" in unit:
            errors.append(where + ": only quarantine units cite errata")
    for unit in units:
        for exclude in unit.get("excludes", []):
            where = "unit %r exclude %r" % (unit.get("id"), exclude.get("test"))
            cover = by_id.get(exclude.get("covered_by"))
            if cover is None or not runs_on(cover, "nightly"):
                errors.append(where + ": covered_by must name a unit that runs")
            defined = root / str(exclude.get("defined_in", ""))
            name = exclude.get("test", "")
            pattern = re.compile(r"\bfn\s+%s\s*\(" % re.escape(name))
            if not defined.is_file() or not pattern.search(defined.read_text(encoding="utf-8")):
                errors.append(where + ": defined_in must contain the skipped test")
            else:
                others = [p for p in rust_sources(root)
                          if p.resolve() != defined.resolve()
                          and pattern.search(p.read_text(encoding="utf-8", errors="replace"))]
                if others:
                    errors.append(where + ": test name is not unique; --exact --skip would also "
                                  "drop %s" % ", ".join(str(p.relative_to(root)) for p in others))
    for staged in doc.get("staged", []):
        if not (root / staged.get("workflow", "")).is_file() or not staged.get("reason"):
            errors.append("staged entry %r needs an existing workflow and a reason" % staged)
    return errors


def rust_sources(root):
    """Workspace Rust sources, pruning build output and vendored trees."""
    skip = {"vendor", "lvgl", ".git", "node_modules"}
    for directory, children, files in os.walk(root):
        children[:] = [c for c in children if c not in skip and not c.startswith("target")]
        for name in files:
            if name.endswith(".rs"):
                yield Path(directory) / name


def step_texts(job):
    return [step.get("run", "") for step in job.get("steps", []) if isinstance(step, dict)]


def parse_lane_args(text):
    tokens = text.split()
    values = {}
    for flag in ("--channel", "--job", "--set"):
        if flag in tokens[:-1]:
            values[flag[2:]] = tokens[tokens.index(flag) + 1]
    return values


def validate_workflows(doc, load_yaml, root=ROOT):
    """Workflow checks: membership not restated, lanes wired, INV-C9."""
    errors = []
    workflows = {path.name: load_yaml(path.read_text(encoding="utf-8"))
                 for path in sorted((root / ".github" / "workflows").glob("*.yml"))}
    for name, document in workflows.items():
        for job_id, job in (document.get("jobs") or {}).items():
            if job.get("continue-on-error"):
                errors.append("%s/%s: continue-on-error masks the job result (INV-C9)" % (name, job_id))
            for step in job.get("steps", []):
                if isinstance(step, dict) and step.get("continue-on-error"):
                    errors.append("%s/%s: step continue-on-error (INV-C9)" % (name, job_id))
            for text in step_texts(job):
                if re.search(r"\|\|\s*true\b", text):
                    errors.append("%s/%s: `|| true` masks a step (INV-C9)" % (name, job_id))
    ci = workflows.get("ci.yml", {})
    jobs = ci.get("jobs", {})
    staged = {(s["workflow"].rsplit("/", 1)[-1], s["job"]) for s in doc.get("staged", [])}
    unit_jobs = {u["job"] for u in doc["units"]}
    nightly_jobs, stable_sets = set(), set()
    for job_id, job in jobs.items():
        texts = step_texts(job)
        prepares = [t for t in texts if re.search(r"setup-ci-env\.sh[\"']?\s+prepare\b", t)]
        calls = [parse_lane_args(m["args"]) for t in texts for m in LANE_CALL.finditer(t)]
        if prepares and not calls and ("ci.yml", job_id) not in staged:
            errors.append("ci.yml/%s: prepares a compiler but runs no lane units and is not staged" % job_id)
        if calls:
            for text in texts:
                if "ci_lanes.py" in text or "setup-ci-env.sh" in text:
                    continue
                if DIRECT_CARGO.search(text):
                    errors.append("ci.yml/%s: invokes cargo directly; run it as a lane unit" % job_id)
        for call in calls:
            channel = call.get("channel")
            if channel not in CHANNELS:
                errors.append("ci.yml/%s: lane call needs --channel stable|nightly" % job_id)
                continue
            lane_prepare = [t for t in prepares if ("--channel stable" in t) == (channel == "stable")]
            if not lane_prepare:
                errors.append("ci.yml/%s: %s lane call without a %s cohort prepare" % (job_id, channel, channel))
            if channel == "nightly":
                if call.get("job") != job_id:
                    errors.append("ci.yml/%s: nightly lane call must select --job %s" % (job_id, job_id))
                nightly_jobs.add(job_id)
            else:
                stable_sets.add(call.get("set"))
    for job_id in sorted(unit_jobs - set(jobs)):
        errors.append("units name job %r, which ci.yml does not define" % job_id)
    for job_id in sorted(unit_jobs - nightly_jobs):
        errors.append("ci.yml/%s: units of this job never run on the nightly lane" % job_id)
    # PCDN-45 (a): a job's required/advisory status must follow from one set.
    sets_by_job = {}
    for item in doc["units"]:
        sets_by_job.setdefault(item["job"], set()).add(item["set"])
    for job_id, sets in sorted(sets_by_job.items()):
        if len(sets) > 1:
            errors.append("ci.yml/%s: mixes %s units; one job holds one set so its check can be "
                          "required or advisory" % (job_id, " and ".join(sorted(sets))))
    if "intersection" not in stable_sets:
        errors.append("ci.yml: no stable lane runs the intersection set")
    for workflow, job_id in staged:
        if workflow not in workflows:
            errors.append("staged workflow %s does not exist" % workflow)
        elif job_id != "*" and job_id not in (workflows[workflow].get("jobs") or {}):
            errors.append("staged job %s/%s does not exist" % (workflow, job_id))
    return errors


def yaml_loader():
    import yaml  # PyYAML is declared in requirements.txt for workflow checks.
    return lambda text: yaml.safe_load(text)


def execute(units, channel, root=ROOT):
    grouped = os.environ.get("GITHUB_ACTIONS") == "true"
    results = []
    for unit in units:
        label = "%s [%s, %s lane]" % (unit["id"], unit["set"], channel)
        print(("::group::" if grouped else "==> ") + label, flush=True)
        if unit["set"] == "quarantine":
            print("quarantine member; failure is expected while %s is open" % unit["errata"], flush=True)
        env = os.environ.copy()
        env.update(unit.get("env", {}))
        status = 0
        for command in unit.get("setup", []) + unit["run"]:
            print("+ " + command, flush=True)
            status = subprocess.run(["bash", "-c", "set -euo pipefail; " + command],
                                    cwd=root, env=env, check=False).returncode
            if status:
                break
        if grouped:
            print("::endgroup::", flush=True)
        if status:
            note = " (quarantine, %s)" % unit["errata"] if unit["set"] == "quarantine" else ""
            print(("::error::" if grouped else "FAILED: ") + "%s exited %d%s" % (unit["id"], status, note),
                  flush=True)
        results.append((unit, status))
    print("\nLane summary (%s):" % channel)
    for unit, status in results:
        print("  %-26s %-13s %s" % (unit["id"], unit["set"], "ok" if not status else "FAILED (%d)" % status))
    return 1 if any(status for _, status in results) else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    sub = parser.add_subparsers(dest="mode", required=True)
    run = sub.add_parser("run")
    run.add_argument("--channel", choices=CHANNELS, required=True)
    group = run.add_mutually_exclusive_group(required=True)
    group.add_argument("--job")
    group.add_argument("--set", dest="set_name", choices=SETS)
    listing = sub.add_parser("list")
    listing.add_argument("--channel", choices=CHANNELS)
    sub.add_parser("check")
    args = parser.parse_args(argv)
    doc = load()
    errors = validate_doc(doc)
    if args.mode == "check":
        errors += validate_workflows(doc, yaml_loader())
    if errors:
        print("ci_lanes.json refused:\n  " + "\n  ".join(errors), file=sys.stderr)
        return 2
    if args.mode == "check":
        print("ci lanes: %d units, %d staged entries, invariants hold" %
              (len(doc["units"]), len(doc.get("staged", []))))
        return 0
    if args.mode == "list":
        for unit in doc["units"]:
            if args.channel and not runs_on(unit, args.channel):
                continue
            print("%-26s %-13s %-24s %s" % (unit["id"], unit["set"], unit["job"], " && ".join(unit["run"])))
        return 0
    cohort = os.environ.get("RLVGL_COHORT_CHANNEL")
    if cohort and cohort != args.channel:
        print("Prepared %s cohort cannot run the %s lane" % (cohort, args.channel), file=sys.stderr)
        return 2
    units = select(doc, args.channel, job=args.job, set_name=args.set_name)
    if not units:
        print("No lane units selected for %s" % vars(args), file=sys.stderr)
        return 2
    return execute(units, args.channel)


if __name__ == "__main__":
    sys.exit(main())
