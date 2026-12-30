import json
import os
import sqlite3
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


SOURCE = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🎁️outputs-and-reports/🦀️.rs")
SPACES = [("z", "Studio"), ("a", "Reception"), ("b", "Archive"), ("m", "Storage")]
LINKS = [("z", "b", "Required", 1.0), ("b", "z", "Prohibited", 2.0), ("x", "a", "Required", 4.0), ("z", "z", "Required", 5.0)]
REQUIREMENTS = [("r1", "Access", ["a", "m"]), ("r2", "Capacity", ["z", "z", "outside"])]


def oracle():
    connection = sqlite3.connect(":memory:")
    with connection:
        connection.executescript(
            "CREATE TABLE space(id TEXT PRIMARY KEY, label TEXT);"
            "CREATE TABLE link(a TEXT, b TEXT, kind TEXT, weight REAL);"
            "CREATE TABLE requirement(id TEXT PRIMARY KEY, label TEXT);"
            "CREATE TABLE trace(requirement TEXT, space TEXT);"
        )
        connection.executemany("INSERT INTO space VALUES (?,?)", SPACES)
        connection.executemany("INSERT INTO link VALUES (?,?,?,?)", LINKS)
        connection.executemany("INSERT INTO requirement VALUES (?,?)", [(key, name) for key, name, _ in REQUIREMENTS])
        connection.executemany("INSERT INTO trace VALUES (?,?)", [(key, space) for key, _, targets in REQUIREMENTS for space in targets])
        adjacency = ["\t" + "\t".join(row[0] for row in connection.execute("SELECT label FROM space ORDER BY id"))]
        for key, name in connection.execute("SELECT id, label FROM space ORDER BY id"):
            cells = connection.execute(
                "SELECT CASE WHEN id = ? THEN '.' ELSE coalesce((SELECT kind || '/' || printf('%.1f', weight)"
                " FROM link WHERE (a = ? AND b = id) OR (b = ? AND a = id) ORDER BY rowid LIMIT 1), '-') END"
                " FROM space ORDER BY id", (key, key, key),
            )
            adjacency.append("\t".join([name, *(cell for cell, in cells)]))
        requirements = ["Requirement\t" + "\t".join(row[0] for row in connection.execute("SELECT label FROM space ORDER BY rowid"))]
        for key, name in connection.execute("SELECT id, label FROM requirement ORDER BY rowid"):
            cells = connection.execute(
                "SELECT CASE WHEN EXISTS(SELECT 1 FROM trace WHERE requirement = ? AND space = id) THEN 'X' ELSE '-' END"
                " FROM space ORDER BY rowid", (key,),
            )
            requirements.append("\t".join([name, *(cell for cell, in cells)]))
    connection.close()
    return adjacency, requirements


def rust_literal(value):
    return json.dumps(value, ensure_ascii=False)


def fixture(adjacency, requirements):
    elements = ",".join(f"element({rust_literal(key)}, {rust_literal(name)})" for key, name in SPACES)
    links = ",".join(f"link({rust_literal(a)}, {rust_literal(b)}, AdjacencyKind::{kind}, {weight})" for a, b, kind, weight in LINKS)
    requirement_rows = ",".join(
        f"requirement({rust_literal(name)}, &[{','.join(map(rust_literal, spaces))}])" for _, name, spaces in REQUIREMENTS
    )
    return f"""
use std::collections::{{BTreeMap, HashMap, HashSet}};
use std::fmt::Write as _;
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct EntityId(String);
struct Header {{ id: EntityId, name: String }}
struct Element {{ header: Header }}
#[derive(Debug)]
enum AdjacencyKind {{ Required, Prohibited }}
struct Adjacency {{ element_a_id: EntityId, element_b_id: EntityId, kind: AdjacencyKind, weight: f64 }}
struct Requirement {{ header: Header, element_ids: Vec<EntityId> }}
struct ProgramSnapshot {{ elements: Vec<Element>, adjacencies: Vec<Adjacency>, requirements: Vec<Requirement> }}
enum ReportKind {{ RequirementsMatrix, AdjacencyMatrix }}
struct ProgramReport {{ kind: ReportKind, title: String, generated_at: String, sections: Vec<ReportSection>, entity_ids: Vec<EntityId> }}
struct ReportSection {{ heading: String, body: String, bullets: Vec<String> }}
fn timestamp(_: &ProgramSnapshot) -> String {{ String::new() }}
fn element(id: &str, name: &str) -> Element {{ Element {{ header: Header {{ id: EntityId(id.into()), name: name.into() }} }} }}
fn link(a: &str, b: &str, kind: AdjacencyKind, weight: f64) -> Adjacency {{ Adjacency {{ element_a_id: EntityId(a.into()), element_b_id: EntityId(b.into()), kind, weight }} }}
fn requirement(name: &str, ids: &[&str]) -> Requirement {{
    Requirement {{ header: Header {{ id: EntityId(name.into()), name: name.into() }}, element_ids: ids.iter().map(|id| EntityId((*id).into())).collect() }}
}}
fn main() {{
    let program = ProgramSnapshot {{ elements: vec![{elements}], adjacencies: vec![{links}], requirements: vec![{requirement_rows}] }};
    let adjacency = adjacency_matrix_report(&program);
    assert_eq!(adjacency.sections[0].bullets, {rust_literal(adjacency)});
    assert_eq!(adjacency.entity_ids.into_iter().map(|id| id.0).collect::<Vec<_>>(), ["a", "b", "m", "z"]);
    assert_eq!(requirements_matrix(&program).sections[0].bullets, {rust_literal(requirements)});
}}
"""


def main():
    source = SOURCE.read_text()
    functions = source[source.index("fn requirements_matrix("):source.index("fn gap_report(")]
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    try:
        with TemporaryDirectory(prefix="r-", dir=generated) as scratch:
            path = Path(scratch)
            code = path / "matrix.rs"
            binary = path / ("matrix.exe" if os.name == "nt" else "matrix")
            code.write_text(fixture(*oracle()) + functions)
            subprocess.run(
                ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition", "2024", "-A", "dead_code", str(code), "-o", str(binary)],
                check=True,
            )
            subprocess.run([binary], check=True)
    finally:
        if not any(generated.iterdir()):
            generated.rmdir()
    print("Both Rust report matrices match independent SQLite rows.")


if __name__ == "__main__":
    main()
