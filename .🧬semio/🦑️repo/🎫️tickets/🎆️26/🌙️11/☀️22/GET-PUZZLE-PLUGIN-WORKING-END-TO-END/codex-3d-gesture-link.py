#!/usr/bin/env python3
"""🧷️ Rebuild one diagnostic integration test against its completed Cargo artifacts."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
output = Path(__file__).resolve().parent / "🗑️generated"
build = output / "current-native" / "b" / "debug" / "build"
owner = "semio-s-artifact-puzzle-3d-editor"
artifact = build / owner / "739c830c115d026d" / "fingerprint"
manifest = next(root.glob(
    "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/**/✏️editor/📦️packages/🦀️rust/Cargo.toml"
))
source = (manifest.parent / "../../🧪️tests/🔬️gestures/🦀️.rs").resolve()
rustc = root / ".cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin/rustc"
target = output / "codex-3d-gesture-direct"

index = {}
cleared = {}
for entry in build.glob("*/*/fingerprint/lib-*"):
    if entry.suffix == ".json":
        continue
    size = entry.stat().st_size
    if size == 0:
        cleared.setdefault(entry.name, []).append(entry)
    if size != 16:
        continue
    try:
        signature = int.from_bytes(bytes.fromhex(entry.read_text()), "little")
    except ValueError:
        continue
    index.setdefault(signature, []).append(entry)


def external(signature, name):
    candidates = index.get(signature, [])
    matches = [path for path in candidates if path.name == f"lib-{name}"]
    if len(matches) == 1:
        return matches[0]
    if len(candidates) == 1:
        return candidates[0]
    rebuilding = cleared.get(f"lib-{name}", [])
    if not candidates and len(rebuilding) == 1:
        return rebuilding[0]
    raise ValueError(f"{name} has {len(candidates)} matching compiled libraries")


def library(entry):
    directory = entry.parent.parent / "out"
    name = entry.name.removeprefix("lib-")
    variant = entry.parent.parent.name
    for extension in (".rlib", ".so", ".dylib", ".dll"):
        path = directory / f"lib{name}-{variant}{extension}"
        if path.is_file():
            return path
    raise FileNotFoundError(f"{name} at {variant}")


def dependencies(path):
    return [(name, external(signature, name))
            for _, name, _, signature in json.loads(path.read_text())["deps"]
            if name != "build_script_build"]


unit = artifact / "test-integration-test-editor-gestures.json"
direct = dependencies(unit)
paths = sorted({path.parent for extension in ("rlib", "so", "dylib", "dll")
                for path in build.glob(f"*/*/out/lib*.{extension}")})
print(f"Resolved {len(direct)} direct libraries across {len(paths)} Cargo artifact directories.", flush=True)
if sys.argv[1:] == ["--plan"]:
    sys.exit(0)
env = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.parent), CARGO_MANIFEST_PATH=str(manifest),
           CARGO_PKG_NAME=owner, CARGO_PKG_VERSION="0.1.0", RUST_MIN_STACK="134217728",
           ZIG_GLOBAL_CACHE_DIR=str(output / "zig"), ZIG_LOCAL_CACHE_DIR=str(output / "zig-local"))


def build_crate(name, options, inputs, destination, dependencies, fingerprint):
    command = [str(rustc), "--crate-name", name, "--edition=2021", *options,
               "-C", "symbol-mangling-version=hashed", "-C", "debuginfo=1",
               "-Z", "unstable-options", "-Z", "threads=1", "-Z", "no-parallel-backend",
               str(inputs), "-o", str(destination)]
    for path in paths:
        command.extend(("-L", f"dependency={path}"))
    for feature in json.loads(json.loads(fingerprint.read_text())["features"]):
        command.extend(("--cfg", f'feature="{feature}"'))
    for dependency, path in dependencies:
        if path.suffix == ".rlib" and path.with_suffix(".rmeta").is_file():
            command.extend(("--extern", f"{dependency}={path.with_suffix('.rmeta')}"))
        command.extend(("--extern", f"{dependency}={path}"))
    result = subprocess.run(command, cwd=manifest.parent, env=env)
    if result.returncode:
        sys.exit(result.returncode)


fresh = artifact.parent.parent / "64a169d35c460b4f" / "fingerprint" / "lib-semio_s_artifact_puzzle_3d_editor"
roots = [fresh.with_suffix(".json"), build / "semio-s-artifact-puzzle-2d-text-inverse" / "6d0e2eda786fd915" / "fingerprint" / "test-integration-test-owned-text.json"]
by_name = {"semio_s_artifact_puzzle_3d_editor": {fresh}}
visited = set()
while roots:
    fingerprint = roots.pop()
    if fingerprint in visited:
        continue
    visited.add(fingerprint)
    for name, entry in dependencies(fingerprint):
        by_name.setdefault(name, set()).add(entry)
        roots.append(entry.with_suffix(".json"))

def newest(name, fallback):
    candidates = by_name.get(name, set())
    wanted = json.loads(fallback.with_suffix(".json").read_text())["features"]
    compatible = [entry for entry in candidates if json.loads(entry.with_suffix(".json").read_text())["features"] == wanted]
    if candidates and not compatible:
        print(f"No feature-matched fresh variant: {name} requires {wanted}", flush=True)
    return max(compatible, key=lambda entry: library(entry).stat().st_mtime) if compatible else fallback

direct = [(name, newest(name, entry)) for name, entry in direct]
host = next(entry for name, entry in direct if name == "semio_s_artifact_puzzle_3d_host")
host_metadata = host.with_suffix(".json")
host_manifest = next(root.glob("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/🧰️owned/📦️packages/🦀️rust/Cargo.toml"))
host_source = host_manifest.parent / tomllib.loads(host_manifest.read_text())["lib"]["path"]
host_output = output / "libsemio_s_artifact_puzzle_3d_host-codex-current.rlib"
print("Compiling the 3D host helper against the current 3D/2D graph.", flush=True)
saved_manifest, saved_path = env["CARGO_MANIFEST_DIR"], env["CARGO_MANIFEST_PATH"]
env["CARGO_MANIFEST_DIR"], env["CARGO_MANIFEST_PATH"] = str(host_manifest.parent), str(host_manifest)
build_crate("semio_s_artifact_puzzle_3d_host", ["--crate-type=rlib", "-Cmetadata=codex_host_current"], host_source, host_output,
            [(name, library(newest(name, entry))) for name, entry in dependencies(host_metadata)], host_metadata)
env["CARGO_MANIFEST_DIR"], env["CARGO_MANIFEST_PATH"] = saved_manifest, saved_path
paths.append(output)

current = None
crate_name = owner.replace("-", "_")
if sys.argv[1:] in (["--current-owner"], ["--reuse-owner"]):
    current = output / f"lib{crate_name}-codex-current.rlib"
    if sys.argv[1:] == ["--current-owner"]:
        entry = next(entry for name, entry in direct if name == crate_name)
        metadata = entry.with_suffix(".json")
        owner_source = manifest.parent / tomllib.loads(manifest.read_text())["lib"]["path"]
        print("Compiling the current Puzzle 3D owner with its native dependency artifacts.", flush=True)
        build_crate(crate_name, ["--crate-type=rlib", "-Cmetadata=codex_owned_current"], owner_source, current,
                    [(name, library(dependency)) for name, dependency in dependencies(metadata)], metadata)
    target = target.with_name(target.name + "-current")
build_crate("editor_gestures", ["--test"], source, target,
            [(name, host_output if name == "semio_s_artifact_puzzle_3d_host" else current if current is not None and name == crate_name else library(entry))
             for name, entry in direct], unit)
env["RUST_BACKTRACE"] = "1"
sys.exit(subprocess.run(
    [str(target), "--nocapture", "--test-threads=1"], cwd=manifest.parent, env=env
).returncode)
