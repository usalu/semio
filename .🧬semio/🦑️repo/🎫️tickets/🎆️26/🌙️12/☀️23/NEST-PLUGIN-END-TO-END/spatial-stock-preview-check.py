import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").rglob("🧊️3d"))
editor = next(p for p in root.rglob("✏️editor") if (p / "🧭️dispatch").exists())
fixture = json.loads(next(editor.rglob("spatial-stock-preview.json")).read_text())
with sqlite3.connect(":memory:") as database:
    for table in ("parts", "targets"):
        database.execute(f"create table {table} (id text primary key, quantity integer)")
        database.executemany(f"insert into {table} values (?, ?)", fixture[table].items())
    database.execute("create table preview (part text, copy integer, target text, target_copy integer)")
    database.executemany("insert into preview values (:part, :copy, :target, :targetCopy)", fixture["preview"])
    observed = database.execute("""
        select 'copy:' || preview.part || '#' || preview.copy
        from preview join parts on preview.part = parts.id join targets on preview.target = targets.id
        where preview.copy < parts.quantity and preview.target_copy < targets.quantity
        order by preview.rowid
    """)
    assert [key for key, in observed] == fixture["visible"]

source = (editor / "🧭️dispatch" / "🦀️.rs").read_text()
start = source.index("fn retain_current_stock(")
end = source.index("\npub(crate) fn preview_for_action", start)
part = lambda id, count: f'Stock {{ id: "{id}".into(), quantity: {count} }}'
row = lambda p, c, t, tc: f'Placement3d {{ part_id: "{p}".into(), copy: {c}, container_id: "{t}".into(), container_copy: {tc} }}'
program = r"""
#[derive(Clone, Debug, PartialEq)]
struct Placement3d { part_id: String, copy: u32, container_id: String, container_copy: u32 }
enum Nest3dEditorCommand { Pin {}, PinAll, Other }
struct Stock { id: String, quantity: u32 }
struct Nest3dSnapshot { parts: Vec<Stock>, containers: Vec<Stock>, waiting_reservations: Vec<tools::nest::Key> }
impl Placement3d { fn placement_key(&self) -> tools::nest::Key { tools::nest::Key { part_id: self.part_id.clone(), copy: self.copy } } }
mod tools {
    pub mod nest {
        #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
        pub(crate) struct Key { pub part_id: String, pub copy: u32 }
        pub(crate) struct WaitingDrag { pub key: Key }
        pub(crate) struct Volume { pub instance: Key }
        pub(crate) struct Nest3dRunView { pub live: Vec<crate::Placement3d>, pub best: Vec<crate::Placement3d>, pub waiting_drag: Vec<WaitingDrag>, pub held_box_volumes: Vec<Volume>, pub held_reservations_in_targets: Vec<Key> }
    }
}
FN
fn main() {
    assert!(adopts_solver_pin(&Nest3dEditorCommand::Pin {}));
    assert!(adopts_solver_pin(&Nest3dEditorCommand::PinAll));
    assert!(!adopts_solver_pin(&Nest3dEditorCommand::Other));
    let doc = Nest3dSnapshot { parts: vec![PARTS], containers: vec![TARGETS], waiting_reservations: Vec::new() };
    let rows = vec![ROWS];
    let mut preview = tools::nest::Nest3dRunView { live: rows.clone(), best: rows, waiting_drag: Vec::new(), held_box_volumes: Vec::new(), held_reservations_in_targets: Vec::new() };
    retain_current_stock(&doc, &mut preview);
    assert_eq!(preview.best, preview.live);
    assert_eq!(preview.live.into_iter().map(|row| format!("copy:{}#{}", row.part_id, row.copy)).collect::<Vec<_>>(), vec!VISIBLE);
}
""".replace("PARTS", ", ".join(part(*args) for args in fixture["parts"].items())).replace("TARGETS", ", ".join(part(*args) for args in fixture["targets"].items())).replace("ROWS", ", ".join(row(v["part"], v["copy"], v["target"], v["targetCopy"]) for v in fixture["preview"])).replace("VISIBLE", json.dumps(fixture["visible"])).replace("FN", source[start:end])
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / "stock-preview.rs"
    binary = Path(work) / "stock-preview"
    source.write_text(program)
    subprocess.run([rustc, "--edition=2021", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
print("PASS real preview stock filtering and independent SQLite join")
