#!/usr/bin/env python3
"""arm_compile_fail.py - Compile-fail checks for ARM-only rlvgl-platform APIs.

trybuild compiles for the host, but the DMA2D, BDMA and SAI drivers exist only
on the board target. Each fixture in `platform/tests/arm_compile_fail/` is
checked as a `no_std` library for `thumbv7em-none-eabihf` against the local
`rlvgl-platform`. A fixture's first line names the outcome it expects:

    // expect-pass                 must compile (positive control)
    // expect-error: E0133 E0616   must fail, and report every listed code

DISCO ERRATA-004 (items A-F and I, EOQ-004) and DCB-00i are the authority
for the cases.

    python3 scripts/arm_compile_fail.py [--platform PATH] [--case NAME]
"""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CASES = ROOT / "platform" / "tests" / "arm_compile_fail"
TARGET = "thumbv7em-none-eabihf"
FEATURES = ["stm32h747i_disco", "dma2d", "audio"]


def expectation(text):
    first = text.splitlines()[0].strip()
    if first == "// expect-pass":
        return None
    match = re.fullmatch(r"// expect-error:((?:\s+E\d{4})+)", first)
    if not match:
        raise SystemExit("fixture must start with `// expect-pass` or `// expect-error: Exxxx ...`")
    return set(match.group(1).split())


def check(case, platform, target_dir):
    text = case.read_text(encoding="utf-8")
    expected = expectation(text)
    with tempfile.TemporaryDirectory(prefix="rlvgl-arm-cf-") as tmp:
        crate = Path(tmp)
        (crate / "src").mkdir()
        (crate / "Cargo.toml").write_text(
            "[package]\nname = \"arm-compile-fail-case\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"
            "publish = false\n\n[workspace]\n\n[lib]\npath = \"src/lib.rs\"\n\n[dependencies]\n"
            "rlvgl-platform = { path = %r, default-features = false, features = %r }\n"
            % (str(platform), FEATURES),
            encoding="utf-8")
        (crate / "src" / "lib.rs").write_text(text, encoding="utf-8")
        env = dict(os.environ, CARGO_TARGET_DIR=str(target_dir), RUSTFLAGS="")
        result = subprocess.run(
            ["cargo", "check", "--quiet", "--target", TARGET, "--message-format", "short"],
            cwd=crate, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    out = result.stdout
    own_errors = [l for l in out.splitlines() if "src/lib.rs" in l and "error" in l]
    codes = set(re.findall(r"error\[(E\d{4})\]", "\n".join(own_errors)))
    if expected is None:
        ok = result.returncode == 0
        detail = "compiled" if ok else "failed to compile:\n" + out[-1500:]
    else:
        foreign = result.returncode != 0 and not own_errors
        ok = result.returncode != 0 and expected <= codes and not foreign
        detail = ("failed with %s" % sorted(codes)) if ok else (
            "expected %s, got exit %d, codes %s%s" % (sorted(expected), result.returncode, sorted(codes),
                                                     "\n" + out[-1500:] if foreign or result.returncode == 0 else ""))
    return ok, detail


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    parser.add_argument("--platform", default=str(ROOT / "platform"),
                        help="rlvgl-platform crate to check against (default: this checkout)")
    parser.add_argument("--case", help="run only fixtures whose name contains this text")
    args = parser.parse_args(argv)
    if shutil.which("cargo") is None:
        raise SystemExit("cargo not found")
    cases = sorted(p for p in CASES.glob("*.rs") if not args.case or args.case in p.name)
    if not cases:
        raise SystemExit("no fixtures found in %s" % CASES)
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "arm-compile-fail"
    failures = 0
    for case in cases:
        ok, detail = check(case, Path(args.platform).resolve(), target_dir)
        failures += not ok
        print("%-4s %-34s %s" % ("ok" if ok else "FAIL", case.name, detail.splitlines()[0]), flush=True)
        if not ok:
            print("\n".join("     " + l for l in detail.splitlines()[1:]), flush=True)
    print("%d fixtures, %d failed" % (len(cases), failures))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
