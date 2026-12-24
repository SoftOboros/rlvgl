#!/usr/bin/env python3
"""ci_lanes.py - Run and check CI compiler-lane membership (CRATES-CI-00 section 5 item 7).

`scripts/ci_lanes.json` is the single record of which set each CI build unit
belongs to: intersection (stable and nightly), nightly-only, quarantine, or
floor (the declared minimum Rust version, CRATES-CI-00 section 15 0.1.35).
Each unit names the workflow file and job that run it. Workflows execute units
through `run`; they never restate the commands. Commands run in the current
directory, so a copy of this runner can drive a frozen source checkout.

    ci_lanes.py run --channel nightly --job build
    ci_lanes.py run --channel stable --set intersection
    ci_lanes.py run --workflow gate-r.yml --channel stable --job gate-r
    ci_lanes.py run --channel floor --job floor
    ci_lanes.py list [--channel stable] [--workflow ci.yml]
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
LANES = Path(__file__).resolve().with_name("ci_lanes.json")
SETS = ("intersection", "nightly-only", "quarantine", "floor")
CHANNELS = ("stable", "nightly", "floor")
DEFAULT_WORKFLOW = "ci.yml"
# Markers of a nightly-only compiler dependency (INV-C8).
NIGHTLY_MARKERS = (
    (re.compile(r"(^|\s)-Z"), "-Z flag"),
    (re.compile(r"\+nightly"), "+nightly toolchain"),
    (re.compile(r"--cfg\s+nightly"), "--cfg nightly"),
    (re.compile(r"build-std"), "build-std"),
    (re.compile(r"RUSTC_BOOTSTRAP"), "RUSTC_BOOTSTRAP"),
)
DIRECT_CARGO = re.compile(r"(^|[\s;&|(])cargo\s")
# Cargo as a command in a shell script; `cargo = ...` in embedded Python is not one.
SCRIPT_CARGO = re.compile(r"(^|[\s;&|(])cargo\s+[^\s=,]")
CARGO_COMMAND = re.compile(r"[\s;&|(]?cargo\s+(?:[+-]\S*\s+)*(?P<command>[a-z][\w-]*)")
WHOLE_SCRIPT = re.compile(r"(?:bash\s+)?(?P<path>scripts/[\w./-]+\.sh)")
SHELL_SCRIPT = re.compile(r"[\w.-]+\.sh\b")
LANE_CALL = re.compile(r"ci_lanes\.py[\"']?\s+run\s+(?P<args>[^\n]*)")
PREPARE = re.compile(r"setup-ci-env\.sh[\"']?\s+prepare\b")
STABLE_FLAG = re.compile(r"--channel\s+stable\b")
# The floor lane installs the declared rust-version instead of a dated cohort.
FLOOR_PREPARE = re.compile(r"msrv_floor\.py[\"']?\s+prepare\b")
# An exact release such as 1.100.0.0 or v1.7.0; a bare channel name is not one.
EXACT_VERSION = re.compile(r"\d+(?:\.\d+){2,}")
ERRATA_REF = re.compile(r"(?P<path>[^#]+)#(?P<id>ERRATA-\d{3})")


def load(path=LANES):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def workflow_of(item):
    """Workflow file basename for a unit or staged entry (units default to ci.yml)."""
    return str(item.get("workflow", DEFAULT_WORKFLOW)).rsplit("/", 1)[-1]


def runs_on(unit, channel):
    """Whether a unit executes on a lane. Quarantine runs on nightly only; floor
    units run only on the floor lane, and only floor units run there."""
    if unit["set"] == "floor" or channel == "floor":
        return unit["set"] == channel
    if unit["set"] == "intersection":
        return True
    return channel == "nightly"


def select(doc, channel, job=None, set_name=None, workflow=None):
    units = [u for u in doc["units"] if runs_on(u, channel)]
    if workflow is not None:
        units = [u for u in units if workflow_of(u) == workflow]
    if job is not None:
        jobs = [job] if isinstance(job, str) else list(job)
        units = [u for u in units if u["job"] in jobs]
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
    path = Path(root) / match["path"]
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


def rust_sources(root):
    """Workspace Rust sources, pruning build output and vendored trees."""
    skip = {"vendor", "lvgl", ".git", "node_modules"}
    for directory, children, files in os.walk(root):
        children[:] = [c for c in children if c not in skip and not c.startswith("target")]
        for name in files:
            if name.endswith(".rs"):
                yield Path(directory) / name


def validate_doc(doc, root=ROOT, deep=True):
    """Membership-record checks. `deep` adds the repository-file checks."""
    errors = []
    root = Path(root)
    if doc.get("schema") != 1:
        errors.append("schema must be 1")
    units = doc.get("units")
    if not isinstance(units, list) or not units:
        return errors + ["units must be a non-empty list"]
    seen, by_id = set(), {}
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
        if not workflow_of(unit).endswith(".yml"):
            errors.append(where + ": workflow must name a .yml file")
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
        if unit.get("set") in ("intersection", "floor"):
            text = "\n".join(list(setup) + list(run) + ["%s=%s" % kv for kv in env.items()])
            found = nightly_markers(text)
            if found:
                errors.append(where + ": %s unit uses nightly-only %s (INV-C8)"
                              % (unit["set"], ", ".join(found)))
        if unit.get("set") == "quarantine":
            if not ERRATA_REF.fullmatch(unit.get("errata") or ""):
                errors.append(where + ": quarantine unit must cite an existing errata entry")
            elif deep:
                status = errata_status(root, unit["errata"])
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
            if not deep:
                continue
            defined = root / str(exclude.get("defined_in", ""))
            pattern = re.compile(r"\bfn\s+%s\s*\(" % re.escape(exclude.get("test", "")))
            if not defined.is_file() or not pattern.search(defined.read_text(encoding="utf-8")):
                errors.append(where + ": defined_in must contain the skipped test")
            else:
                others = [p for p in rust_sources(root)
                          if p.resolve() != defined.resolve()
                          and pattern.search(p.read_text(encoding="utf-8", errors="replace"))]
                if others:
                    errors.append(where + ": test name is not unique; --exact --skip would also "
                                  "drop %s" % ", ".join(str(p.relative_to(root)) for p in others))
    for kind in ("staged", "not_build_units"):
        for entry in doc.get(kind, []):
            if not entry.get("reason") or not entry.get("workflow") or not entry.get("job"):
                errors.append("%s entry %r needs a workflow, a job and a reason" % (kind, entry))
            elif deep and not (root / entry["workflow"]).is_file():
                errors.append("%s entry %r names a missing workflow" % (kind, entry))
    for entry in doc.get("vendor_toolchain", []):
        if not all(isinstance(entry.get(k), str) and entry[k].strip()
                   for k in ("workflow", "job", "toolchain", "reason")):
            errors.append("vendor_toolchain entry %r needs a workflow, a job, a toolchain and a reason" % entry)
        elif not EXACT_VERSION.search(entry["toolchain"]):
            errors.append("vendor_toolchain entry %r needs an exact toolchain version" % entry)
        elif deep and not (root / entry["workflow"]).is_file():
            errors.append("vendor_toolchain entry %r names a missing workflow" % entry)
    sets_by_job = {}
    for item in units:
        sets_by_job.setdefault((workflow_of(item), item.get("job")), set()).add(item.get("set"))
    for (workflow, job_id), sets in sorted(sets_by_job.items(), key=str):
        if len(sets) > 1:
            errors.append("%s/%s: mixes %s units; one job holds one set so its check can be "
                          "required or advisory" % (workflow, job_id, " and ".join(sorted(sets))))
    return errors


def step_texts(job):
    return [step.get("run", "") for step in job.get("steps", []) if isinstance(step, dict)]


def uncommented(text):
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))


def compiles(text):
    """Whether shell text runs a Cargo command that may compile. An unknown command counts."""
    for line in re.sub(r"\\\n", " ", uncommented(text)).splitlines():
        if line.split(None, 1)[:1] in (["echo"], ["printf"]):
            continue
        for match in SCRIPT_CARGO.finditer(line):
            command = CARGO_COMMAND.match(line, match.start())
            command = command and command["command"]
            packs = command in ("package", "publish") and re.search(r"\s--(no-verify|list)\b", line)
            if command not in ("metadata", "fmt") and not packs:
                return True
    return False


def cargo_scripts(texts, root):
    """Shell scripts through which steps reach Cargo (CRATES-CI-00 section 15 0.1.48).

    Follows each `.sh` file under `scripts/` that a step names, whether it runs, sources
    or copies it, and those that such a script names in turn. Does not follow Python,
    `make`, `uses:` actions or scripts kept elsewhere.
    """
    paths = {}
    for path in sorted((Path(root) / "scripts").rglob("*.sh")):
        paths.setdefault(path.name, []).append(path)
    found, seen = [], set()
    queue = [name for text in texts for name in SHELL_SCRIPT.findall(uncommented(text))]
    while queue:
        name = queue.pop(0)
        if name in seen:
            continue
        seen.add(name)
        for path in paths.get(name, []):
            body = uncommented(path.read_text(encoding="utf-8"))
            if SCRIPT_CARGO.search(body):
                found.append(path.relative_to(root).as_posix())
            queue += SHELL_SCRIPT.findall(body)
    return found


def installs(job, toolchain):
    """Whether the job's actions and their inputs name every exact version of a toolchain."""
    named = set()
    for step in job.get("steps", []):
        if isinstance(step, dict) and step.get("uses"):
            values = [step["uses"]] + list((step.get("with") or {}).values())
            named.update(v for text in values for v in EXACT_VERSION.findall(str(text)))
    return set(EXACT_VERSION.findall(toolchain)) <= named


MATRIX_REF = re.compile(r"^[\"']?\$\{\{\s*matrix\.(?P<key>[A-Za-z0-9_-]+)\s*\}\}[\"']?$")


def parse_lane_args(text):
    """Parse a runner call; `--job "${{ matrix.job }}"` yields a matrix reference."""
    text = re.sub(r"\$\{\{\s*([^}]*?)\s*\}\}", lambda m: "${{" + m.group(1).replace(" ", "") + "}}", text)
    tokens = text.split()
    values = {}
    for flag in ("--channel", "--job", "--set", "--workflow"):
        if flag in tokens[:-1]:
            values[flag[2:]] = tokens[tokens.index(flag) + 1]
    values.setdefault("workflow", DEFAULT_WORKFLOW)
    return values


def expand_jobs(call, job):
    """Job names a call selects, expanding a matrix reference from its own job."""
    value = call.get("job")
    match = MATRIX_REF.match(value or "")
    if not match:
        return [value] if value else []
    values = ((job.get("strategy") or {}).get("matrix") or {}).get(match["key"])
    return [str(v) for v in values] if isinstance(values, list) else []


def validate_workflows(doc, load_yaml, root=ROOT):
    """Workflow checks: membership not restated, lanes wired, INV-C9."""
    errors = []
    workflows = {path.name: load_yaml(path.read_text(encoding="utf-8")) or {}
                 for path in sorted((Path(root) / ".github" / "workflows").glob("*.yml"))}
    staged = {(workflow_of(s), s.get("job"))
              for s in doc.get("staged", []) + doc.get("not_build_units", [])}
    not_build = {(workflow_of(s), s.get("job")) for s in doc.get("not_build_units", [])}
    vendor = {(workflow_of(v), v.get("job")): v for v in doc.get("vendor_toolchain", [])}
    units = doc["units"]
    # Scripts a unit runs whole. One run with arguments or variables (DRY_RUN=1) may skip its compile.
    lane_scripts = {match["path"] for u in units if u["set"] in ("intersection", "nightly-only")
                    for match in map(WHOLE_SCRIPT.fullmatch, u["run"]) if match}
    nightly_covered, stable_covered, floor_covered = set(), set(), set()
    for name, document in workflows.items():
        jobs = document.get("jobs") or {}
        for job_id, job in jobs.items():
            if job.get("continue-on-error"):
                errors.append("%s/%s: continue-on-error masks the job result (INV-C9)" % (name, job_id))
            for step in job.get("steps", []):
                if isinstance(step, dict) and step.get("continue-on-error"):
                    errors.append("%s/%s: step continue-on-error (INV-C9)" % (name, job_id))
            texts = step_texts(job)
            for text in texts:
                if re.search(r"\|\|\s*true\b", text):
                    errors.append("%s/%s: `|| true` masks a step (INV-C9)" % (name, job_id))
            prepares = [t for t in texts if PREPARE.search(t)]
            floor_prepares = [t for t in texts if FLOOR_PREPARE.search(t)]
            calls = [parse_lane_args(m["args"]) for t in texts for m in LANE_CALL.finditer(t)]
            exempt = (name, job_id) in staged or (name, "*") in staged
            if prepares and not calls and not exempt:
                errors.append("%s/%s: prepares a compiler but runs no lane units and is not staged"
                              % (name, job_id))
            if (name, job_id) in vendor:
                if calls or prepares or floor_prepares:
                    errors.append("%s/%s: a vendor-toolchain job runs no lane units and prepares no "
                                  "cohort" % (name, job_id))
                if not installs(job, str(vendor[name, job_id].get("toolchain"))):
                    errors.append("%s/%s: does not install the recorded vendor toolchain" % (name, job_id))
            elif not calls and not {(name, job_id), (name, "*")} & not_build:
                through = cargo_scripts(texts, root)
                if through or any(DIRECT_CARGO.search(t) for t in texts):
                    errors.append("%s/%s: invokes cargo%s without lane units or a vendor_toolchain or "
                                  "not_build_units record"
                                  % (name, job_id, " through " + ", ".join(through) if through else ""))
            if (name, job_id) in not_build:
                if any(compiles(t) for t in texts):
                    errors.append("%s/%s: a not_build_units job compiles in a step; run it as a lane unit"
                                  % (name, job_id))
                for script in cargo_scripts(texts, root):
                    if (script not in lane_scripts
                            and compiles((Path(root) / script).read_text(encoding="utf-8"))):
                        errors.append("%s/%s: a not_build_units job compiles through %s, which no lane unit "
                                      "runs" % (name, job_id, script))
            if calls:
                for text in texts:
                    if "ci_lanes.py" in text or "setup-ci-env.sh" in text:
                        continue
                    if DIRECT_CARGO.search(text):
                        errors.append("%s/%s: invokes cargo directly; run it as a lane unit"
                                      % (name, job_id))
            for call in calls:
                channel = call.get("channel")
                if call["workflow"] != name:
                    errors.append("%s/%s: lane call selects --workflow %s; a workflow runs only its "
                                  "own units" % (name, job_id, call["workflow"]))
                    continue
                if channel not in CHANNELS:
                    errors.append("%s/%s: lane call needs --channel %s"
                                  % (name, job_id, "|".join(CHANNELS)))
                    continue
                if channel == "floor":
                    if not floor_prepares or prepares:
                        errors.append("%s/%s: floor lane call needs `msrv_floor.py prepare` and no "
                                      "dated cohort" % (name, job_id))
                    if call.get("job") != job_id:
                        errors.append("%s/%s: floor lane call must select --job %s"
                                      % (name, job_id, job_id))
                    floor_covered.add((name, job_id))
                    continue
                if not any(bool(STABLE_FLAG.search(t)) == (channel == "stable") for t in prepares):
                    errors.append("%s/%s: %s lane call without a %s cohort prepare"
                                  % (name, job_id, channel, channel))
                if channel == "nightly":
                    if call.get("job") != job_id:
                        errors.append("%s/%s: nightly lane call must select --job %s"
                                      % (name, job_id, job_id))
                    nightly_covered.add((name, job_id))
                elif call.get("set") == "intersection":
                    stable_covered.update((name, u["job"]) for u in units
                                          if workflow_of(u) == name and u["set"] == "intersection")
                elif call.get("job"):
                    selected = expand_jobs(call, job)
                    if not selected:
                        errors.append("%s/%s: stable lane call selects no job" % (name, job_id))
                    for target_job in selected:
                        target = [u for u in units if workflow_of(u) == name and u["job"] == target_job]
                        if not target:
                            errors.append("%s/%s: stable lane call selects job %r, which has no units"
                                          % (name, job_id, target_job))
                        if any(u["set"] != "intersection" for u in target):
                            errors.append("%s/%s: stable lane call selects non-intersection units"
                                          % (name, job_id))
                        stable_covered.add((name, target_job))
    for unit in units:
        key = (workflow_of(unit), unit["job"])
        if key[0] not in workflows:
            errors.append("unit %r names workflow %s, which does not exist" % (unit["id"], key[0]))
            continue
        if unit["job"] not in (workflows[key[0]].get("jobs") or {}):
            errors.append("units name job %r, which %s does not define" % (unit["job"], key[0]))
            continue
        if unit["set"] == "floor":
            if key not in floor_covered:
                errors.append("%s/%s: floor units of this job never run on the floor lane" % key)
            continue
        if key not in nightly_covered:
            errors.append("%s/%s: units of this job never run on the nightly lane" % key)
        if unit["set"] == "intersection" and key not in stable_covered:
            errors.append("%s: no stable lane runs the intersection set (unit %r)" % (key[0], unit["id"]))
    for workflow, job_id in sorted(staged, key=str):
        if workflow not in workflows:
            errors.append("staged workflow %s does not exist" % workflow)
        elif job_id != "*" and job_id not in (workflows[workflow].get("jobs") or {}):
            errors.append("staged job %s/%s does not exist" % (workflow, job_id))
    for workflow, job_id in sorted(vendor, key=str):
        if job_id not in (workflows.get(workflow, {}).get("jobs") or {}):
            errors.append("vendor-toolchain job %s/%s does not exist" % (workflow, job_id))
    return sorted(set(errors), key=errors.index)


def yaml_loader():
    import yaml  # PyYAML is declared in requirements.txt for workflow checks.
    return lambda text: yaml.safe_load(text)


def execute(units, channel, cwd=None, fail_fast=False):
    grouped = os.environ.get("GITHUB_ACTIONS") == "true"
    cwd = Path(cwd or Path.cwd())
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
                                    cwd=cwd, env=env, check=False).returncode
            if status:
                break
        if grouped:
            print("::endgroup::", flush=True)
        if status:
            note = " (quarantine, %s)" % unit["errata"] if unit["set"] == "quarantine" else ""
            print(("::error::" if grouped else "FAILED: ") + "%s exited %d%s" % (unit["id"], status, note),
                  flush=True)
        results.append((unit, status))
        if status and fail_fast:
            break
    print("\nLane summary (%s):" % channel)
    for unit, status in results:
        print("  %-26s %-13s %s" % (unit["id"], unit["set"], "ok" if not status else "FAILED (%d)" % status))
    for unit in units[len(results):]:
        print("  %-26s %-13s %s" % (unit["id"], unit["set"], "not run (fail-fast)"))
    return 1 if any(status for _, status in results) else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    sub = parser.add_subparsers(dest="mode", required=True)
    run = sub.add_parser("run")
    run.add_argument("--channel", choices=CHANNELS, required=True)
    run.add_argument("--workflow", default=DEFAULT_WORKFLOW)
    run.add_argument("--fail-fast", action="store_true",
                     help="stop at the first failing unit (local entry-point scripts)")
    group = run.add_mutually_exclusive_group(required=True)
    group.add_argument("--job", action="append", help="repeatable; units keep record order")
    group.add_argument("--set", dest="set_name", choices=SETS)
    listing = sub.add_parser("list")
    listing.add_argument("--channel", choices=CHANNELS)
    listing.add_argument("--workflow")
    sub.add_parser("check")
    args = parser.parse_args(argv)
    doc = load()
    if args.mode == "check":
        errors = validate_doc(doc) + validate_workflows(doc, yaml_loader())
    else:
        errors = validate_doc(doc, Path.cwd(), deep=False)
    if errors:
        print("ci_lanes.json refused:\n  " + "\n  ".join(errors), file=sys.stderr)
        return 2
    if args.mode == "check":
        print("ci lanes: %d units, %d staged entries, invariants hold" %
              (len(doc["units"]), len(doc.get("staged", []))))
        return 0
    if args.mode == "list":
        for unit in select(doc, args.channel or "nightly", workflow=args.workflow):
            print("%-26s %-13s %-30s %s" % (unit["id"], unit["set"],
                                            workflow_of(unit) + "/" + unit["job"], " && ".join(unit["run"])))
        return 0
    cohort = os.environ.get("RLVGL_COHORT_CHANNEL")
    if cohort and cohort != args.channel:
        print("Prepared %s cohort cannot run the %s lane" % (cohort, args.channel), file=sys.stderr)
        return 2
    units = select(doc, args.channel, job=args.job, set_name=args.set_name, workflow=args.workflow)
    if not units:
        print("No lane units selected for %s" % vars(args), file=sys.stderr)
        return 2
    return execute(units, args.channel, fail_fast=args.fail_fast)


if __name__ == "__main__":
    sys.exit(main())
