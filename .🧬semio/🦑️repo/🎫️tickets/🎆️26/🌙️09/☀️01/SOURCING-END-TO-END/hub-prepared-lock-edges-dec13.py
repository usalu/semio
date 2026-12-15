import sqlite3
import tomllib
from pathlib import Path

root = Path.cwd()
hub = root / "🌎️hub"
manifests = [
    (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔭️inference-tools/📦️packages/🦀️rust/Cargo.toml", ["semio-os-mcp-schema", "semio-os-mcp-workspace"]),
    (root / "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/Cargo.toml", ["semio-framework-async-macros"]),
    (hub / "🧩️compositions/🪵️sourcing/📦️packages/🦀️rust/Cargo.toml", ["semio-s-artifact-stdio-semio-kit-member"]),
    (hub / "🧩️compositions/🪵️sourcing/🗃️apps/✏️sourcing-editor/📦️packages/🦀️rust/Cargo.toml", ["semio-s-artifact-stdio-semio-kit-member"]),
    (hub / "🧩️compositions/🪵️sourcing/🗃️apps/👁️sourcing-viewer/📦️packages/🦀️rust/Cargo.toml", ["semio-s-artifact-stdio-semio-kit-member"]),
]
lock = tomllib.loads((hub / "Cargo.lock").read_text())
database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE edges (owner TEXT, dependency TEXT)")
database.executemany("INSERT INTO edges VALUES (?, ?)", [(p["name"], d) for p in lock["package"] for d in p.get("dependencies", [])])
for path, dependencies in manifests:
    manifest = tomllib.loads(path.read_text())
    owner = manifest["package"]["name"]
    for dependency in dependencies:
        assert dependency in manifest["dependencies"], (owner, dependency, "manifest")
        assert database.execute("SELECT COUNT(*) FROM edges WHERE owner = ? AND dependency = ?", (owner, dependency)).fetchone()[0] == 1, (owner, dependency, "lock")
        assert sum(p["name"] == dependency for p in lock["package"]) == 1, (owner, dependency, "target")
        print(f"{owner} -> {dependency}")
