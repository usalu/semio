import json, sqlite3, subprocess, tempfile
from pathlib import Path
root = Path.cwd()
ticket = Path(__file__).parent
rows = json.loads((ticket / "panel-find.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(owner integer, generation integer, tab integer, before_deadline integer, focus integer)")
db.executemany("insert into cases values (:owner,:generation,:tab,:before_deadline,:focus)", rows)
assert db.execute("select count(*) from cases where focus != (owner and generation and tab and before_deadline)").fetchone()[0] == 0
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖱️pointer-input/🦀️.rs").read_text()
start = source.index("fn panel_find_current_v1(")
end = source.index("\n}", start) + 2
checks = "\n".join("assert_eq!(panel_find_current_v1(%s), %s);" % (", ".join(str(row[k]).lower() for k in ("owner", "generation", "tab", "before_deadline")), str(row["focus"]).lower()) for row in rows)
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as folder:
    path = Path(folder)
    (path / "main.rs").write_text(source[start:end] + "\nfn main() {\n" + checks + "\n}\n")
    subprocess.run(["rustc", str(path / "main.rs"), "-o", str(path / "check")], check=True)
    subprocess.run([str(path / "check")], check=True)
fixture = json.loads((ticket / "panel-find-surfaces.json").read_text())
db.execute("create table surface(id text, key text, visible integer)")
db.executemany("insert into surface values (:id,:key,:visible)", fixture["surfaces"])
for case in fixture["cases"]:
    found = db.execute("select id from surface where id = ? and key = ? and visible = 1", (case["surface"], case["key"])).fetchone()
    assert (found[0] if found else None) == case["expected"]
ledger = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🎯️chrome-ledger/🦀️.rs").read_text()
scoped = ledger.split("pub fn visible_retained_accessibility_target_in_window(", 1)[1].split("\n}", 1)[0]
assert "accessibility_window_is_visible(window_id)" in scoped and "engine.tree(window_id)?" in scoped and "node.key == key" in scoped
print("SQLite and extracted Rust: %d ownership and %d surface cases passed" % (len(rows), len(fixture["cases"])))
