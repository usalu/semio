from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
base = next(Path("✏️s").glob("🔌*/🪺*/🗿*/🧊*/🏅*/🔖*/🪆*/✳*"))
prior = (ticket / "spatial-waiting-reservation-check.py").read_text()
quotes = chr(34) * 3
stub = prior.split("stub = r" + quotes, 1)[1].split(quotes, 1)[0]
stub = stub.replace("use std::collections::BTreeMap;", "use std::collections::{BTreeMap, BTreeSet};")
stub = stub.replace("container_copy:u32,pose:Pose3d", "container_copy:u32,pose:Pose3d,pinned:bool")
stub = stub.replace("container_copy:0,pose:", "container_copy:0,pinned:false,pose:")
stub = stub.replace('fn inventory_row_source<T>(_:&T)->String {"source".into()}', 'fn inventory_row_source<T: std::fmt::Debug>(row:&T)->String {format!("{row:?}")}')
stub = stub.replace("#[derive(Clone)] struct Container", "#[derive(Clone,Debug)] struct Container")
stub = stub.replace("container_sources:Option<Vec<String>>}", "container_sources:Option<Vec<String>>,packing_source:Option<String>}")
stub += '\nfn packing_source(_: &Nest3dSnapshot) -> String { "packing".into() }\n'
schema = next(base.glob("🧬*/🧬*/🧷*/🦀*")).read_text()
engine = schema[schema.index("impl ChangeCopyStates {"):schema.index("impl<Op> MutationKind")]
operations = next(base.glob("✏*/🧮*/🦀*")).read_text()
editor = operations[operations.index("fn observed_copy("):operations.index("pub fn verified_pin_copies(")]
guard = operations[operations.index("pub fn guard_changes("):operations.index("pub fn verified_linked_changes(")]
fill = next(base.parents[3].glob("*modules/*fill/🦀️.rs")).read_text()
batch = fill[fill.index("pub fn copy_state_batch_with_source("):fill.index("/// 🧮️ Solver state retained")]
glue = '''
struct ChangePlacement { expected: Option<Placement3d>, replacement: Option<Placement3d> }
struct ChangePlacements { changes: Vec<ChangePlacement> }
struct MovePlacements { placements: Vec<Placement3d> }
struct Keys { keys: Vec<PlacementKey> }
enum Nest3dMutation {
    ChangeCopyStates(ChangeCopyStates), MovePlacements(MovePlacements), ChangePlacement(ChangePlacement),
    ChangePlacements(ChangePlacements), PinPlacements(Keys), UnpinPlacements(Keys),
}
fn parse_key(id: &str) -> Option<PlacementKey> { Some(key(id.parse().ok()?)) }
fn row(copy: u32) -> Placement3d {
    let CopyState3d::Placed { placement } = state(copy, "placed:p1") else { unreachable!() };
    placement
}
fn apply(document: &mut Nest3dSnapshot, operation: &ChangeCopyStates) -> ChangeCopyStates {
    let (placements, reservations, inverse) = operation.successor::<Op>(document).unwrap().unwrap();
    document.placements = placements;
    document.waiting_reservations = reservations;
    inverse
}
fn main() {
    let mut document = Nest3dSnapshot { parts: vec![Part { id: "beam".into(), quantity: 3 }],
       containers: vec![Container { id: "bin".into(), quantity: 1 }],
       placements: vec![row(0)], waiting_reservations: vec![key(2)] };
    let mixed = pin_copies(&document, &document.placements, &["0".into(), "1".into(), "2".into()], true);
    let [Nest3dMutation::ChangeCopyStates(batch)] = mixed.as_slice() else { panic!("expected guarded batch") };
    assert_eq!(batch.changes.len(), 2);
    let inverse = apply(&mut document, batch);
    assert_eq!(document.waiting_reservations, [key(1), key(2)]);
    assert!(document.placements[0].pinned);
    assert!(batch.successor::<Op>(&document).is_err());
    apply(&mut document, &inverse);
    assert_eq!(document.waiting_reservations, [key(2)]);
    assert_eq!(document.placements, [row(0)]);

    let preview = [Placement3d { pinned: true, ..row(0) }, row(1)];
    assert!(pin_copies(&document, &preview, &["1".into(), "9999".into()], false).is_empty());
    let selected = pin_copies(&document, &preview, &["1".into(), "1".into()], true);
    let [Nest3dMutation::ChangeCopyStates(batch)] = selected.as_slice() else { panic!("expected preview pin") };
    assert_eq!(batch.changes.len(), 1);
    assert_eq!(batch.changes[0].key, key(1));

    let drop = Nest3dMutation::MovePlacements(MovePlacements { placements: vec![row(2)] });
    let changes = guard_changes(&document, vec![drop], &[key(2)]);
    let [Nest3dMutation::ChangeCopyStates(batch)] = changes.as_slice() else { panic!("expected guarded drop") };
    document.parts[0].quantity = 4;
    assert!(batch.successor::<Op>(&document).is_err());
    document.parts[0].quantity = 3;
    let inverse = apply(&mut document, batch);
    assert!(document.waiting_reservations.is_empty());
    assert_eq!(document.placements, [row(0), Placement3d { pinned: true, ..row(2) }]);
    apply(&mut document, &inverse);
    assert_eq!(document.waiting_reservations, [key(2)]);
    assert_eq!(document.placements, [row(0)]);
    println!("Actual spatial editor command planners passed mixed pin, guarded drop and inverse checks.");
}
'''
guard = chr(10).join(line for line in guard.splitlines() if not line.startswith("    use crate::schema::mutations::"))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    file = Path(temp) / "editor_check.rs"
    binary = file.with_suffix("")
    file.write_text(stub + engine + batch + editor + guard + glue)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(file), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
