#!/usr/bin/env python3
"""🔗️ The manifest and lock edges the snapshot authority taken from the newer line needs in semio-plugin-abi (job
receiving, and ordered maps for its law). python3 apply.py --root <tree> [--check] (safe to run twice)."""
import argparse
import json
import os
import pathlib
import subprocess
import sys

MANIFEST = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🚪️io/📦️packages/🦀️rust/Cargo.toml"
MODULES = "../../../../../../../🔨️modules/"
RECEIVING = f'semio-framework-job-receiving = {{ path = "{MODULES}🧵️job/🛬️receiving/📦️packages/🦀️rust" }}\n'
ORDERED = f'semio-framework-value-ordered = {{ path = "{MODULES}🌱️value/🗂️ordered/📦️packages/🦀️rust" }}\n'
EDGES = ["semio-framework-job-receiving", "semio-framework-value-ordered"]


def manifest(source):
    if "semio-framework-job-receiving =" not in source:
        anchor = next(line for line in source.splitlines(True) if line.startswith("semio-framework-job = "))
        source = source.replace(anchor, anchor + RECEIVING, 1)
    if "semio-framework-value-ordered =" not in source:
        if source.count("[dev-dependencies]\n") != 1:
            sys.exit("the manifest has no single dev-dependencies table")
        source = source.replace("[dev-dependencies]\n", "[dev-dependencies]\n" + ORDERED)
    return source


def member(path):
    """🪪️ Whether semio-plugin-abi is a member of the workspace of this lock: only then does the lock hold its dev edges."""
    toolchain = pathlib.Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
    environment = dict(os.environ, RUSTC=str(toolchain / "rustc"), CARGO_BUILD_RUSTC=str(toolchain / "rustc"), RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WRAPPER="", CARGO_HOME="/Users/ueli/Documents/semio/.cache/native-mcp/home", PATH=f"{toolchain}{os.pathsep}{os.environ['PATH']}")
    out = subprocess.run([str(toolchain / "cargo"), "metadata", "--no-deps", "--offline", "--format-version", "1", "--manifest-path", str(path.parent / "Cargo.toml")], capture_output=True, text=True, env=environment)
    if out.returncode:
        return False
    return any(package["name"] == "semio-plugin-abi" for package in json.loads(out.stdout)["packages"])


def lock(source, path):
    head = 'name = "semio-plugin-abi"\n'
    if head not in source:
        return source
    for name in EDGES:
        if f'name = "{name}"\n' not in source:
            sys.exit(f"{path} holds no package {name}: resolve it with Cargo")
    before, after = source.split(head)
    block, separator, rest = after.partition("\n[[package]]")
    start = block.index("dependencies = [\n") + len("dependencies = [\n")
    end = block.index("\n]", start) + 1
    rows = block[start:end].splitlines(True)
    wanted = EDGES if member(path) else EDGES[:1]
    rows = [row for row in rows if row.strip(' ",\n') != EDGES[1] or EDGES[1] in wanted]
    missing = [f' "{name}",\n' for name in wanted if f' "{name}",\n' not in rows]
    rows = sorted(rows + missing, key=lambda row: row.strip(' ",\n').split(" "))
    return before + head + block[:start] + "".join(rows) + block[end:] + separator + rest


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    target = options.root / MANIFEST
    before = target.read_text(encoding="utf-8")
    planned.append((target, before, manifest(before)))
    for path in sorted(options.root.rglob("Cargo.lock")):
        if "node_modules" in path.parts or "target" in path.parts:
            continue
        before = path.read_text(encoding="utf-8")
        planned.append((path, before, lock(before, path)))
    changed = [(path, after) for path, before, after in planned if before != after]
    if not options.check:
        for path, after in changed:
            path.write_text(after, encoding="utf-8")
    print(f"{'would change' if options.check else 'changed'}: {len(changed)} files")


if __name__ == "__main__":
    main()
