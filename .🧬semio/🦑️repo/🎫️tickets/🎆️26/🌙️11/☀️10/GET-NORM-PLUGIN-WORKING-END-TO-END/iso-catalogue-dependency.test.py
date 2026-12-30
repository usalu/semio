from pathlib import Path
import sqlite3
import tomllib

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot")
directory = root / "📦️packages/🦀️rust"
model = tomllib.loads((directory / "Cargo.toml").read_text())
name = "semio-s-artifact-norm-iso16757-model-catalogue"
owner = tomllib.loads((directory / model["dependencies"][name]["path"] / "Cargo.toml").read_text())
assert sqlite3.connect(":memory:").execute("SELECT ? = ?", (owner["package"]["name"], name)).fetchone()[0]
print("catalogue dependency resolves to exact owner")

editor = root.parents[1] / "✏️editor/📦️packages/🦀️rust/Cargo.toml"
dependencies = tomllib.loads(editor.read_text())["dependencies"]
for name in ("semio-s-artifact-stdio-step-geometry", "semio-s-spatial-kernel-semio-session"):
    owner = tomllib.loads((editor.parent / dependencies[name]["path"] / "Cargo.toml").read_text())
    assert sqlite3.connect(":memory:").execute("SELECT ? = ?", (owner["package"]["name"], name)).fetchone()[0]
print("STEP dependencies resolve to exact owners")
