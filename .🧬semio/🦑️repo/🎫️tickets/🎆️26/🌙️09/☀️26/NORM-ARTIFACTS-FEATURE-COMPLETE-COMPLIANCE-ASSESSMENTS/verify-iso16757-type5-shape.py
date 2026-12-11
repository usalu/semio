from pathlib import Path
import hashlib
import json
import math
import struct
import subprocess
import sys
import tempfile

ticket, source, hash_source, rustc = map(Path, sys.argv[1:])
tests = [json.loads(row) for row in (ticket / "iso16757-type5-shape-witness.jsonl").read_text().splitlines()]

def oracle(case):
    def size(n):
        return struct.pack("<Q", n)

    def label(value):
        data = value.encode()
        return size(len(data)) + data

    def number(value):
        value = float(value)
        if not math.isfinite(value):
            raise ValueError("NonFiniteNumber")
        return struct.pack("<d", value or 0.0)

    def visit_object(key, active):
        if key in active:
            raise ValueError("CyclicReference")
        if key not in case["objects"]:
            raise ValueError("MissingGeometry")
        if key in case.get("bindings", []):
            raise ValueError("ParameterBindings")
        return b"O" + label(key) + visit_node(case["objects"][key], active | {key})

    def visit_node(node, active):
        if "kind" in node:
            parameters = sorted(node["params"])
            return b"P" + label(node["kind"]) + size(len(parameters)) + b"".join(label(k) + number(v) for k, v in parameters)
        if "child" in node:
            return b"T" + b"".join(map(number, node["translation"] + node["rotation"])) + visit_node(node["child"], active)
        if "children" in node:
            if not node["children"]:
                raise ValueError("EmptyBoolean")
            op = {"Union": b"U", "Difference": b"D", "Intersection": b"I"}[node["operation"]]
            return op + size(len(node["children"])) + b"".join(visit_node(child, active) for child in node["children"])
        return b"R" + visit_object(node["ref"], active)

    return "sha256:v1:" + hashlib.sha256(b"iso16757-type5-shape-v1\0" + visit_object(case["root"], set())).hexdigest()

def string(value):
    return json.dumps(value, ensure_ascii=False)

def number(value):
    value = float(value)
    return "f64::NAN" if math.isnan(value) else repr(value)

def node(value):
    if "kind" in value:
        parameters = ",".join(f"({string(key)}.into(), {number(n)})" for key,n in value["params"])
        return "GeometryNode::Primitive { kind: " + string(value["kind"]) + ".into(), parameters: Vec::from([" + parameters + "]) }"
    if "child" in value:
        translation = ",".join(map(number, value["translation"]))
        rotation = ",".join(map(number, value["rotation"]))
        return f"GeometryNode::Transform {{ translation: [{translation}], rotation_deg: [{rotation}], child: Box::new({node(value['child'])}) }}"
    if "children" in value:
        children = ",".join(map(node, value["children"]))
        return f"GeometryNode::Boolean {{ operator: BooleanOperator::{value['operation']}, children: vec![{children}] }}"
    return "GeometryNode::Reference { geometry_id: " + string(value["ref"]) + ".into() }"

body = []
expected = {}
for case in tests:
    name = case["name"]
    body.append("{ let mut catalogue = GeometryCatalogue { objects: BTreeMap::new() };")
    for key, shape in case["objects"].items():
        bindings = 'vec![()]' if key in case.get("bindings", []) else 'vec![]'
        body.append("catalogue.objects.insert(" + string(key) + ".into(), GeometryObject { shape: Some(" + node(shape) + "), parameter_bindings: " + bindings + " });")
    body.append(f"""println!("{{}}", match shape_fingerprint(&catalogue, {string(case["root"])}, 64, |_| true) {{
        Ok(value) => value, Err(error) => format!("{{error:?}}"),
    }}); }}""")
    try:
        expected[name] = oracle(case)
        assert "failure" not in case
    except ValueError as error:
        assert str(error) == case["failure"]
        expected[name] = str(error) 
    if "sameAs" in case:
        assert expected[name] == expected[case["sameAs"]]
    if "changes" in case:
        assert expected[name] != expected[case["changes"]]

geometry = (source / "🦀️.rs").read_text()
start = geometry.rfind("#[derive(Clone, Debug, PartialEq, Eq)]", 0, geometry.index("pub enum OccurrenceCountError"))
end = geometry.index("/// 🔢️ A Type 5 count", geometry.index("fn visit_shape"))
prefix = """
use std::collections::BTreeMap;
pub struct GeometryCatalogue { objects: BTreeMap<String, GeometryObject> }
struct GeometryObject { shape: Option<GeometryNode>, parameter_bindings: Vec<()> }
enum BooleanOperator { Union, Intersection, Difference }
enum GeometryNode {
    Primitive { kind: String, parameters: Vec<(String, f64)> },
    Transform { translation: [f64; 3], rotation_deg: [f64; 3], child: Box<GeometryNode> },
    Boolean { operator: BooleanOperator, children: Vec<GeometryNode> },
    Reference { geometry_id: String },
}
extern crate self as semio_framework_hash;
"""
hash_mod = f"""#[path = {string(str(hash_source.resolve()))}] mod checksum;
pub use checksum::Sha256;
#[path = {string(str((source / "🔏️shape-fingerprint/🦀️.rs").resolve()))}] mod fingerprint;
use fingerprint::shape_fingerprint;
"""
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as work:
    harness = Path(work) / "geometry.rs"
    binary = Path(work) / "geometry"
    harness.write_text(prefix + geometry[start:end] + hash_mod + "fn main() {\n" + "\n".join(body) + "\n}")
    subprocess.run([rustc, "--edition", "2024", "-Awarnings", "-o", binary, harness], check=True)
    ready = subprocess.check_output([binary], text=True).splitlines()
    assert len(ready) == len(tests)
    for result, case in zip(ready, tests):
        target = expected[case["name"]]
        assert target in result if "failure" in case else target == result, (case["name"], target, result)
print(f"ISO 16757 production shape fingerprint and Python hashlib agreed on {len(tests)} cases.")
