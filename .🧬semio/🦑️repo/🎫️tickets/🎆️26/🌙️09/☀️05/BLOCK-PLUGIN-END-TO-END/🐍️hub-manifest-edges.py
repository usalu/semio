"""🔎️ Inspect path-manifest edges reached from all explicit Hub workspace members."""

from collections import deque
from pathlib import Path
import sys
import tomllib

root = Path(sys.argv[1]).resolve()
hub = root / "🌎️hub/Cargo.toml"
cache = {}


def read(path):
    """📖️ Parse each existing manifest once."""
    if path not in cache:
        cache[path] = tomllib.loads(path.read_text())
    return cache[path]


def workspace_of(manifest):
    """🏠️ Find the declared or nearest ancestor workspace for inherited dependencies."""
    explicit = read(manifest).get("package", {}).get("workspace")
    if explicit:
        return (manifest.parent / explicit / "Cargo.toml").resolve()
    for parent in manifest.parents:
        candidate = parent / "Cargo.toml"
        if candidate.exists() and "workspace" in read(candidate):
            return candidate
    return None


data = read(hub)
members = data["workspace"]["members"]
pending = deque()
missing = []
for pattern in members:
    paths = list(hub.parent.glob(pattern)) if any(c in pattern for c in "*?[") else [hub.parent / pattern]
    for member in paths:
        manifest = (member / "Cargo.toml").resolve()
        if manifest.is_file():
            pending.append(manifest)
        else:
            missing.append(("workspace member", pattern, manifest))
visited = set()
errors = []
while pending:
    manifest = pending.popleft()
    if manifest in visited:
        continue
    visited.add(manifest)
    try:
        content = read(manifest)
        workspace = workspace_of(manifest)
        inherited = read(workspace).get("workspace", {}).get("dependencies", {}) if workspace else {}
        tables = [content] + [value for value in content.get("target", {}).values() if isinstance(value, dict)]
        for table in tables:
            for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
                for name, value in table.get(kind, {}).items():
                    if not isinstance(value, dict):
                        continue
                    base = manifest.parent
                    if value.get("workspace") is True:
                        value = inherited.get(name, {})
                        base = workspace.parent if workspace else base
                    if not isinstance(value, dict) or "path" not in value:
                        continue
                    target = (base / value["path"] / "Cargo.toml").resolve()
                    if target.is_file():
                        pending.append(target)
                    else:
                        missing.append((str(manifest.relative_to(root)), name, target))
    except Exception as error:
        errors.append((str(manifest), str(error)))
print(f"root={root} members={len(members)} visited={len(visited)} missing_edges={len(missing)} errors={len(errors)}")
for source, name, target in missing:
    print(f"MISSING {source} :: {name} -> {target}")
for path, error in errors:
    print(f"ERROR {path} :: {error}")
