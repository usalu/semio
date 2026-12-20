from collections import deque
from pathlib import Path
import sys
import tomllib


def load(manifest):
    with manifest.open("rb") as source:
        return tomllib.load(source)


def dependency_tables(document):
    for table in (document, *document.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            yield table.get(kind, {})


root_manifest = Path(sys.argv[1] if len(sys.argv) > 1 else "Cargo.toml").resolve()
root = root_manifest.parent
workspace = load(root_manifest)["workspace"]
queue = deque([(root_manifest, root_manifest, "workspace")])
for pattern in workspace.get("members", []):
    paths = sorted(root.glob(pattern)) or [root / pattern]
    queue.extend((path / "Cargo.toml", root_manifest, "member") for path in paths)
for name, dependency in workspace.get("dependencies", {}).items():
    if isinstance(dependency, dict) and "path" in dependency:
        queue.append((root / dependency["path"] / "Cargo.toml", root_manifest, name))
seen = set()
missing = set()
while queue:
    manifest, owner, edge = queue.popleft()
    manifest = manifest.resolve()
    if not manifest.is_file():
        missing.add((str(manifest.relative_to(root)), str(owner.relative_to(root)), edge))
        continue
    if manifest in seen:
        continue
    seen.add(manifest)
    document = load(manifest)
    for dependencies in dependency_tables(document):
        for name, dependency in dependencies.items():
            if not isinstance(dependency, dict) or "path" not in dependency:
                continue
            child = manifest.parent / dependency["path"] / "Cargo.toml"
            queue.append((child, manifest, name))

for manifest, owner, edge in sorted(missing):
    print(f"MISSING {manifest} ({edge}, from {owner})")
print(f"Checked {len(seen)} manifests and found {len(missing)} missing paths")
sys.exit(bool(missing))
