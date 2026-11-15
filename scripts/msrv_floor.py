#!/usr/bin/env python3
"""msrv_floor.py - Declared minimum Rust version: prepare and check (CRATES-CI-00 §15 0.1.37).

Every publishable package builds on one declared floor, and declares it in the
commit that next gives it a new version (PCDN-47, PCDN-48 (a)). Packages still
at a version published before the floor was adopted are listed, with that
version, in `scripts/msrv_floor_pending.json`; a listed package that changes
version without declaring the floor is refused.

    msrv_floor.py declared   # print the single declared floor
    msrv_floor.py prepare    # install it; in GitHub Actions, select it for later steps
    msrv_floor.py check      # on the floor toolchain: cargo check --locked -p <each package>
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

TARGET = "thumbv7em-none-eabihf"
PENDING = Path(__file__).resolve().with_name("msrv_floor_pending.json")


def publishable(metadata):
    """(name, version, rust_version) for each package that may be published."""
    return [(p["name"], p["version"], p.get("rust_version"))
            for p in metadata["packages"] if p.get("publish") != []]


def normalize(version):
    """`1.88` and `1.88.0` name the same release; Cargo pads missing parts with 0."""
    parts = version.split(".")
    return ".".join((parts + ["0", "0"])[:3])


def declared_floor(packages, pending):
    """The one floor the declaring packages share; raise naming any deviation.

    `pending` maps each not-yet-declaring package to the published version it
    must still have."""
    errors = []
    floors = {}
    names = {name for name, _, _ in packages}
    for name, version, rust_version in packages:
        if rust_version:
            floors.setdefault(normalize(rust_version), []).append(name)
            if name in pending:
                errors.append("%s declares the floor; remove it from the pending record" % name)
        elif name not in pending:
            errors.append("%s declares no rust-version and is not in the pending record" % name)
        elif pending[name] != version:
            errors.append("%s is now %s (pending record: %s); declare the floor in the commit "
                          "that gives it a new version" % (name, version, pending[name]))
    for name in sorted(set(pending) - names):
        errors.append("pending record names %s, which is not a publishable package" % name)
    if not floors:
        errors.append("no publishable package declares a rust-version")
    elif len(floors) != 1:
        detail = "; ".join("%s: %s" % (v, ", ".join(sorted(n))) for v, n in sorted(floors.items()))
        errors.append("publishable packages declare different floors (" + detail + ")")
    if errors:
        raise ValueError("\n  ".join(errors))
    return next(iter(floors))


def load_pending(path=PENDING):
    return json.loads(Path(path).read_text(encoding="utf-8"))["pending"]


def metadata(cargo=("cargo",)):
    out = subprocess.run(list(cargo) + ["metadata", "--no-deps", "--format-version", "1"],
                         check=True, stdout=subprocess.PIPE, text=True).stdout
    return json.loads(out)


def rustc_release():
    """`1.88.0` from `rustc 1.88.0 (hash date)`."""
    return subprocess.run(["rustc", "-V"], check=True, stdout=subprocess.PIPE, text=True).stdout.split()[1]


def matches(release, floor):
    """Whether an installed release is the declared floor (`1.88` matches `1.88.x`)."""
    want = floor.split(".")
    return release.split("-")[0].split(".")[:len(want)] == want


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    parser.add_argument("mode", choices=("declared", "prepare", "check"))
    args = parser.parse_args(argv)
    try:
        packages = publishable(metadata())
        floor = declared_floor(packages, load_pending())
    except ValueError as error:
        print("msrv floor refused:\n  " + str(error), file=sys.stderr)
        return 2
    if args.mode == "declared":
        print(floor)
        return 0
    if args.mode == "prepare":
        subprocess.run(["rustup", "toolchain", "install", floor, "--profile", "minimal",
                        "--target", TARGET], check=True)
        github_env = os.environ.get("GITHUB_ENV")
        if github_env:
            with open(github_env, "a", encoding="utf-8") as handle:
                handle.write("RUSTUP_TOOLCHAIN=%s\nRLVGL_COHORT_CHANNEL=floor\n" % floor)
        print("floor toolchain %s installed" % floor)
        return 0
    release = rustc_release()
    if not matches(release, floor):
        print("msrv floor: rustc is %s, not the declared floor %s; run `prepare` and select it "
              "(RUSTUP_TOOLCHAIN=%s)" % (release, floor, floor), file=sys.stderr)
        return 2
    pending = sorted(name for name, _, rust_version in packages if not rust_version)
    if pending:
        print("msrv floor: %d packages build on the floor but declare it only at their next "
              "version: %s" % (len(pending), ", ".join(pending)), flush=True)
    failed = []
    for name, _, _ in packages:
        print("==> cargo check --locked -p %s (rustc %s)" % (name, release), flush=True)
        if subprocess.run(["cargo", "check", "--locked", "-p", name]).returncode:
            failed.append(name)
    if failed:
        print("msrv floor: these packages do not build on the declared floor %s: %s"
              % (floor, ", ".join(failed)), file=sys.stderr)
        return 1
    print("msrv floor: every publishable package builds on %s" % release)
    return 0


if __name__ == "__main__":
    sys.exit(main())
