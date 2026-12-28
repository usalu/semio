"""🔗 Independently check all local Cargo paths reachable from the CAD browser workspace."""

import sys
import tomllib
from functools import cache
from pathlib import Path


@cache
def parse(manifest):
    return tomllib.loads(manifest.read_text(encoding="utf-8"))


@cache
def workspace_of(manifest):
    data = parse(manifest)
    workspace = data.get("package", {}).get("workspace")
    if workspace:
        return (manifest.parent / workspace / "Cargo.toml").resolve()
    for folder in (manifest.parent, *manifest.parent.parents):
        candidate = folder / "Cargo.toml"
        if candidate.is_file() and "workspace" in parse(candidate):
            return candidate
    return manifest


def dependencies(data):
    for group in (data, *data.get("target", {}).values()):
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            yield from group.get(kind, {}).items()


def check(manifest):
    initial = parse(manifest)["workspace"]
    members = [p for pattern in initial["members"] for p in manifest.parent.glob(pattern.rstrip("/") + "/Cargo.toml")]
    missing = {}
    pending = {p.resolve(): manifest for p in [manifest, *members]}
    seen = set()
    owners = set()

    def queue(parent, base, entry):
        if isinstance(entry, dict) and "path" in entry:
            path = (base / entry["path"] / "Cargo.toml").resolve()
            if path not in seen:
                pending[path] = parent

    while pending:
        path, caller = pending.popitem()
        if path in seen:
            continue
        seen.add(path)
        if not path.is_file():
            missing[path] = caller
            continue
        data = parse(path)
        owner = workspace_of(path)
        if not owner.is_file():
            missing[owner] = path
            continue
        owners.add(owner)
        inherited = parse(owner).get("workspace", {}).get("dependencies", {})
        for name, dependency in dependencies(data):
            if isinstance(dependency, dict) and dependency.get("workspace"):
                queue(path, owner.parent, inherited[name])
            else:
                queue(path, path.parent, dependency)
        for group in parse(owner).get("patch", {}).values():
            for dependency in group.values():
                queue(owner, owner.parent, dependency)
    for pattern in initial["members"]:
        if not any(manifest.parent.glob(pattern.rstrip("/") + "/Cargo.toml")):
            missing[manifest.parent / pattern / "Cargo.toml"] = manifest
    for path, caller in sorted(missing.items()):
        print(f"Missing {path.relative_to(Path.cwd())}, referenced by {caller.relative_to(Path.cwd())}")
    print(f"{len(members)} initial members, {len(seen)} reachable manifests, {len(owners)} owners, {len(missing)} missing paths")
    return not missing


if __name__ == "__main__":
    sys.exit(0 if check(Path(sys.argv[1]).resolve()) else 1)
