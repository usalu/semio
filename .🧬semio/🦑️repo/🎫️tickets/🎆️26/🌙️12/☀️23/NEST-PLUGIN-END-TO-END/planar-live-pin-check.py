from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").glob("🔌*/🪺*/🗿*/◻*/🏅*/🔖*/🪆*/✳*"))
editor = next(root.glob("✏*"))
fixture = json.loads(next(editor.glob("🧪*/🧫*/live-copy-pin.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table copies(copy integer primary key, committed real, visible real, pinned integer, reserved integer)")
    db.executemany("insert into copies values(?,?,?,?,?)", [(0,0,fixture["previewDelta"],0,0),(1,30,30+fixture["previewDelta"],1,0),(2,None,None,0,1)])
    poses = db.execute("select case when pinned then committed else coalesce(visible, committed) end from copies where not reserved order by copy").fetchall()
    assert poses == [(fixture["previewDelta"],),(30,)]
    assert db.execute("select count(*) from copies where committed is null and not reserved").fetchone() == (0,)
    assert str(db.execute("select copy+1 from copies where reserved").fetchone()[0]) == fixture["waitingCopyOrdinal"]

ticket = Path(__file__).parent
prior = (ticket / "planar-reservation-leaf-check.py").read_text()
mark = chr(39) * 3
stub = prior.split("prefix = r" + mark, 1)[1].split(mark, 1)[0].split("struct Delta<T>", 1)[0]
stub = stub.replace("stock_id:String,token:String", "stock_id:String,stock_copy:u32,pinned:bool,token:String")
stub = stub.replace('stock_id:"board".into(),token', 'stock_id:"board".into(),stock_copy:0,pinned:false,token')
stub = stub.replace('"beam".into()', '"a".into()')
schema = next(root.glob("🧬*/🧬*/🧷*/🦀*")).read_text()
mutation = schema[schema.index("impl ChangeCopyStates {"):schema.index("impl<Op> MutationKind")]
operations = next(editor.glob("🧮*/🦀*")).read_text()
pin = operations[operations.index("pub fn copy_state("):operations.index("/// 🛡️ Freezes the document state expected")].replace("pub(super) ", "")
inventory_source = next(editor.glob("**/🪟*/📦*inventory/🦀*")).read_text()
inventory = inventory_source[inventory_source.index("pub(super) struct Inventory"):].replace("pub(super) ", "")
parts = next(editor.glob("**/🪟*/🧩*/🦀*")).read_text()
drag = parts[parts.index("fn manual_payload("):parts.index("/// 🖼️ The parts table.")].replace("pub(super) ", "").replace("crate::editor::nest2d::operations::parse_instance","parse_instance")
body = """
enum Nest2dMutation { ChangeCopyStates(ChangeCopyStates) }
fn parse_instance(id: &str) -> Option<Nest2dInstanceKey> {
    let (part, copy) = id.strip_prefix("copy:")?.rsplit_once('#')?;
    Some(Nest2dInstanceKey { part_id: part.into(), copy: copy.parse().ok()? })
}
mod semio_framework_pack_json {
    pub type Value = std::collections::BTreeMap<String,String>;
    pub fn object(rows: impl IntoIterator<Item=(String,String)>) -> Value { rows.into_iter().collect() }
}
fn text(value: impl ToString) -> String { value.to_string() }
fn main() {
    let mut doc = make_doc(3);
    doc.placements = vec![row(0,"authored"), Nest2dPlacement { pinned: true, ..row(1,"pinned") }];
    let visible = vec![row(0,"moved"), row(1,"stale-pinned")];
    let ids = [ACTIVE, PINNED, WAITING].map(str::to_owned);
    let all = pin_copies(&doc,&visible,&ids,true);
    let [Nest2dMutation::ChangeCopyStates(batch)] = all.as_slice() else { panic!("expected one event") };
    assert_eq!(batch.changes.len(),2);
    let (keys, undo) = batch.admit::<DummyOp>(&doc).unwrap().unwrap();
    let next = batch.diff_for(&doc,&keys).apply(&doc);
    assert_eq!(next.placements[0], Nest2dPlacement { pinned: true, ..visible[0].clone() });
    assert_eq!(next.placements[1], doc.placements[1]);
    assert_eq!(next.waiting_reservations, [key(2)]);
    let (undo_keys, _) = undo.admit::<DummyOp>(&next).unwrap().unwrap();
    assert_eq!(undo.diff_for(&next,&undo_keys).apply(&next),doc);
    doc.placements[0].token = "peer".into();
    assert!(batch.admit::<DummyOp>(&doc).is_err());
    let released = pin_copies(&next,&visible,&ids,false);
    let [Nest2dMutation::ChangeCopyStates(release)] = released.as_slice() else { panic!("expected release") };
    let (keys, _) = release.admit::<DummyOp>(&next).unwrap().unwrap();
    let unpinned = release.diff_for(&next,&keys).apply(&next);
    assert_eq!(unpinned.placements[0].token,"moved");
    assert!(!unpinned.placements[0].pinned);
    assert!(unpinned.waiting_reservations.is_empty());
    let stale = [row(2,"stale")];
    let inventory = project(&next,&stale);
    assert!(!inventory.manual.contains("a"));
    assert_eq!(inventory.placed.get("a"),Some(&2));
    assert!(manual_payload(&inventory,"part:a",None).is_none());
    let exact = selected_waiting(&next,&inventory,&[WAITING.into()]).unwrap();
    let payload = manual_payload(&inventory, "part:a", Some(&exact)).expect("explicit waiting copy");
    assert_eq!(payload.get("copy").unwrap(),ORDINAL);
    println!("Actual pin, copy-state, and inventory helpers passed live pose, stale commit, undo, and explicit reserved drag checks.");
}
"""
for token, name in {"ACTIVE":"active","PINNED":"alreadyPinned","WAITING":"waiting","ORDINAL":"waitingCopyOrdinal"}.items():
    body = body.replace(token, json.dumps(fixture[name]))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(dir=generated) as work:
        main = Path(work) / "check.rs"
        binary = main.with_suffix("")
        main.write_text(stub + mutation + pin + inventory + drag + body)
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(main), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
