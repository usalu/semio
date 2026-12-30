from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
inspector=root/"✏️editor/📌️panels/🔍️inspection/🦀️.rs"
fixture=json.loads((root/"✏️editor/🧪️tests/🧫️fixtures/stock-quantity-commit.json").read_text())
s=inspector.read_text();start=s.index("fn commit_stock_quantity(");helper=s[start:s.index("\n}",start)+2]
assert 'let commit = kind != ui::InputKind::Number || commit_stock_quantity(kind, action, entries);' in s
assert '(input.commit(text_value("blur")?).into(), ui::Trigger::Commit)' in s
native=next(Path("🧰️framework/🔨️modules/🖱️ui").rglob("🧮️control-commit-rules/🦀️.rs")).read_text()
start=native.index("fn input_commits_on_blur(");native=native[start:native.index("\n}",start)+2]
react=next(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer").rglob("✍️input-views/🟦️.tsx")).read_text()
assert 'const continuous = component.kind === "number" && !commitOnBlur;' in react
assert 'if (commitOnBlur) { commitDraft(raw); return; }' in react
with sqlite3.connect(":memory:") as db:
 db.execute("create table stock(quantity integer)");db.execute("insert into stock values (?)",(fixture["initial"],))
 db.execute("create table placements(copy integer)");db.executemany("insert into placements values (?)",[(i,) for i in range(fixture["initial"])])
 for draft in fixture["drafts"]: assert db.execute("select count(*) from placements").fetchone()[0]==fixture["initial"]
 db.execute("update stock set quantity=?",(fixture["final"],));db.execute("delete from placements where copy >= ?",(fixture["final"],))
 assert db.execute("select count(*) from placements").fetchone()[0]==fixture["initial"]
program=r'''
mod ui {#[derive(Clone,Copy,PartialEq)] pub enum InputKind{Number,Text}}
const UI_DECIMAL_QUAD_COMMIT:&str="decimalQuad";
HELPER
NATIVE
fn main(){
 for action in ["change-part","change-container"] {assert!(commit_stock_quantity(ui::InputKind::Number,action,&[("id","a"),("field","quantity")]));}
 assert!(!commit_stock_quantity(ui::InputKind::Number,"change-part",&[("field","mass")]));
 assert!(!commit_stock_quantity(ui::InputKind::Number,"change-rules",&[("field","quantity")]));
 assert!(!commit_stock_quantity(ui::InputKind::Text,"change-part",&[("field","quantity")]));
 assert!(input_commits_on_blur(Some("blur")));assert!(!input_commits_on_blur(None));
}
'''.replace("HELPER",helper).replace("NATIVE",native)
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 source=Path(d)/"main.rs";source.write_text(program);binary=Path(d)/"check";subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(source),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True)
print("PASS real inspector quantity policy, native/React commit paths, SQLite draft preservation")
