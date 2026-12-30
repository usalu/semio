"""🔒️ Compares workspace path dependency declarations with the captured Cargo lock."""

import glob
import json
import pathlib
import sys
import tomllib


root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()


def manifest(path):
    with path.open("rb") as source:
        return tomllib.load(source)


def dependencies(document):
    for key in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield from document.get(key, {}).items()


workspace = manifest(root / "Cargo.toml")["workspace"]
lock = manifest(root / "Cargo.lock")
local = {row["name"]: row for row in lock["package"] if "source" not in row}
rows = []
members = {
    pathlib.Path(match)
    for pattern in workspace["members"]
    for match in glob.glob(str(root / pattern / "Cargo.toml"))
}
for file in sorted(members):
    document = manifest(file)
    name = document.get("package", {}).get("name")
    if not name or name not in local:
        continue
    expected = set()
    declared = list(dependencies(document))
    for target in document.get("target", {}).values():
        declared.extend(dependencies(target))
    for alias, spec in declared:
        if not isinstance(spec, dict):
            continue
        if spec.get("workspace"):
            spec = workspace.get("dependencies", {}).get(alias, {})
        if isinstance(spec, dict) and "path" in spec:
            expected.add(spec.get("package", alias))
    actual = {value.split(" ")[0] for value in local[name].get("dependencies", ())}
    missing = sorted(expected - actual)
    extra = sorted((actual & local.keys()) - expected)
    if missing or extra:
        rows.append({"package": name, "manifest": str(file.relative_to(root)), "unlocked": missing, "undeclared": extra})
print(json.dumps({"workspaceManifests": len(members), "unlockedPathDependencies": rows}, ensure_ascii=False))
