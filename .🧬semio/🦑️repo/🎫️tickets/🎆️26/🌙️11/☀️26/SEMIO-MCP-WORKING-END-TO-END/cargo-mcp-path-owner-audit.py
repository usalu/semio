import argparse
import functools
import json
import pathlib
import tomllib


@functools.cache
def document(path):
    with path.open("rb") as source:
        return tomllib.load(source)


def workspace_of(manifest, value):
    if "workspace" in value:
        return manifest
    workspace = value.get("package", {}).get("workspace")
    if workspace:
        return (manifest.parent / workspace / "Cargo.toml").resolve()
    for parent in manifest.parent.parents:
        candidate = parent / "Cargo.toml"
        if candidate.is_file() and "workspace" in document(candidate):
            return candidate
    return manifest


def path_dependencies(manifest, include_dev):
    value = document(manifest)
    owner = workspace_of(manifest, value)
    inherited = document(owner).get("workspace", {}).get("dependencies", {})
    groups = [value, *value.get("target", {}).values()]
    tables = ["dependencies", "build-dependencies"]
    if include_dev:
        tables.append("dev-dependencies")
    for group in groups:
        for table in tables:
            for name, dependency in group.get(table, {}).items():
                if not isinstance(dependency, dict):
                    continue
                if dependency.get("workspace"):
                    dependency = inherited[name]
                    parent = owner.parent
                else:
                    parent = manifest.parent
                if isinstance(dependency, dict) and "path" in dependency:
                    yield (parent / dependency["path"] / "Cargo.toml").resolve()
    for registry in document(owner).get("patch", {}).values():
        for package in registry.values():
            if isinstance(package, dict) and "path" in package:
                yield (owner.parent / package["path"] / "Cargo.toml").resolve()


def inspect(root, entrypoint, target, include_dev):
    pending = [entrypoint]
    visited = set()
    owners = set()
    skipped = set()
    while pending:
        manifest = pending.pop()
        if manifest in visited:
            continue
        visited.add(manifest)
        if not manifest.is_file():
            skipped.add(manifest)
            continue
        owners.add(workspace_of(manifest, document(manifest)))
        pending.extend(path_dependencies(manifest, include_dev))
    name = lambda path: str(path.relative_to(root)) if path.is_relative_to(root) else str(path)
    return {
        "manifests": len(visited),
        "owners": [name(owner) for owner in sorted(owners)],
        "targetReachable": any(path == target or path.is_relative_to(target.parent) for path in visited),
        "missing": [name(path) for path in sorted(skipped)],
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("entrypoint", type=pathlib.Path)
    parser.add_argument("target", type=pathlib.Path)
    arguments = parser.parse_args()
    args = pathlib.Path.cwd(), arguments.entrypoint.resolve(), arguments.target.resolve()
    print(json.dumps({key: inspect(*args, include_dev) for key, include_dev in [
        ("runtimeAndBuild", False), ("allDependencyTables", True)
    ]}, ensure_ascii=False))
