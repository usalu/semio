"""🧪 Verify real PluginApp job signature names and SDK prelude binding."""
import json
from pathlib import Path
import sqlite3
import tomllib

root = Path(__file__).resolve().parents[7]
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
sdk = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs").read_text()
trait = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs").read_text()
prelude = sdk.split("pub mod plugin_app_close_prelude {", 1)[1].split("\n}", 1)[0]
assert f"pub use {fixture['crate']};" in prelude
for name in fixture["types"]:
    assert f"{fixture['crate']}::{name}" in trait
lock = tomllib.loads((root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock").read_text())
packages = {row["name"]: row for row in lock["package"]}
db = sqlite3.connect(":memory:")
db.execute("create table dependency(owner text, name text)")
db.executemany("insert into dependency values (?,?)", [(name, dep) for name, row in packages.items() for dep in row.get("dependencies", [])])
assert db.execute("select count(*) from dependency where owner=? and name=?", ("semio-plugin", "semio-plugin-job")).fetchone()[0] == 1
assert db.execute("select count(*) from dependency where owner=? and name=?", (fixture["consumer"], "semio-plugin-job")).fetchone()[0] == 0
print("PluginApp SDK prelude and lock ownership verified")
