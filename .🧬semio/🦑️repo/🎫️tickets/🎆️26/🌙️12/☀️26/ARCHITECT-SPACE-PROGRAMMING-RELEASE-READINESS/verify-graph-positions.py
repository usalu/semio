import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


EDITOR = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")


def points(values):
    return ",".join(
        f"config::GraphNodePosition {{ node_id: {json.dumps(value['nodeId'])}.into(), x: {float(value['x'])}, y: {float(value['y'])} }}"
        for value in values
    )


def main():
    fixture = json.loads((EDITOR / "🧪️tests/🔬️unit/graph-position.json").read_text())
    renderer = (EDITOR / "🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs").read_text()
    geometry = renderer[renderer.index("pub fn graph_ring_radius("):renderer.index("pub fn graph_media_json(")]
    constants = "\n".join(line for line in renderer.splitlines() if line.startswith("pub const ARCHITECT_GRAPH_"))
    command = (EDITOR / "🎮️commands/🕸️graph/🦀️.rs").read_text()
    reducer_start = command.index("    fn shifted_positions(")
    reducer = command[reducer_start:command.index("    #[cfg(test)]", reducer_start)]
    nodes = ",".join(f"Element {{ header: Header {{ id: EntityId({json.dumps(node)}.into()) }} }}" for node in fixture["nodeIds"])
    moves = ",".join(
        f"movement(&{json.dumps(row['nodeIds'])}, {float(row['dx'])}, {float(row['dy'])})"
        for row in fixture["operations"]
    )
    source = f"""
use std::collections::{{BTreeMap, HashMap}};
mod config {{
    #[derive(Debug, PartialEq)]
    pub struct GraphNodePosition {{ pub node_id: String, pub x: f64, pub y: f64 }}
}}
struct ProgramSnapshot {{ elements: Vec<Element> }}
struct Element {{ header: Header }}
struct Header {{ id: EntityId }}
struct EntityId(String);
struct Drag {{ node_ids: Vec<String>, dx: f64, dy: f64 }}
enum NodeGraphEditRow {{ Move(Drag), Delete }}
#[derive(Debug)]
struct Fault;
impl From<&str> for Fault {{ fn from(_: &str) -> Self {{ Self }} }}
fn movement(ids: &[&str], dx: f64, dy: f64) -> NodeGraphEditRow {{
    NodeGraphEditRow::Move(Drag {{ node_ids: ids.iter().map(|id| (*id).into()).collect(), dx, dy }})
}}
{constants}
{geometry}
{reducer}
fn main() {{
    let program = ProgramSnapshot {{ elements: vec![{nodes}] }};
    let prior = &[{points(fixture["before"])}][..];
    let after = shifted_positions(&program, prior, vec![{moves}]).unwrap();
    assert_ne!(after, prior);
    assert_eq!(after, [{points(fixture["after"])}]);
    let base = graph_node_position(0, 3, graph_ring_radius(3));
    let first = shifted_positions(&program, &[], vec![movement(&["space-a"], 2.0, -3.0)]).unwrap();
    assert_eq!((first[0].x, first[0].y), (base.0 + 2.0, base.1 - 3.0));
    assert!(shifted_positions(&program, prior, vec![movement(&["space-a"], 1.0, 1.0), NodeGraphEditRow::Delete]).is_err());
    assert!(shifted_positions(&program, prior, vec![movement(&["removed-space"], 1.0, 1.0)]).is_err());
    let huge = config::GraphNodePosition {{ node_id: "space-a".into(), x: f64::MAX, y: 0.0 }};
    assert!(shifted_positions(&program, &[huge], vec![movement(&["space-a"], f64::MAX, 0.0)]).is_err());
}}
"""
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    try:
        with TemporaryDirectory(prefix="g-", dir=generated) as scratch:
            path = Path(scratch)
            code = path / "graph.rs"
            binary = path / ("graph.exe" if os.name == "nt" else "graph")
            code.write_text(source)
            subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition", "2024", str(code), "-o", str(binary)], check=True)
            subprocess.run([binary], check=True)
    finally:
        if not any(generated.iterdir()):
            generated.rmdir()
    print("Graph positioning preserves cumulative motion, initial layout, and complete rejection of invalid batches.")


if __name__ == "__main__":
    main()
