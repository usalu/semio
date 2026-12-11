"""🔎 Traverse local Cargo dependencies from the Norm component without invoking Cargo."""
from collections import deque
from pathlib import Path
import tomllib

repo = Path.cwd()
start = repo / "🌎️hub/🧩️compositions/📕️norm/🧩️component/📦️packages/🦀️rust/Cargo.toml"
pending = deque([(start.resolve(), ())])
visited = set()
missing = []
xlsx = []
while pending:
    path, chain = pending.popleft()
    if path in visited:
        continue
    visited.add(path)
    if not path.is_file():
        missing.append(path)
        continue
    data = tomllib.loads(path.read_text())
    name = data.get("package", {}).get("name", str(path))
    chain = (*chain, name)
    if "xlsx" in name:
        xlsx.append(chain)
    workspace = data.get("package", {}).get("workspace")
    root = (path.parent / workspace / "Cargo.toml").resolve() if workspace else None
    if root is None:
        for parent in path.parents:
            candidate = parent / "Cargo.toml"
            if candidate.is_file() and "workspace" in tomllib.loads(candidate.read_text()):
                root = candidate
                break
    inherited = tomllib.loads(root.read_text()).get("workspace", {}).get("dependencies", {}) if root and root.is_file() else {}
    for group in (data, *data.get("target", {}).values()):
        for section in ("dependencies", "build-dependencies"):
            for key, value in group.get(section, {}).items():
                if not isinstance(value, dict):
                    continue
                origin = path.parent
                if value.get("workspace"):
                    value = inherited.get(key, {})
                    origin = root.parent if root else origin
                if isinstance(value, dict) and "path" in value:
                    pending.append(((origin / value["path"] / "Cargo.toml").resolve(), chain))
print(f"{len(visited)} local manifests considered; {len(missing)} missing; {len(xlsx)} XLSX packages reached")
for path in missing:
    print("missing:", path)
for chain in xlsx:
    print(" -> ".join(chain))
