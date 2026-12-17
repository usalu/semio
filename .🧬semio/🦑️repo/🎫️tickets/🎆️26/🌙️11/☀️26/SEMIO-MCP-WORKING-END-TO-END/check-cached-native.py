#!/usr/bin/env python3
"""🧪 Check one native crate or build its tests against exact retained Cargo artifacts."""
import argparse
import json
import os
from pathlib import Path
import subprocess


def choose_artifact(signature):
    """📦 Select the compiled output named by the fingerprint's crate."""
    crate = signature.name.removeprefix("lib-")
    outputs = signature.parent.parent / "out"
    for extension in (".rmeta", ".dylib", ".so", ".dll", ".rlib"):
        candidates = sorted(path for path in outputs.glob(f"*{crate}-*{extension}") if path.is_file())
        if candidates:
            artifact, = candidates
            return artifact
    raise ValueError(f"No native artifact for {signature}")


def dependency_graph(signature, signatures):
    """🧭 Walk the exact dependency fingerprints Cargo recorded for one compilation."""
    pending = [signature]
    visited = set()
    directories = set()
    while pending:
        current = pending.pop()
        if current in visited:
            continue
        visited.add(current)
        metadata = json.loads(current.with_suffix(".json").read_bytes())
        for _, name, _, fingerprint in metadata["deps"]:
            if name == "build_script_build":
                continue
            dependency = signatures.get(fingerprint)
            if dependency is None:
                raise ValueError(f"{current.name} lacks the cached dependency {name} ({fingerprint})")
            directories.add(choose_artifact(dependency).parent)
            pending.append(dependency)
    return directories


def main():
    """🔬 Invoke the native compiler without changing the retained Cargo cache."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package")
    parser.add_argument("source", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--edition", default="2021")
    parser.add_argument("--snapshot")
    parser.add_argument("--tests", action="store_true")
    parser.add_argument("--link-tests", action="store_true")
    args = parser.parse_args()
    generated = Path(__file__).parent / "🗑️generated"
    build = generated / "coverage-native-target/b/debug/build"
    package_records = sorted(
        (path for path in (build / args.package).glob("*/fingerprint/lib-*") if not path.suffix),
        key=lambda path: path.stat().st_mtime,
        reverse=True,
    )
    signatures = {}
    for path in build.glob("*/*/fingerprint/lib-*"):
        if not path.suffix and path.stat().st_size == 16:
            fingerprint = int.from_bytes(bytes.fromhex(path.read_text().strip()), "little")
            signatures[fingerprint] = path
    for signature in package_records:
        if args.snapshot and signature.parent.parent.name != args.snapshot:
            continue
        try:
            directories = dependency_graph(signature, signatures)
        except ValueError as error:
            print(error, flush=True)
            continue
        break
    else:
        parser.error(f"no complete native dependency snapshot for {args.package}")
    metadata = json.loads(signature.with_suffix(".json").read_bytes())
    crate = signature.name.removeprefix("lib-")
    testing = args.tests or args.link_tests
    crate_flags = ["--test"] if testing else ["--crate-type", "lib"]
    if args.link_tests:
        output = generated / (f"native-test-{crate}" + (".exe" if os.name == "nt" else ""))
        emit = "link"
        crate_flags.extend(["-C", "debuginfo=0", "-Z", "threads=1", "-Zno-parallel-backend"])
    else:
        suffix = "-tests" if testing else ""
        output = generated / f"native-check-{crate}{suffix}.rmeta"
        emit = "metadata"
    args_out = ["rustc", str(args.source), "--crate-name", crate, *crate_flags, "--edition", args.edition, "--emit", emit, "-o", str(output)]
    for feature in json.loads(metadata["features"]):
        args_out.extend(["--cfg", f'feature="{feature}"'])
    for directory in sorted(directories):
        args_out.extend(["-L", f"dependency={directory}"])
    for _, name, _, fingerprint in metadata["deps"]:
        if name != "build_script_build":
            artifact = choose_artifact(signatures[fingerprint])
            args_out.extend(["--extern", f"{name}={artifact}"])
            if args.link_tests and artifact.suffix == ".rmeta" and artifact.with_suffix(".rlib").is_file():
                args_out.extend(["--extern", f"{name}={artifact.with_suffix('.rlib')}"])
    environment = dict(os.environ, CARGO_MANIFEST_DIR=str(args.manifest.resolve().parent), CARGO_PKG_NAME=args.package)
    print(f"Native artifact check using {signature.parent.parent.name} for {args.package}", flush=True)
    return subprocess.run(args_out, env=environment, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
