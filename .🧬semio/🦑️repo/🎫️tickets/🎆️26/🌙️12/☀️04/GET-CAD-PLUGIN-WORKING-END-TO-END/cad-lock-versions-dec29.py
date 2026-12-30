"""🔢 Project exact locked edge versions and corresponding live Cargo requirements."""
import json
import re
import sys
from collections import defaultdict, deque
from pathlib import Path

from runpy import run_path


helpers = run_path(str(Path(__file__).with_name("cad-lock-edges-dec29.py")))
manifest, workspace = (helpers[key] for key in ("manifest", "workspace"))
root, out = map(Path, sys.argv[1:])
root = root.resolve()
packages = manifest(root / "Cargo.lock")["package"]
by_name = defaultdict(list)
for entry in packages:
    by_name[entry["name"]].append(entry)
member_paths = {
    (root / member / "Cargo.toml").resolve()
    for member in manifest(root / "Cargo.toml")["workspace"]["members"]
}
queue, seen, constraints = deque(sorted(member_paths)), set(), []
while queue:
    path = queue.popleft()
    if path in seen or not path.is_file():
        continue
    seen.add(path)
    record = manifest(path)
    owner = workspace(path)
    workspace_deps = manifest(owner).get("workspace", {}).get("dependencies", {})
    package = record.get("package", {})
    name = package.get("name")
    locked = next((entry for entry in by_name[name] if "source" not in entry), None)
    if not locked:
        continue
    declared_version = package.get("version")
    if isinstance(declared_version, dict) and declared_version.get("workspace"):
        declared_version = manifest(owner).get("workspace", {}).get("package", {}).get("version")
    if declared_version != locked["version"]:
        constraints.append(["package", name, name, declared_version, [locked["version"]], str(path)])
    for group in (record, *record.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            for alias, spec in group.get(kind, {}).items():
                spec = spec if isinstance(spec, dict) else {"version": spec}
                base = path.parent
                if spec.get("workspace"):
                    inherited = workspace_deps.get(alias, {})
                    inherited = inherited if isinstance(inherited, dict) else {"version": inherited}
                    spec = inherited | spec
                    base = owner.parent
                target = (base / spec["path"] / "Cargo.toml").resolve() if "path" in spec else None
                dependency = spec.get("package", alias)
                if target and target.is_file():
                    dependency = manifest(target).get("package", {}).get("name", dependency)
                    if dependency in by_name:
                        queue.append(target)
                requirement = spec.get("version")
                if not requirement:
                    continue
                for edge in locked.get("dependencies", []):
                    if edge.split()[0] != dependency:
                        continue
                    match = re.match(r"^\S+ (\S+)", edge)
                    versions = [match[1]] if match else [entry["version"] for entry in by_name[dependency]]
                    constraints.append([kind, name, dependency, requirement, versions, str(path)])

out.write_text(json.dumps(constraints, ensure_ascii=False))
print(len(seen), len(constraints))
