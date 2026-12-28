from collections import deque
from functools import lru_cache
from pathlib import Path
import fnmatch
import glob
import json
import sys
import tomllib

workspace = Path(sys.argv[1]).resolve()
entry = workspace / sys.argv[2] / "Cargo.toml"
problems = []
seen = set()
pending = deque([(entry, entry, "workspace")])

@lru_cache(maxsize=None)
def manifest(path):
    with path.open("rb") as file:
        return tomllib.load(file)

def shown(path):
    return str(path.relative_to(workspace)) if path.is_relative_to(workspace) else str(path)

def include(path, owner, edge):
    pending.append((path.resolve(), owner, edge))

def dependency_tables(record):
    for section in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield record.get(section, {})
    for target in record.get("target", {}).values():
        yield from dependency_tables(target)

@lru_cache(maxsize=None)
def inherited_owner(path):
    root = manifest(path).get("package", {}).get("workspace")
    if root is not None:
        return (path.parent / root / "Cargo.toml").resolve()
    for folder in path.parents:
        candidate = folder / "Cargo.toml"
        if candidate.is_file() and "workspace" in manifest(candidate):
            return candidate
    return None

while pending:
    path, owner, edge = pending.popleft()
    if not path.is_file():
        problems.append({"owner": shown(owner), "edge": edge, "missing": shown(path)})
        continue
    if path in seen:
        continue
    seen.add(path)
    try:
        record = manifest(path)
    except (OSError, ValueError) as error:
        problems.append({"owner": shown(owner), "edge": edge, "manifest": shown(path), "error": str(error)})
        continue

    workspace_fields = record.get("workspace", {})
    exclusions = workspace_fields.get("exclude", [])
    for pattern in workspace_fields.get("members", []):
        members = [path.parent / member for member in glob.glob(pattern, root_dir=path.parent, recursive=True)] or [path.parent / pattern]
        for member in members:
            relative = member.relative_to(path.parent).as_posix()
            if not any(fnmatch.fnmatchcase(relative, pattern) for pattern in exclusions):
                include(member / "Cargo.toml", path, "workspace member")

    inherited = inherited_owner(path) if "package" in record else None
    for table in dependency_tables(record):
        for name, value in table.items():
            if not isinstance(value, dict):
                continue
            dependency_base = path.parent
            if value.get("workspace") is True and inherited is not None:
                value = manifest(inherited).get("workspace", {}).get("dependencies", {}).get(name)
                dependency_base = inherited.parent
            if isinstance(value, dict) and "path" in value:
                include(dependency_base / value["path"] / "Cargo.toml", path, name)
    for registry in record.get("patch", {}).values():
        for name, value in registry.items():
            if isinstance(value, dict) and "path" in value:
                include(path.parent / value["path"] / "Cargo.toml", path, "patch " + name)
    targets = [record["lib"]] if "lib" in record else []
    targets.extend(record.get("bin", []))
    for target in targets:
        if "path" in target and not (source := (path.parent / target["path"]).resolve()).is_file():
            problems.append({"owner": shown(path), "edge": "declared target source", "missing": shown(source)})

print(json.dumps({"manifests": len(seen), "problems": problems}, ensure_ascii=False))
sys.exit(bool(problems))
