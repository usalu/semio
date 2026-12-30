from pathlib import Path
import json
import subprocess
import sqlite3

root = Path(__file__).parent
planar = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (planar / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
function = source[source.index("fn selection_step("):source.index("\nfn guard_transform(")]
fixture = json.loads((planar / "✏️editor/🧪️tests/🧫️fixtures/keyboard-selection.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table copies (position integer, id text)")
    db.executemany("insert into copies values (?, ?)", enumerate(fixture["planar"]))
    for case in fixture["partAnchors"]:
        part = case["selected"][5:]
        row = db.execute("select position from copies where id = ?", ("copy:" + part + "#0",)).fetchone()[0]
        assert db.execute("select id from copies where position = ?", (row,)).fetchone()[0] == case["forward"]
        assert db.execute("select id from copies where position = ?", ((row - 1) % len(fixture["planar"]),)).fetchone()[0] == case["backward"]
checks = "\n".join('assert_eq!(selection_step(&d, &[{:?}.into()], true).as_deref(), Some({:?}));\nassert_eq!(selection_step(&d, &[{:?}.into()], false).as_deref(), Some({:?}));'.replace('{:?}', '{}').format(*(json.dumps(case[k]) for k in ('selected','forward','selected','backward'))) for case in fixture['partAnchors'])
prefix = r'''use std::collections::BTreeSet;
struct Row { id:String, quantity:u32 } struct Element { part_id:String, copy:u32 } struct Plan { elements:Vec<Element> } struct Rules { linear:Option<Plan> } struct Nest2dSnapshot { stock:Vec<Row>, parts:Vec<Row>, rules:Rules }
mod scene { pub mod interaction { pub fn copy_id(id:&str,n:u32)->String { format!("copy:{id}#{n}") } pub fn linear_id(id:&str,n:u32)->String { format!("linear:copy:{id}#{n}") } pub fn parse_linear(s:&str)->Option<(&str,u32)> { let (id,n)=s.strip_prefix("linear:copy:")?.rsplit_once('#')?; Some((id,n.parse().ok()?)) } } }
mod operations { pub struct Key { pub part_id:String,pub copy:u32 } pub fn parse_instance(s:&str)->Option<Key> { let (id,n)=s.strip_prefix("copy:")?.rsplit_once('#')?;Some(Key{part_id:id.into(),copy:n.parse().ok()?}) } }
'''
main = r'''fn main() { let d=Nest2dSnapshot { stock:vec![Row{id:"board".into(),quantity:1}], parts:vec![Row{id:"a".into(),quantity:3},Row{id:"b".into(),quantity:1}], rules:Rules{linear:None} }; CHECKS println!("part anchors passed"); }'''.replace('CHECKS', checks)
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
code = generated / "part-anchor.rs"
binary = generated / "part-anchor"
try:
    code.write_text(prefix + function + main)
    rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
    subprocess.run([str(rustc), "--edition=2021", str(code), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    code.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("SQLite fixture oracle passed")
