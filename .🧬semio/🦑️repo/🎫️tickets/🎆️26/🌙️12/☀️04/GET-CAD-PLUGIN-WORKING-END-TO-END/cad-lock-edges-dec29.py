"""🔎 Compare each CAD lock to its workspace and declared path-dependency closure."""
import functools
import glob
import json
import sys
import tomllib
from collections import Counter, deque
from pathlib import Path


@functools.cache
def manifest(path):
    return tomllib.loads(path.read_text())


@functools.cache
def workspace(path):
    owner = manifest(path).get("package", {}).get("workspace")
    if owner:
        return (path.parent / owner / "Cargo.toml").resolve()
    return next(
        (parent / "Cargo.toml" for parent in path.parents
         if (parent / "Cargo.toml").is_file() and "workspace" in manifest(parent / "Cargo.toml")),
        path,
    )


def dependencies(path):
    record = manifest(path)
    owner = workspace(path)
    inherited = manifest(owner).get("workspace", {}).get("dependencies", {})
    for declarations in (record, *record.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            for alias, value in declarations.get(kind, {}).items():
                value = value if isinstance(value, dict) else {"version": value}
                base = path.parent
                if value.get("workspace"):
                    original = inherited.get(alias, {})
                    original = original if isinstance(original, dict) else {"version": original}
                    value = original | value
                    base = owner.parent
                target = (base / value["path"] / "Cargo.toml").resolve() if "path" in value else None
                name = value.get("package", alias)
                if target and target.is_file():
                    name = manifest(target).get("package", {}).get("name", name)
                yield name, target, kind, value.get("optional", False)


def inspect(root):
    index = manifest(root / "Cargo.toml")
    settings = index.get("workspace", {})
    members = {(Path(p) / "Cargo.toml").resolve() for rule in settings.get("members", [])
               for p in glob.glob(str(root / rule))}
    exclusions = {(Path(p) / "Cargo.toml").resolve() for rule in settings.get("exclude", [])
                  for p in glob.glob(str(root / rule))}
    if "package" in index:
        members.add(root / "Cargo.toml")
    members -= exclusions
    lock = manifest(root / "Cargo.lock")
    records = {row["name"]: row for row in lock["package"] if "source" not in row}
    known_names = {row["name"] for row in lock["package"]}
    queue, seen, discrepancies = deque(sorted(members)), set(), []
    while queue:
        path = queue.popleft()
        if path in seen:
            continue
        seen.add(path)
        if not path.is_file():
            discrepancies.append(("missing-manifest", None, None, False, str(path)))
            continue
        package = manifest(path).get("package", {}).get("name")
        if not package:
            continue
        all_names, required = set(), set()
        for name, target, kind, optional in dependencies(path):
            all_names.add(name)
            if not optional and (kind != "dev-dependencies" or path in members):
                required.add(name)
            if target and (name in records or not optional and (kind != "dev-dependencies" or path in members)):
                queue.append(target)
        if package not in records:
            discrepancies.append(("missing-package", package, None, False, str(path)))
            continue
        actual = {name.split(" ")[0] for name in records[package].get("dependencies", [])}
        discrepancies.extend(("missing-edge", package, name, name in known_names, str(path))
                             for name in sorted(required - actual))
        discrepancies.extend(("stale-edge", package, name, name in known_names, str(path))
                             for name in sorted(actual - all_names))
    return {
        "root": str(root), "members": len(members), "visited": len(seen),
        "unreachablePathPackages": sorted(set(records) - {
            manifest(path).get("package", {}).get("name") for path in seen if path.is_file()
        }),
        "counts": dict(Counter(row[0] for row in discrepancies)),
        "discrepancies": sorted(discrepancies),
    }


if __name__ == "__main__":
    for root in sys.argv[1:]:
        print(json.dumps(inspect(Path(root).resolve()), ensure_ascii=False))
