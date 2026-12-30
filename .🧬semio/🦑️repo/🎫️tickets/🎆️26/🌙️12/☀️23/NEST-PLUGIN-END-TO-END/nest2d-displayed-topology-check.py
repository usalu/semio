from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

artifact = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
panel = next(artifact.glob("*editor/*panels/*artifact"))
fixture = json.loads(next(panel.glob("*tests/*fixtures/displayed-topology.json")).read_text())
scene = next(artifact.glob("*scene/🦀️.rs")).read_text()
ui = (panel / "🦀️.rs").read_text()
editor = next(artifact.glob("*editor/*artifact-editor/🦀️.rs")).read_text()
topology = editor.split("fn interaction_topology(", 1)[1].split("fn command_from_action(", 1)[0]
assert "scene::preview_placements(" in topology
assert "scene::with_preview(" not in topology

def block(text, declaration):
    start = text.index(declaration)
    opening = text.index("{", start)
    end, depth = opening + 1, 1
    while depth:
        depth += (text[end] == "{") - (text[end] == "}")
        end += 1
    return text[start:end]

functions = "\n".join([
    block(scene, "pub fn with_preview<"),
    block(scene, "pub fn with_preview_reserved"),
    block(scene, "pub fn preview_placements"),
    block(scene, "pub fn unplaced_keys_for"),
    block(ui, "fn waiting_copies"),
    block(ui, "pub fn interaction_topology_with_placements"),
])
with sqlite3.connect(":memory:") as db:
    db.executescript("create table authored(copy integer); create table preview(copy integer); create table reserved(copy integer);")
    for table, field in [("authored", "committed"), ("preview", "preview"), ("reserved", "reserved")]:
        db.executemany(f"insert into {table} values(?)", [(copy,) for copy in fixture[field]])
    copies = db.execute("""
        with recursive all_copies(copy) as (
            select 0 union all select copy+1 from all_copies where copy+1 < ?
        ), displayed(copy, phase, seq) as (
            select copy,0,rowid from authored
            union all
            select p.copy,1,min(rowid) from preview p
            where p.copy in (select copy from all_copies)
              and p.copy not in (select copy from reserved)
              and p.copy not in (select copy from authored)
            group by p.copy
        ), waiting as (
            select copy,2,copy from all_copies where copy not in (select copy from displayed)
        )
        select copy from (select * from displayed union all select * from waiting) order by phase,seq
    """, (fixture["quantity"],)).fetchall()
expected = ["part:a", "stock:s"] + [f"copy:a#{copy}" for (copy,) in copies]
assert expected == fixture["topology"]

stub = r"""
#![allow(dead_code, private_interfaces)]
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)] struct Nest2dInstanceKey { part_id: String, copy: u32 }
#[derive(Clone)] struct Nest2dPlacement { part_id: String, copy: u32, stock_id: String, stock_copy: u32, pinned: bool, pose: u32 }
impl Nest2dPlacement { fn key(&self) -> Nest2dInstanceKey { Nest2dInstanceKey { part_id: self.part_id.clone(), copy: self.copy } } }
use std::sync::atomic::{AtomicUsize, Ordering};
static GEOMETRY_POINTS_CLONED: AtomicUsize = AtomicUsize::new(0);
struct Kind { id: String, quantity: u32, geometry: Vec<[f64;2]> }
impl Clone for Kind {
    fn clone(&self) -> Self {
        GEOMETRY_POINTS_CLONED.fetch_add(self.geometry.len(), Ordering::Relaxed);
        Self { id: self.id.clone(), quantity: self.quantity, geometry: self.geometry.clone() }
    }
}
#[derive(Clone)] struct Rules { linear: Option<Linear> }
#[derive(Clone)] struct Linear { elements: Vec<Nest2dInstanceKey> }
#[derive(Clone)]
struct Nest2dSnapshot {
    parts: Vec<Kind>, stock: Vec<Kind>, placements: Vec<Nest2dPlacement>, waiting_reservations: Vec<Nest2dInstanceKey>,
    rules: Rules, linear_result: Option<()>, linear_stage: Option<()>,
}
struct TopologyNode { id: String, granularity: String, parent: Option<String> }
struct DomainTopology { ordered: Vec<TopologyNode> }
struct InteractionTopology { domains: BTreeMap<String,DomainTopology> }
const DOMAIN: &str = "nest2d";
fn granularity(_: &str) -> &str { "instance" }
mod semio_s_plugin_nest_engine { pub mod planar { pub mod compiled { pub const MAX_INSTANCES: usize = 20000; } } }
mod scene {
    pub use crate::unplaced_keys_for;
    pub mod interaction {
        pub fn copy_id(part: &str, copy: u32) -> String { format!("copy:{part}#{copy}") }
        pub fn linear_id(part: &str, copy: u32) -> String { format!("linear:{part}#{copy}") }
    }
}
FUNCTIONS
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let copies = |index: usize| args[index].split(',').map(|n| n.parse::<u32>().unwrap());
    let row = |copy| Nest2dPlacement { part_id: "a".into(), stock_id: "s".into(), copy, stock_copy: 0, pinned: false, pose: 0 };
    let points: usize = args[4].parse().unwrap();
    let document = Nest2dSnapshot {
        parts: vec![Kind { id: "a".into(), quantity: args[0].parse().unwrap(), geometry: vec![[0.0, 0.0]; points] }],
        stock: vec![Kind { id: "s".into(), quantity: 1, geometry: vec![[0.0, 0.0]; points] }],
        placements: copies(1).map(row).collect(),
        waiting_reservations: copies(3).map(|copy| Nest2dInstanceKey { part_id: "a".into(), copy }).collect(),
        rules: Rules { linear: None }, linear_result: None, linear_stage: None,
    };
    let preview = copies(2).map(row).collect::<Vec<_>>();
    let empty = BTreeSet::new();
    let prior = with_preview(&document, &preview, &empty);
    assert_eq!(GEOMETRY_POINTS_CLONED.swap(0, Ordering::Relaxed), points * 2);
    let prior = interaction_topology_with_placements(&prior, &prior.placements);
    let placements = preview_placements(&document, &preview, &empty, &empty);
    let topology = interaction_topology_with_placements(&document, &placements);
    assert_eq!(GEOMETRY_POINTS_CLONED.load(Ordering::Relaxed), 0);
    assert!(topology.domains[DOMAIN].ordered.iter().map(|node| &node.id)
        .eq(prior.domains[DOMAIN].ordered.iter().map(|node| &node.id)));
    print!("{}", topology.domains[DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect::<Vec<_>>().join(","));
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    directory = Path(scratch)
    test = directory / "check.rs"
    binary = directory / "check"
    test.write_text(stub.replace("FUNCTIONS", functions))
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(test), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture["quantity"]), *(",".join(map(str, fixture[field])) for field in ("committed", "preview", "reserved")), str(fixture["geometryPoints"])], text=True)
    assert actual.split(",") == expected, actual
print("Displayed topology copies 0 geometry points instead of 20,000 and matches SQLite ordering")
