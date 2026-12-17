"""Replay a previously checked Rust target with the exact dependency metadata Cargo recorded."""

import argparse
from collections import defaultdict
from functools import cache
import json
import os
from pathlib import Path
import subprocess


def cached_dependencies(root, crate, digest, include):
    fingerprint = root / ".fingerprint" / f"{crate.replace('_', '-')}-{digest}"
    record = json.loads((fingerprint / f"lib-{crate}.json").read_text(encoding="utf-8"))
    host_root = root.parent.parent / root.name
    files = subprocess.run(
        ["rg", "--files", "--hidden", "--no-ignore", "-g", "lib-*", "-g", "!*.json",
         root / ".fingerprint", host_root / ".fingerprint"],
        text=True, encoding="utf-8", capture_output=True, check=True,
    )
    markers = defaultdict(list)
    for path in map(Path, files.stdout.splitlines()):
        markers[path.name].append(path)

    @cache
    def fingerprint_value(path):
        return path.read_text(encoding="utf-8").strip()

    dependencies = {}
    for _, alias, _, expected in record["deps"]:
        marker = expected.to_bytes(8, "little").hex()
        names = {alias, alias.replace("_", "")}
        candidates = [
            path for name in names for path in markers[f"lib-{name}"]
            if fingerprint_value(path) == marker
        ]
        if not candidates:
            candidates = [
                path for paths in markers.values() for path in paths
                if fingerprint_value(path) == marker
            ]
        if len(candidates) != 1:
            raise RuntimeError(f"No unique exact Cargo fingerprint for {alias}: {marker}")
        candidate, = candidates
        file_digest = candidate.parent.name.rsplit("-", 1)[1]
        prefix = candidate.name.removeprefix("lib-")
        deps = candidate.parent.parent.parent / "deps"
        files = [deps / f"lib{prefix}-{file_digest}.rmeta", deps / f"{prefix}-{file_digest}.dll", deps / f"lib{prefix}-{file_digest}.rlib"]
        dependencies[alias] = next(path for path in files if path.exists())
    for alias, file in include:
        dependencies[alias] = Path(file).resolve(strict=True)
    return record["rustflags"], dependencies


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("target")
    parser.add_argument("crate")
    parser.add_argument("digest")
    parser.add_argument("source", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--add", action="append", default=[], metavar="ALIAS=PATH")
    args = parser.parse_args()
    root = args.cache.resolve()
    source = args.source.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    flags, dependencies = cached_dependencies(root, args.crate, args.digest, [item.split("=", 1) for item in args.add])
    command = [
        "rustc", source, "--crate-name", args.crate, "--crate-type", "lib",
        "--edition", "2024", "--target", args.target, "--emit", "metadata",
        "-L", f"dependency={root / 'deps'}", "-L", f"dependency={root.parent.parent / root.name / 'deps'}",
        "--out-dir", out, *flags,
    ]
    for alias, metadata in dependencies.items():
        command.extend(["--extern", f"{alias}={metadata}"])
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(source.parent))
    return subprocess.run(command, env=env, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
