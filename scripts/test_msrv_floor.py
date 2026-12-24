"""test_msrv_floor.py - Controls for the declared-floor guard (CRATES-CI-00 §15 0.1.37).

Runs no compiler. Each refusal is proven with a mutated package list or
pending record (negative controls); the real record is checked against the
committed manifests.
"""
import importlib.util
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("msrv_floor", ROOT / "scripts" / "msrv_floor.py")
floor = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(floor)

PACKAGES = [("rlvgl", "0.3.0", "1.88"), ("ratatui-rlvgl", "0.1.2", "1.88.0"),
            ("rlvgl-core", "0.2.8", None)]
PENDING = {"rlvgl-core": "0.2.8"}


class DeclaredFloorTests(unittest.TestCase):
    def assertRefused(self, packages, pending, fragment):
        with self.assertRaises(ValueError) as caught:
            floor.declared_floor(packages, pending)
        self.assertIn(fragment, str(caught.exception))

    def test_record_shape_is_accepted(self):
        """`1.88` and `1.88.0` are one floor; a pending package at its recorded version passes."""
        self.assertEqual(floor.declared_floor(PACKAGES, PENDING), "1.88.0")

    def test_undeclared_unlisted_package_is_refused(self):
        self.assertRefused(PACKAGES, {}, "rlvgl-core declares no rust-version and is not in the pending")

    def test_new_version_without_declaration_is_refused(self):
        bumped = PACKAGES[:2] + [("rlvgl-core", "0.2.9", None)]
        self.assertRefused(bumped, PENDING, "rlvgl-core is now 0.2.9 (pending record: 0.2.8)")

    def test_declared_package_must_leave_the_record(self):
        declared = PACKAGES[:2] + [("rlvgl-core", "0.2.9", "1.88")]
        self.assertRefused(declared, PENDING, "remove it from the pending record")

    def test_stale_record_entry_is_refused(self):
        self.assertRefused(PACKAGES, dict(PENDING, gone="0.1.0"), "names gone, which is not")

    def test_different_floors_are_refused(self):
        self.assertRefused(PACKAGES + [("rlvgl-playit", "0.2.5", "1.85")], PENDING,
                           "1.85.0: rlvgl-playit")

    def test_no_declaration_is_refused(self):
        self.assertRefused([("a", "0.1.0", None)], {"a": "0.1.0"}, "no publishable package declares")

    def test_unpublished_packages_are_ignored(self):
        meta = {"packages": [{"name": "a", "version": "1.0.0", "rust_version": "1.88", "publish": None},
                             {"name": "private", "version": "0.1.0", "rust_version": "1.95",
                              "publish": []}]}
        self.assertEqual(floor.publishable(meta), [("a", "1.0.0", "1.88")])

    def test_release_matching(self):
        self.assertTrue(floor.matches("1.88.0", "1.88.0"))
        self.assertTrue(floor.matches("1.88.0", "1.88"))
        self.assertFalse(floor.matches("1.100.0", "1.88.0"))
        self.assertFalse(floor.matches("1.88.0", "1.88.1"))

    def test_real_record_matches_the_manifests(self):
        """Spot-check: declaring packages carry 1.88; pending ones carry no declaration
        and the recorded version. The floor lane checks every package via cargo metadata."""
        def package(path):
            text = (ROOT / path).read_text(encoding="utf-8")
            body = re.search(r"^\[package\]\s*$(.*?)(?=^\[|\Z)", text, re.M | re.S).group(1)
            version = re.search(r'^version\s*=\s*"([^"]+)"', body, re.M).group(1)
            declared = re.search(r'^rust-version\s*=\s*"([^"]+)"', body, re.M)
            return version, declared and declared.group(1)
        for path in ("Cargo.toml", "platform/Cargo.toml", "playit/Cargo.toml"):
            self.assertEqual(package(path)[1], "1.88", path)
        pending = floor.load_pending()
        for name, path in (("rlvgl-core", "core/Cargo.toml"),
                           ("rlvgl-chips-ti", "chipdb/rlvgl-chips-ti/Cargo.toml")):
            self.assertEqual(package(path), (pending[name], None), path)


if __name__ == "__main__":
    unittest.main()
