"""test_ci_lanes.py - Controls for CI compiler-lane membership (CRATES-CI-00 section 5 item 7).

Checks the real `scripts/ci_lanes.json` and workflows, and proves each guard can
fail with a mutated copy (negative controls). Runs no compiler. Needs PyYAML.
"""
import copy
import importlib.util
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock

import yaml

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("ci_lanes", ROOT / "scripts" / "ci_lanes.py")
lanes = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(lanes)
LOAD_YAML = yaml.safe_load


def unit(doc, uid):
    return next(u for u in doc["units"] if u["id"] == uid)


class MembershipRecordTests(unittest.TestCase):
    def setUp(self):
        self.doc = lanes.load()

    def assertRefused(self, doc, fragment, root=ROOT):
        errors = lanes.validate_doc(doc, root)
        self.assertTrue(any(fragment in e for e in errors),
                        "expected %r in %r" % (fragment, errors))

    def test_real_record_is_valid(self):
        self.assertEqual(lanes.validate_doc(self.doc), [])

    def test_every_unit_in_exactly_one_set(self):
        ids = [u["id"] for u in self.doc["units"]]
        self.assertEqual(len(ids), len(set(ids)))
        for u in self.doc["units"]:
            self.assertIn(u["set"], lanes.SETS)
        doc = copy.deepcopy(self.doc)
        doc["units"].append(copy.deepcopy(doc["units"][0]))
        self.assertRefused(doc, "duplicate id")
        doc = copy.deepcopy(self.doc)
        doc["units"][0]["set"] = "beta"
        self.assertRefused(doc, "set must be one of")

    def test_nightly_only_must_name_its_feature(self):
        doc = copy.deepcopy(self.doc)
        del unit(doc, "host-docs")["nightly_feature"]
        self.assertRefused(doc, "must name its nightly feature")
        doc = copy.deepcopy(self.doc)
        unit(doc, "host-clippy")["nightly_feature"] = "none"
        self.assertRefused(doc, "only nightly-only units name")

    def test_intersection_units_use_no_nightly_feature(self):
        for text in ("cargo +nightly build", "cargo build -Zbuild-std=core",
                     "RUSTDOCFLAGS=--cfg nightly cargo doc", "RUSTC_BOOTSTRAP=1 cargo build"):
            with self.subTest(text=text):
                doc = copy.deepcopy(self.doc)
                unit(doc, "host-build")["run"] = [text]
                self.assertRefused(doc, "INV-C8")
        doc = copy.deepcopy(self.doc)
        unit(doc, "host-build")["env"] = {"RUSTDOCFLAGS": "--cfg nightly"}
        self.assertRefused(doc, "INV-C8")

    # The real record has no quarantine member since CRATES-CI-00 section 15 0.1.51,
    # so the quarantine controls make their own unit and their own errata entry.
    QUARANTINE = {"id": "synthetic-quarantine", "set": "quarantine", "job": "synthetic-quarantine",
                  "run": ["exit 3"], "errata": "docs/synthetic/ERRATA.md#ERRATA-901"}

    def quarantine_errors(self, status, **changes):
        """Errors about one synthetic quarantine unit added to the real record.

        `status` is the status line of its errata entry; None leaves the entry out.
        A change set to None removes that key from the unit.
        """
        member = dict(self.QUARANTINE, **changes)
        doc = copy.deepcopy(self.doc)
        doc["units"].append({k: v for k, v in member.items() if v is not None})
        with tempfile.TemporaryDirectory() as temp:
            log = Path(temp) / "docs/synthetic/ERRATA.md"
            log.parent.mkdir(parents=True)
            entry = "" if status is None else "\n## ERRATA-901 \u2014 synthetic\n\n**Status:** %s\n" % status
            log.write_text("# ERRATA\n" + entry, encoding="utf-8")
            return [e for e in lanes.validate_doc(doc, temp) if "synthetic-quarantine" in e]

    def test_quarantine_cites_an_open_errata_entry(self):
        for status in ("\U0001F7E1 diagnosed", "\U0001F534 open"):
            self.assertEqual(self.quarantine_errors(status), [], status)
        for label, errors in (
                ("no such entry", self.quarantine_errors(None)),
                ("no errata key", self.quarantine_errors("\U0001F7E1 diagnosed", errata=None)),
                ("no entry id", self.quarantine_errors("\U0001F7E1 diagnosed",
                                                       errata="docs/synthetic/ERRATA.md"))):
            with self.subTest(label=label):
                self.assertEqual(errors, ["unit 'synthetic-quarantine': quarantine unit must cite an "
                                          "existing errata entry"])
        self.assertEqual(self.quarantine_errors("\U0001F7E2 resolved"),
                         ["unit 'synthetic-quarantine': cited errata is resolved; leave quarantine"])

    def test_only_quarantine_units_cite_errata(self):
        self.assertEqual(self.quarantine_errors("\U0001F7E1 diagnosed", set="intersection", run=["true"]),
                         ["unit 'synthetic-quarantine': only quarantine units cite errata"])

    def test_quarantine_failure_is_reported(self):
        # INV-C9: a quarantine unit runs with its real exit status.
        with tempfile.TemporaryDirectory() as temp, mock.patch("sys.stdout"):
            self.assertEqual(lanes.execute([dict(self.QUARANTINE)], "nightly", cwd=temp), 1)
            self.assertEqual(lanes.execute([dict(self.QUARANTINE, run=["true"])], "nightly", cwd=temp), 0)

    def test_skipped_test_is_unique_and_covered(self):
        doc = copy.deepcopy(self.doc)
        unit(doc, "host-test")["excludes"][0]["covered_by"] = "no-such-unit"
        self.assertRefused(doc, "covered_by must name")
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            shutil.copytree(ROOT / "platform/tests", root / "platform/tests")
            shutil.copytree(ROOT / "docs/crates-ci", root / "docs/crates-ci")
            shutil.copytree(ROOT / ".github/workflows", root / ".github/workflows")
            self.assertEqual(lanes.validate_doc(self.doc, root), [])
            (root / "core/tests").mkdir(parents=True)
            (root / "core/tests/other.rs").write_text("#[test]\nfn ui() {}\n")
            self.assertRefused(self.doc, "test name is not unique", root)

    def test_lane_selection(self):
        real = {s: [u for u in self.doc["units"] if u["set"] == s] for s in lanes.SETS}
        self.assertTrue(all(real[s] for s in lanes.SETS if s != "quarantine"))
        doc = copy.deepcopy(self.doc)
        doc["units"].append(dict(self.QUARANTINE))
        stable = {u["id"] for u in lanes.select(doc, "stable")}
        nightly = {u["id"] for u in lanes.select(doc, "nightly")}
        by_set = {s: {u["id"] for u in doc["units"] if u["set"] == s} for s in lanes.SETS}
        floor = {u["id"] for u in lanes.select(doc, "floor")}
        self.assertEqual(stable, by_set["intersection"])
        self.assertEqual(nightly, {u["id"] for u in doc["units"]} - by_set["floor"])
        self.assertEqual(floor, by_set["floor"])
        self.assertFalse(stable & (by_set["nightly-only"] | by_set["quarantine"]))
        self.assertEqual(by_set["quarantine"], {"synthetic-quarantine"})
        self.assertIn("synthetic-quarantine", nightly)
        self.assertTrue(all(by_set[s] for s in lanes.SETS))

    def test_floor_units_use_no_nightly_feature(self):
        doc = copy.deepcopy(self.doc)
        unit(doc, "floor-platform-board")["run"] = ["cargo +nightly check -p rlvgl-platform"]
        self.assertRefused(doc, "floor unit uses nightly-only")

    def test_repeated_jobs_keep_record_order(self):
        picked = lanes.select(self.doc, "nightly", job=["nightly-only", "precommit"],
                              workflow="gate-p-shards.yml")
        order = [u["id"] for u in self.doc["units"] if u in picked]
        self.assertEqual([u["id"] for u in picked], order)
        self.assertEqual(picked[0]["id"], "gate-p-fmt", "formatting stays first, as in pre-commit.sh")
        self.assertEqual({u["job"] for u in picked}, {"nightly-only", "precommit"})
        stable = lanes.select(self.doc, "stable", job=["nightly-only", "precommit"],
                              workflow="gate-p-shards.yml")
        self.assertTrue(stable and all(u["job"] == "precommit" for u in stable))

    def test_fail_fast_stops_at_first_failure(self):
        with tempfile.TemporaryDirectory() as temp:
            units = [{"id": "a", "set": "intersection", "run": ["exit 3"]},
                     {"id": "b", "set": "intersection", "run": ["touch ran-b"]}]
            with mock.patch("sys.stdout"):
                self.assertEqual(lanes.execute(units, "stable", cwd=temp, fail_fast=True), 1)
            self.assertFalse((Path(temp) / "ran-b").exists())
            with mock.patch("sys.stdout"):
                self.assertEqual(lanes.execute(units, "stable", cwd=temp), 1)
            self.assertTrue((Path(temp) / "ran-b").exists())

    def test_runner_refuses_mismatched_cohort(self):
        with mock.patch.dict(os.environ, {"RLVGL_COHORT_CHANNEL": "nightly"}), \
             mock.patch.object(lanes, "execute", side_effect=AssertionError("must not run")):
            self.assertEqual(lanes.main(["run", "--channel", "stable", "--set", "intersection"]), 2)


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.doc = lanes.load()
        self.temp = tempfile.TemporaryDirectory(prefix="rlvgl-lanes-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        shutil.copytree(ROOT / ".github/workflows", self.root / ".github/workflows")
        for script in (ROOT / "scripts").rglob("*.sh"):
            target = self.root / script.relative_to(ROOT)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(script, target)
        self.ci = self.root / ".github/workflows/ci.yml"

    def errors(self, doc=None):
        return lanes.validate_workflows(doc or self.doc, LOAD_YAML, self.root)

    def mutate(self, old, new):
        text = self.ci.read_text(encoding="utf-8")
        self.assertEqual(text.count(old), 1, old)
        self.ci.write_text(text.replace(old, new), encoding="utf-8")

    def assertRefused(self, fragment, doc=None):
        errors = self.errors(doc)
        self.assertTrue(any(fragment in e for e in errors), "expected %r in %r" % (fragment, errors))

    def test_real_workflows_hold(self):
        self.assertEqual(lanes.validate_workflows(self.doc, LOAD_YAML, ROOT), [])

    # INV-C9 controls. Their subject is the firmware job; the fatfs job that first
    # carried both masks was removed under CRATES-CI-00 section 15 0.1.51.
    FIRMWARE_CALL = "python3 scripts/ci_lanes.py run --channel nightly --job stm32h747i-disco"

    def test_masked_results_are_refused(self):
        self.mutate("  stm32h747i-disco:\n    needs: nightly-cohort\n",
                    "  stm32h747i-disco:\n    needs: nightly-cohort\n    continue-on-error: true\n")
        self.assertRefused("ci.yml/stm32h747i-disco: continue-on-error masks the job result (INV-C9)")

    def test_masked_step_is_refused(self):
        self.mutate("        run: " + self.FIRMWARE_CALL + "\n",
                    "        run: " + self.FIRMWARE_CALL + "\n        continue-on-error: true\n")
        self.assertRefused("ci.yml/stm32h747i-disco: step continue-on-error (INV-C9)")

    def test_or_true_is_refused(self):
        self.mutate(self.FIRMWARE_CALL + "\n", self.FIRMWARE_CALL + " || true\n")
        self.assertRefused("ci.yml/stm32h747i-disco: `|| true` masks a step (INV-C9)")

    def test_membership_is_not_restated(self):
        self.mutate("      - name: Nightly lane units (scripts/ci_lanes.json)\n"
                    "        run: python3 scripts/ci_lanes.py run --channel nightly --job chipdb\n",
                    "      - name: Nightly lane units (scripts/ci_lanes.json)\n"
                    "        run: python3 scripts/ci_lanes.py run --channel nightly --job chipdb\n"
                    "      - run: cargo build -p rlvgl-chips-stm\n")
        self.assertRefused("invokes cargo directly")

    def test_every_unit_job_runs_on_nightly(self):
        doc = copy.deepcopy(self.doc)
        unit(doc, "boards-afdb")["job"] = "stable"
        self.assertRefused("never run on the nightly lane", doc)
        doc = copy.deepcopy(self.doc)
        unit(doc, "boards-afdb")["job"] = "no-such-job"
        self.assertRefused("which ci.yml does not define", doc)

    def test_one_set_per_job(self):
        doc = copy.deepcopy(self.doc)
        unit(doc, "host-docs")["job"] = "build"
        errors = lanes.validate_doc(doc)
        self.assertTrue(any("mixes intersection and nightly-only units" in e for e in errors), errors)

    def test_nightly_call_selects_its_own_job(self):
        self.mutate("python3 scripts/ci_lanes.py run --channel nightly --job boards",
                    "python3 scripts/ci_lanes.py run --channel nightly --job chipdb")
        self.assertRefused("nightly lane call must select --job boards")

    MATRIX = "        job: [build, stm32h747i-disco, chipdb, boards]"

    def test_stable_lane_must_exist(self):
        self.mutate(self.MATRIX, "        job: [build, stm32h747i-disco, chipdb]")
        self.assertRefused("ci.yml: no stable lane runs the intersection set (unit 'boards-afdb')")

    def test_stable_matrix_selects_only_intersection_jobs(self):
        self.mutate(self.MATRIX, "        job: [build, stm32h747i-disco, chipdb, boards, nightly-only]")
        self.assertRefused("ci.yml/stable: stable lane call selects non-intersection units")

    def test_stable_matrix_jobs_must_have_units(self):
        self.mutate(self.MATRIX, "        job: [build, stm32h747i-disco, chipdb, boards, no-such-job]")
        self.assertRefused("selects job 'no-such-job', which has no units")

    def test_stable_lane_needs_stable_cohort(self):
        self.mutate("bash scripts/setup-ci-env.sh prepare --channel stable",
                    "bash scripts/setup-ci-env.sh prepare")
        self.assertRefused("stable lane call without a stable cohort")

    def test_unlisted_compiler_job_is_refused(self):
        shards = self.root / ".github/workflows/gate-p-shards.yml"
        text = shards.read_text(encoding="utf-8")
        call = ('python3 "$RUNNER_TEMP/rlvgl-gate-tools/ci_lanes.py" run --workflow gate-p-shards.yml '
                '--channel nightly --job precommit')
        self.assertEqual(text.count(call), 1)
        shards.write_text(text.replace(call, "echo lane units removed"), encoding="utf-8")
        self.assertRefused("gate-p-shards.yml/precommit: prepares a compiler but runs no lane units")
        self.assertRefused("gate-p-shards.yml/precommit: units of this job never run on the nightly lane")
        shards.write_text(text, encoding="utf-8")
        doc = copy.deepcopy(self.doc)
        doc["not_build_units"] = []
        self.assertRefused("gate-p-shards.yml/stage: prepares a compiler but runs no lane units", doc)

    def test_lane_calls_stay_in_their_workflow(self):
        path = self.root / ".github/workflows/gate-r.yml"
        text = path.read_text(encoding="utf-8")
        old = "run --workflow gate-r.yml --channel stable --job gate-r"
        self.assertEqual(text.count(old), 1)
        path.write_text(text.replace(old, "run --workflow ci.yml --channel stable --set intersection"),
                        encoding="utf-8")
        self.assertRefused("a workflow runs only its own units")
        self.assertRefused("gate-r.yml: no stable lane runs the intersection set")

    def test_stable_call_selects_only_intersection_units(self):
        doc = copy.deepcopy(self.doc)
        for item in doc["units"]:
            if item.get("workflow") == "gate-r.yml":
                item["set"] = "nightly-only"
                item["nightly_feature"] = "fixture"
        self.assertRefused("stable lane call selects non-intersection units", doc)

    FLOOR_CALL = "python3 scripts/ci_lanes.py run --channel floor --job floor"
    FLOOR_PREPARE = "        run: python3 scripts/msrv_floor.py prepare\n"

    def test_floor_lane_needs_floor_prepare(self):
        self.mutate(self.FLOOR_PREPARE, "        run: echo no floor toolchain\n")
        self.assertRefused("ci.yml/floor: floor lane call needs `msrv_floor.py prepare`")

    def test_floor_call_selects_its_own_job(self):
        self.mutate(self.FLOOR_CALL, "python3 scripts/ci_lanes.py run --channel floor --job build")
        self.assertRefused("floor lane call must select --job floor")

    def test_floor_units_must_run(self):
        self.mutate(self.FLOOR_CALL, "echo floor lane removed")
        self.assertRefused("ci.yml/floor: floor units of this job never run on the floor lane")

    def test_cargo_job_needs_units_or_a_vendor_record(self):
        doc = copy.deepcopy(self.doc)
        doc["vendor_toolchain"] = []
        self.assertRefused("ci.yml/esp32s3-st7789: invokes cargo without lane units", doc)

    def add_job(self, run):
        self.mutate("  esp32s3-st7789:\n    needs", "  sneaky:\n    runs-on: ubuntu-latest\n    steps:\n"
                    "      - run: |\n" + "".join("          %s\n" % line for line in run)
                    + "  esp32s3-st7789:\n    needs")

    def test_cargo_through_a_script_is_refused(self):
        (self.root / "scripts/outer.sh").write_text("bash scripts/inner.sh\n", encoding="utf-8")
        inner = self.root / "scripts/inner.sh"
        inner.write_text("set -e\ncargo build\n", encoding="utf-8")
        self.add_job(["bash scripts/outer.sh"])
        self.assertRefused("ci.yml/sneaky: invokes cargo through scripts/inner.sh without lane units")
        inner.write_text("# cargo build\ncargo = 1\n", encoding="utf-8")
        self.assertEqual(self.errors(), [])

    def test_cargo_through_a_copied_script_is_refused(self):
        self.add_job(["cp scripts/publish_changed.sh /tmp/renamed", "/tmp/renamed"])
        self.assertRefused("ci.yml/sneaky: invokes cargo through scripts/publish_changed.sh")

    def test_publish_jobs_need_their_record(self):
        for workflow in ("publish.yml", "publish-continue.yml"):
            with self.subTest(workflow=workflow):
                doc = copy.deepcopy(self.doc)
                kept = [e for e in doc["not_build_units"] if lanes.workflow_of(e) != workflow]
                self.assertEqual(len(kept), len(doc["not_build_units"]) - 1)
                doc["not_build_units"] = kept
                self.assertRefused(workflow + "/publish: invokes cargo through scripts/publish_changed.sh", doc)

    def test_non_building_jobs_compile_only_what_a_unit_runs(self):
        doc = copy.deepcopy(self.doc)
        unit(doc, "boards-afdb")["run"] = ["true"]
        for job in ("gate-p-shards.yml/stage", "publish.yml/publish", "publish-continue.yml/publish"):
            self.assertRefused(job + ": a not_build_units job compiles through scripts/stm32_afdb_pipeline.sh", doc)
        script = self.root / "scripts/publish_changed.sh"
        script.write_text(script.read_text(encoding="utf-8") + "\ncargo build -p rlvgl\n", encoding="utf-8")
        self.assertRefused("publish.yml/publish: a not_build_units job compiles through scripts/publish_changed.sh")

    def test_compiling_commands(self):
        for text in ("cargo build", "cargo +stable test -p x", "cargo --config x.toml build",
                     "cargo publish -p x", "RUSTFLAGS= cargo \\\n  check"):
            self.assertTrue(lanes.compiles(text), text)
        for text in ("cargo metadata --locked", "cargo publish -p x --no-verify", "cargo fmt --all",
                     "# cargo build", "echo skipping cargo build", "cargo = 1",
                     "cargo package \\\n  --no-verify"):
            self.assertFalse(lanes.compiles(text), text)

    def test_vendor_job_runs_no_lane_units(self):
        doc = copy.deepcopy(self.doc)
        doc["vendor_toolchain"][0]["job"] = "build"
        self.assertRefused("ci.yml/build: a vendor-toolchain job runs no lane units", doc)
        self.mutate("        run: cargo build --release --locked\n",
                    "        run: python3 scripts/ci_lanes.py run --channel nightly --job esp32s3-st7789\n")
        self.assertRefused("ci.yml/esp32s3-st7789: a vendor-toolchain job runs no lane units")

    def test_vendor_job_installs_the_recorded_toolchain(self):
        self.mutate('          version: "1.100.0.0"\n', '          version: "1.101.0.0"\n')
        self.assertRefused("ci.yml/esp32s3-st7789: does not install the recorded vendor toolchain")

    def test_vendor_record_names_a_real_job(self):
        doc = copy.deepcopy(self.doc)
        doc["vendor_toolchain"][0]["job"] = "no-such-job"
        self.assertRefused("vendor-toolchain job ci.yml/no-such-job does not exist", doc)

    def test_vendor_record_needs_an_exact_toolchain(self):
        for value, fragment in (("", "needs a workflow, a job, a toolchain and a reason"),
                                ("Xtensa Rust", "needs an exact toolchain version")):
            with self.subTest(value=value):
                doc = copy.deepcopy(self.doc)
                doc["vendor_toolchain"][0]["toolchain"] = value
                errors = lanes.validate_doc(doc)
                self.assertTrue(any(fragment in e for e in errors), errors)

    def test_exemptions_need_reasons(self):
        doc = copy.deepcopy(self.doc)
        doc["not_build_units"][0]["reason"] = ""
        errors = lanes.validate_doc(doc)
        self.assertTrue(any("needs a workflow, a job and a reason" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()
