#!/usr/bin/env python3
"""📚 Compare selected Cargo locks with the worker's local registry archives."""
import argparse
import json
from pathlib import Path
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("root", type=Path)
parser.add_argument("registry", type=Path)
parser.add_argument("manifests", nargs="*", type=Path)
parser.add_argument("--plan-log", type=Path)
options = parser.parse_args()
manifests = options.manifests
if options.plan_log:
    plan_log = options.plan_log.read_text()
    plan, _ = json.JSONDecoder().raw_decode(plan_log[plan_log.index('{\n  "components"'):])
    manifests += [Path(row["manifest"]) for row in plan["passes"]]
if not manifests:
    parser.error("provide manifests or the release plan log")
archives = {path.name for path in options.registry.glob("cache/*/*.crate")}
unpacked = {path.parent.name for path in options.registry.glob("src/*/*/.cargo-ok")}

for manifest in dict.fromkeys(manifests):
    lockfile = options.root / manifest.with_name("Cargo.lock")
    with lockfile.open("rb") as handle:
        lock = tomllib.load(handle)
    crates = {f"{row['name']}-{row['version']}" for row in lock["package"] if row.get("source", "").startswith("registry+")}
    missing = sorted(name for name in crates if f"{name}.crate" not in archives and name not in unpacked)
    print(json.dumps({"manifest": str(manifest), "lockedRegistryCrates": len(crates), "missingCount": len(missing), "missing": missing}, ensure_ascii=False))
