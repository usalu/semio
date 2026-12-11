#!/usr/bin/env python3
"""🔬 Compare the extracted production counter with SQLite over a shared JSONL witness."""

import json
import pathlib
import sqlite3
import subprocess
import tempfile

ticket = pathlib.Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
source = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📐️part-2-geometry/🦀️.rs"
cases = [json.loads(line) for line in (ticket / "iso16757-occurrence-witness.jsonl").read_text().splitlines() if line]


def sqlite_result(case):
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE objects(id TEXT PRIMARY KEY, root INTEGER); CREATE TABLE nodes(id INTEGER PRIMARY KEY, kind TEXT, target TEXT); CREATE TABLE edges(parent INTEGER, child INTEGER);")
    def add(node):
        cursor = db.execute("INSERT INTO nodes(kind,target) VALUES (?,?)", (node["node"], node.get("id")))
        ident = cursor.lastrowid
        children = node.get("children", []) if node["node"] == "boolean" else [node["child"]] if node["node"] == "transform" else []
        for child in children:
            db.execute("INSERT INTO edges VALUES (?,?)", (ident, add(child)))
        return ident
    for ident, shape in case["objects"].items():
        db.execute("INSERT INTO objects VALUES (?,?)", (ident, None if shape is None else add(shape)))
    row = db.execute("SELECT root FROM objects WHERE id=?", (case["root"],)).fetchone()
    if row is None:
        return "missing:" + case["root"]
    if row[0] is None:
        return "shape:" + case["root"]
    rows = db.execute("""
        WITH RECURSIVE walk(id, path, error) AS (
          SELECT ?, '|' || ? || '|', NULL
          UNION ALL
          SELECT e.child, w.path, NULL FROM walk w JOIN edges e ON e.parent=w.id WHERE w.error IS NULL
          UNION ALL
          SELECT o.root, w.path || n.target || '|',
            CASE WHEN o.id IS NULL THEN 'missing:' || n.target
                 WHEN instr(w.path, '|' || n.target || '|') > 0 THEN 'cycle:' || n.target
                 WHEN o.root IS NULL THEN 'shape:' || n.target END
          FROM walk w JOIN nodes n ON n.id=w.id AND n.kind='reference'
          LEFT JOIN objects o ON o.id=n.target WHERE w.error IS NULL
        )
        SELECT w.error, n.kind FROM walk w LEFT JOIN nodes n ON n.id=w.id
    """, (row[0], case["root"])).fetchall()
    errors = [error for error, _ in rows if error]
    return errors[0] if errors else "count:" + str(sum(kind == "primitive" for _, kind in rows))


def rust_string(value):
    return json.dumps(value, ensure_ascii=True)


def rust_node(node):
    kind = node["node"]
    if kind == "primitive":
        return "GeometryNode::Primitive {}"
    if kind == "reference":
        return "GeometryNode::Reference { geometry_id: " + rust_string(node["id"]) + ".into() }"
    if kind == "transform":
        return "GeometryNode::Transform { child: Box::new(" + rust_node(node["child"]) + ") }"
    if kind == "boolean":
        return "GeometryNode::Boolean { children: vec![" + ",".join(map(rust_node, node["children"])) + "] }"
    raise ValueError(kind)


text = source.read_text()
start = text.rfind("#[derive(Clone, Debug, PartialEq, Eq)]", 0, text.index("pub enum OccurrenceCountError"))
end = text.index("#[cfg(test)]", text.index("pub fn count_shape_occurrences"))
assert start >= 0 and end > start
production = text[start:end]
assert "pub fn count_shape_occurrences" in production
prefix = """
use std::collections::BTreeMap;
pub struct GeometryCatalogue { objects: BTreeMap<String, GeometryObject> }
struct GeometryObject { shape: Option<GeometryNode> }
enum GeometryNode { Primitive {}, Transform { child: Box<GeometryNode> }, Boolean { children: Vec<GeometryNode> }, Reference { geometry_id: String } }
"""
statements = []
for case in cases:
    statements.append("{ let mut catalogue = GeometryCatalogue { objects: BTreeMap::new() };")
    for ident, shape in case["objects"].items():
        value = "None" if shape is None else "Some(" + rust_node(shape) + ")"
        statements.append("catalogue.objects.insert(" + rust_string(ident) + ".into(), GeometryObject { shape: " + value + " });")
    statements.append("let result = match count_shape_occurrences(&catalogue, " + rust_string(case["root"]) + ", " + str(case.get("maxNodes", 10000)) + ", |_| true) { Ok(n) => format!(\"count:{n}\"), Err(OccurrenceCountError::MissingGeometry(id)) => format!(\"missing:{id}\"), Err(OccurrenceCountError::MissingShape(id)) => format!(\"shape:{id}\"), Err(OccurrenceCountError::CyclicReference(id)) => format!(\"cycle:{id}\"), Err(e) => format!(\"other:{e:?}\") }; println!(\"{}\\t{}\", " + rust_string(case["name"]) + ", result); }")
statements.append("{ let mut c = GeometryCatalogue { objects: BTreeMap::new() }; c.objects.insert(\"root\".into(), GeometryObject { shape: Some(GeometryNode::Primitive {}) }); assert_eq!(count_shape_occurrences(&c, \"root\", 0, |_| true), Err(OccurrenceCountError::WorkLimit)); assert_eq!(count_shape_occurrences(&c, \"root\", 1, |_| false), Err(OccurrenceCountError::Cancelled)); }")
program = prefix + production + "\nfn main() {\n" + "\n".join(statements) + "\n}\n"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(dir=generated) as temporary:
        temporary = pathlib.Path(temporary)
        (temporary / "main.rs").write_text(program)
        subprocess.run(["rustc", "--edition=2021", str(temporary / "main.rs"), "-o", str(temporary / "counter")], check=True)
        output = subprocess.run([str(temporary / "counter")], check=True, capture_output=True, text=True).stdout
        rust = dict(line.split("\t", 1) for line in output.splitlines())
        for case in cases:
            expected = case["expected"]
            sqlite = sqlite_result(case)
            actual = rust[case["name"]]
            assert sqlite == expected == actual, (case["name"], expected, sqlite, actual)
            print(case["name"], actual)
finally:
    if generated.exists() and not any(generated.iterdir()):
        generated.rmdir()
