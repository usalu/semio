import json
import tomllib
from collections import defaultdict, deque
from functools import cache
from glob import glob
from pathlib import Path


@cache
def load(path):
    with path.open("rb") as file:
        return tomllib.load(file)


hub = Path("🌎️hub").resolve()
members = {
    Path(entry).resolve() / "Cargo.toml"
    for member in load(hub / "Cargo.toml")["workspace"]["members"]
    for entry in glob(str(hub / member))
}
records = defaultdict(list)
for row in load(hub / "Cargo.lock")["package"]:
    if "source" not in row:
        records[row["name"]].append(row)

pending = deque(sorted(members))
visited = set()
findings = []
while pending:
    manifest = pending.popleft()
    if manifest in visited:
        continue
    visited.add(manifest)
    document = load(manifest)
    package = document["package"]
    workspace_path = package.get("workspace")
    workspace = manifest.parent
    if workspace_path is not None:
        workspace = (workspace / workspace_path).resolve()
    elif "workspace" not in document:
        workspace = next(
            parent for parent in workspace.parents
            if (parent / "Cargo.toml").exists() and "workspace" in load(parent / "Cargo.toml")
        )
    workspace_deps = load(workspace / "Cargo.toml").get("workspace", {}).get("dependencies", {})
    kinds = ["dependencies", "build-dependencies"]
    if manifest in members:
        kinds.append("dev-dependencies")
    rows = records[package["name"]]
    if len(rows) != 1:
        findings.append({"manifest": str(manifest.relative_to(Path.cwd())), "matchingRows": len(rows)})
        continue
    locked = {dependency.split()[0] for dependency in rows[0].get("dependencies", [])}
    declared = set()
    for group in [document, *document.get("target", {}).values()]:
        for kind in kinds:
            for alias, dependency in group.get(kind, {}).items():
                if not isinstance(dependency, dict):
                    declared.add(alias)
                    continue
                base = manifest.parent
                optional = dependency.get("optional", False)
                if dependency.get("workspace"):
                    dependency = workspace_deps[alias]
                    base = workspace
                declared.add(dependency.get("package", alias) if isinstance(dependency, dict) else alias)
                if not isinstance(dependency, dict) or "path" not in dependency:
                    continue
                target = (base / dependency["path"] / "Cargo.toml").resolve()
                name = load(target)["package"]["name"]
                if name not in locked:
                    if not optional:
                        findings.append({"owner": package["name"], "missingPathEdge": name, "kind": kind})
                    else:
                        continue
                pending.append(target)
    for name in sorted(locked & records.keys() - declared):
        findings.append({"owner": package["name"], "undeclaredLockedPathEdge": name})

print(json.dumps({"workspaceMembers": len(members), "parsedManifests": len(visited),
                  "findingCount": len(findings), "sample": findings[:20]}, ensure_ascii=False))
