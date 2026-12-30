import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

source = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📊️tables/🦀️.rs")
fixture = json.loads(Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🔣️adjacency-move.json").read_text(encoding="utf-8"))
text = source.read_text(encoding="utf-8")
a = text.find("    fn apply_row_mutation(")
if a < 0:
    a = text.index("    fn emit(")
apply_row = text[a:text.index("    /// 🔎️ The record", a)]
a = text.index("    fn adjacency(")
relocate = text[a:text.index("    fn sheet_row(", a)]
stub = r'''
#![allow(dead_code)]
use std::cmp::{max, min};
extern crate self as protocol;
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)] struct EntityId(String);
#[derive(Clone, Debug, Eq, PartialEq)] struct Header { id: EntityId, name: String }
#[derive(Clone, Debug, Eq, PartialEq)] struct Adjacency { header: Header, element_a_id: EntityId, element_b_id: EntityId, normalized: bool }
#[derive(Clone)] struct ProgramSnapshot { elements: Vec<EntityId>, adjacencies: Vec<Adjacency> }
fn normalize_pair(a: &EntityId, b: &EntityId) -> (EntityId, EntityId) { (min(a,b).clone(), max(a,b).clone()) }
mod leaves {
    pub mod disconnect_adjacency { pub(super) struct DisconnectAdjacency { pub(super) id: super::super::EntityId } }
    pub mod connect_adjacency { pub(super) struct ConnectAdjacency { pub(super) adjacency: super::super::Adjacency, pub(super) index: Option<usize> } }
}
enum ProgramMutation { DisconnectAdjacency(leaves::disconnect_adjacency::DisconnectAdjacency), ConnectAdjacency(leaves::connect_adjacency::ConnectAdjacency) }
enum Severity { Error, Fatal }
struct Message { level: Severity, message: String }
struct Outcome { diff: Option<Vec<Adjacency>>, messages: Vec<Message> }
impl Outcome { fn into_parts(self) -> (Option<Vec<Adjacency>>, Vec<Message>) { (self.diff, self.messages) } }
trait ColdMutation { fn diff(&self, base: &ProgramSnapshot) -> Outcome; }
impl ColdMutation for ProgramMutation {
    fn diff(&self, base: &ProgramSnapshot) -> Outcome {
        let mut rows = base.adjacencies.clone();
        let refuse = || Outcome { diff: None, messages: vec![Message { level: Severity::Error, message: "endpoint".into() }] };
        match self {
            Self::DisconnectAdjacency(op) => { if let Some(at) = rows.iter().position(|row| row.header.id == op.id) { rows.remove(at); } else { return refuse(); } }
            Self::ConnectAdjacency(op) => {
                let mut next = op.adjacency.clone();
                let pair = normalize_pair(&next.element_a_id, &next.element_b_id);
                if !base.elements.contains(&pair.0) || !base.elements.contains(&pair.1) { return refuse(); }
                let same = |row: &Adjacency| normalize_pair(&row.element_a_id, &row.element_b_id) == pair;
                if let Some(at) = rows.iter().position(|row| row.header.id == next.header.id) {
                    if !same(&rows[at]) { return refuse(); }
                    next.element_a_id = rows[at].element_a_id.clone();
                    next.element_b_id = rows[at].element_b_id.clone();
                    rows[at] = next;
                } else if let Some(at) = op.index {
                    rows.insert(at, next);
                } else if let Some(at) = rows.iter().position(same) {
                    next.header.id = rows[at].header.id.clone();
                    rows[at] = next;
                } else { (next.element_a_id, next.element_b_id) = pair; rows.push(next); }
            }
        }
        Outcome { diff: Some(rows), messages: Vec::new() }
    }
}
fn apply_diff_cold_into(delta: &Option<Vec<Adjacency>>, work: &mut ProgramSnapshot) -> Result<(), Message> { if let Some(rows) = delta { work.adjacencies.clone_from(rows); } Ok(()) }
enum TableProblem { Rejected }
struct ImportRun { work: ProgramSnapshot, mutations: Vec<ProgramMutation>, diagnostics: Vec<String> }
impl ImportRun {
    fn report(&mut self, _: TableProblem, _: &str, _: Option<usize>, text: &str) { self.diagnostics.push(text.into()); }
'''
stub = stub.replace("pub(super)", "pub(crate)")
main = r'''
fn edge(id: &str, name: &str, a: &str, b: &str) -> Adjacency {
    Adjacency { header: Header { id: EntityId(id.into()), name: name.into() }, element_a_id: EntityId(a.into()), element_b_id: EntityId(b.into()), normalized: true }
}
fn main() {
    let a = SPACE_A;
    let b = SPACE_B;
    let c = SPACE_C;
    let initial = [FIRST, SECOND];
    let start = || ImportRun { work: ProgramSnapshot { elements: vec![EntityId(a.into()), EntityId(b.into()), EntityId(c.into())], adjacencies: initial.to_vec() }, mutations: Vec::new(), diagnostics: Vec::new() };
    let mut refused = start();
    refused.adjacency(edge(&initial[0].header.id.0, INVALID, b, UNKNOWN), 2);
    refused.adjacency(edge(&initial[1].header.id.0, LATER, b, c), 3);
    assert_eq!(refused.work.adjacencies[0], initial[0]);
    assert_eq!(refused.work.adjacencies[1].header.name, LATER);
    assert_eq!(refused.mutations.len(), 1);
    assert_eq!(refused.diagnostics.len(), 1);
    let mut moved = start();
    moved.adjacency(edge(&initial[0].header.id.0, MOVED, c, b), 2);
    assert_eq!(moved.work.adjacencies, [edge(&initial[0].header.id.0, MOVED, b, c), initial[1].clone()]);
    assert_eq!(moved.mutations.len(), 2);
    let mut reversed = start();
    reversed.adjacency(edge(&initial[0].header.id.0, REVERSED, b, a), 2);
    assert_eq!(reversed.work.adjacencies, [edge(&initial[0].header.id.0, REVERSED, a, b), initial[1].clone()]);
    assert_eq!(reversed.mutations.len(), 1);
    println!("Actual import dispatch preserved the old edge after refusal, retained identity on an occupied pair and kept orientation on reversal.");
}
'''
for key, value in zip(("SPACE_A", "SPACE_B", "SPACE_C"), fixture["spaces"]):
    main = main.replace(key, json.dumps(value))
for key, row in zip(("FIRST", "SECOND"), fixture["rows"]):
    main = main.replace(key, "edge(" + ",".join(json.dumps(row[field]) for field in ("id", "name", "from", "to")) + ")")
for key, field in (("INVALID","invalidName"),("UNKNOWN","unknown"),("LATER","laterName"),("MOVED","movedName"),("REVERSED","reversedName")):
    main = main.replace(key, json.dumps(fixture[field]))
gen = Path(__file__).parent / "🗑️generated"
gen.mkdir(exist_ok=True)
with TemporaryDirectory(dir=gen, prefix="adjacency-") as work:
    src = Path(work) / "adjacency.rs"
    binary = Path(work) / ("adjacency.exe" if os.name == "nt" else "adjacency")
    src.write_text(stub + apply_row + relocate + "\n}\n" + main, encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", str(src), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
