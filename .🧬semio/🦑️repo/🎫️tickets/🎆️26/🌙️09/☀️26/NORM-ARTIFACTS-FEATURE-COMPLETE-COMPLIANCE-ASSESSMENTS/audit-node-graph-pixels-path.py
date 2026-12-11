"""🔎 Find declared local dependency paths to the Pixels PNG owner."""
from collections import deque
from pathlib import Path
import tomllib

base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust/Cargo.toml").resolve()
pending = deque([(base, ())])
visited = set()
while pending:
    path, chain = pending.popleft()
    if path in visited or not path.is_file(): continue
    visited.add(path)
    data = tomllib.loads(path.read_text())
    name = data.get("package", {}).get("name", "")
    if name == "semio-framework-pixels-codecs":
        print("\n".join((*chain, name)))
        break
    owner = data.get("package", {}).get("workspace")
    workspace = (path.parent / owner / "Cargo.toml").resolve() if owner else None
    if workspace is None:
        for parent in path.parents:
            candidate = parent / "Cargo.toml"
            if candidate.is_file() and "workspace" in tomllib.loads(candidate.read_text()):
                workspace = candidate
                break
    inherited = tomllib.loads(workspace.read_text()).get("workspace", {}).get("dependencies", {}) if workspace and workspace.is_file() else {}
    for target, group in [("common", data), *data.get("target", {}).items()]:
        for depname, value in group.get("dependencies", {}).items():
            if not isinstance(value, dict): continue
            optional = value.get("optional", False)
            actual = inherited.get(depname, {}) if value.get("workspace") else value
            origin = workspace.parent if value.get("workspace") and workspace else path.parent
            if isinstance(actual, dict) and "path" in actual:
                pending.append(((origin / actual["path"] / "Cargo.toml").resolve(), (*chain, f"{name} --{depname} [target={target}, optional={optional}]-->")))
else:
    print("No local dependency path found")
