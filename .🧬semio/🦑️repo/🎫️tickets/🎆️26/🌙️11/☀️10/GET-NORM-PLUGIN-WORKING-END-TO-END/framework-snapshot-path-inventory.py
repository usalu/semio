import json
import pathlib
import tomllib

root = pathlib.Path.cwd().resolve()
framework = (root / "🧰️framework").resolve()
workspace = tomllib.loads((framework / "Cargo.toml").read_text())
external = []
missing = []
checked = 0
targets = 0

def visit(value, base, manifest, label):
    global checked
    if isinstance(value, dict):
        if isinstance(value.get("path"), str):
            target = (base / value["path"]).resolve()
            checked += 1
            row = {"manifest": str(manifest.relative_to(root)), "field": label, "target": str(target)}
            if not target.is_relative_to(framework):
                external.append(row)
            if not (target / "Cargo.toml").is_file():
                missing.append(row)
        for key, child in value.items():
            visit(child, base, manifest, label + "." + key)
    elif isinstance(value, list):
        for index, child in enumerate(value):
            visit(child, base, manifest, label + f"[{index}]")

manifest = framework / "Cargo.toml"
visit(workspace.get("workspace", {}).get("dependencies", {}), framework, manifest, "workspace.dependencies")
members = workspace["workspace"]["members"]
for member in members:
    path = framework / member / "Cargo.toml"
    if not path.is_file():
        missing.append({"manifest": str(manifest.relative_to(root)), "field": "workspace.members", "target": str(path)})
        continue
    document = tomllib.loads(path.read_text())
    for key in ("dependencies", "build-dependencies", "dev-dependencies", "target"):
        visit(document.get(key, {}), path.parent, path, key)
    declared = [("package.build", document.get("package", {}).get("build")), ("lib.path", document.get("lib", {}).get("path"))]
    for kind in ("bin", "example", "test", "bench"):
        declared.extend((kind + ".path", row.get("path")) for row in document.get(kind, []) if isinstance(row, dict))
    for label, relative in declared:
        if not isinstance(relative, str):
            continue
        target = (path.parent / relative).resolve()
        targets += 1
        row = {"manifest": str(path.relative_to(root)), "field": label, "target": str(target)}
        if not target.is_relative_to(framework):
            external.append(row)
        if not target.is_file():
            missing.append(row)
repository = tomllib.loads((root / "Cargo.toml").read_text())
repository_paths = []
for name, dependency in repository.get("workspace", {}).get("dependencies", {}).items():
    if isinstance(dependency, dict) and isinstance(dependency.get("path"), str):
        target = (root / dependency["path"]).resolve()
        repository_paths.append({"name": name, "target": str(target), "insideFramework": target.is_relative_to(framework), "exists": (target / "Cargo.toml").is_file()})
result = {"members": len(members), "pathDependencies": checked, "explicitTargets": targets, "outsideFramework": external, "missing": missing, "repositoryWorkspaceDependencies": repository_paths}
output = pathlib.Path(__file__).parent / "🗑️generated" / "framework-snapshot-path-inventory.json"
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"members": len(members), "pathDependencies": checked, "explicitTargets": targets, "outsideFramework": len(external), "missing": len(missing), "repositoryWorkspaceDependencies": len(repository_paths), "repositoryOutsideFramework": sum(not row["insideFramework"] for row in repository_paths), "repositoryMissing": sum(not row["exists"] for row in repository_paths), "firstOutside": external[:3], "firstMissing": missing[:3], "firstRepositoryOutside": [row for row in repository_paths if not row["insideFramework"]][:3]}, ensure_ascii=False))
