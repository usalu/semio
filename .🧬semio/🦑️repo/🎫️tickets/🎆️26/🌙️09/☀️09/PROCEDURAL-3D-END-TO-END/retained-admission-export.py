from pathlib import Path
import re
import sqlite3

root = Path("🧰️framework/🔨️modules/🌱️value/🧬️retained-clone")
layers = [
    ("owner", root / "🔗️source/🦀️.rs", "admission"),
    ("crate", root / "🔗️source/📦️packages/🦀️rust/🦀️.rs", "source_custody"),
    ("contract", root / "🧬️contract/🦀️.rs", "semio_framework_value_clone_source"),
]
with sqlite3.connect(":memory:") as oracle:
    oracle.execute("create table exports(layer text primary key, found integer not null)")
    for layer, path, module in layers:
        lists = re.findall(r"pub use " + re.escape(module) + r"::\{([^}]*)\}", path.read_text())
        found = any("RetainedCloneSourceAdmissionBirth" in row.split(",") for row in lists)
        oracle.execute("insert into exports values (?, ?)", (layer, found))
    result = oracle.execute("select layer, found from exports order by layer").fetchall()
    print(result)
    assert oracle.execute("select count(*) from exports where found = 0").fetchone()[0] == 0
