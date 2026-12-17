import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

workspace = Path.cwd()
norm = workspace / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any"
ticket = workspace / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
production = norm / "🧬️schema/📸️snapshot/📐️part-2-geometry/🧊️solid-volume/🦀️.rs"
fixture = norm / "🧬️schema/💡️inferences/⚖️checks/🔄️part5/📏️symbolic-plane/🧪️.json"

def quoted(value):
    return json.dumps(value, ensure_ascii=False)

def vector(values):
    return "[" + ",".join(repr(float(value)) for value in values) + "]"

def node(value):
    if value["node"] == "primitive":
        entries = ",".join(
            f"({quoted(key)}.into(),{float(number)!r})" for key, number in value["parameters"].items()
        )
        return f"GeometryNode::Primitive {{kind:{quoted(value['kind'])}.into(),parameters:IdMap::from([{entries}])}}"
    if value["node"] == "transform":
        return (
            f"GeometryNode::Transform {{translation:{vector(value['translation'])},"
            f"rotation_deg:{vector(value['rotationDeg'])},child:Box::new({node(value['child'])})}}"
        )
    if value["node"] == "boolean":
        kind = value["operator"].capitalize()
        children = ",".join(node(child) for child in value["children"])
        return f"GeometryNode::Boolean {{operator:BooleanOperator::{kind},children:vec![{children}]}}"
    return f"GeometryNode::Reference {{geometry_id:{quoted(value['geometryId'])}.into()}}"

def case_statement(case):
    target = ""
    if "target" in case:
        binding = 'IdMap::from([("depth".into(),"dimension".into())])' if case.get("targetBound") else "IdMap::new()"
        target = (
            f"catalogue.objects.insert({quoted('target')}.into(),GeometryObject "
            f"{{shape:Some({node(case['target'])}),parameter_bindings:{binding}}});"
        )
    expected = {"Pass": "Some(true)", "Fail": "Some(false)", "UnverifiedBasis": "None"}[case["expected"]]
    result = "None::<bool>" if case.get("bound") else f"production::static_symbolic_xy(&{node(case['geometry'])},&catalogue)"
    name = quoted(case["id"])
    return f"{{let mut catalogue=GeometryCatalogue::default();{target}assert_eq!({result},{expected},\"{{}}\",{name});println!(\"{{}}\",{name});}}"

def oracle(case):
    import itertools
    import math
    import numpy as np

    tolerance = 1e-12
    if case.get("bound"):
        return "UnverifiedBasis"

    def resolve(value, rotation, origin, active):
        kind = value["node"]
        if kind == "transform":
            x, y, z = np.radians(value["rotationDeg"])
            cx, cy, cz = np.cos([x, y, z])
            sx, sy, sz = np.sin([x, y, z])
            rx = np.array(((1, 0, 0), (0, cx, -sx), (0, sx, cx)))
            ry = np.array(((cy, 0, sy), (0, 1, 0), (-sy, 0, cy)))
            rz = np.array(((cz, -sz, 0), (sz, cz, 0), (0, 0, 1)))
            return resolve(value["child"], rotation @ rz @ ry @ rx, origin + rotation @ value["translation"], active)
        if kind == "reference":
            reference = value["geometryId"]
            if reference != "target" or "target" not in case or case.get("targetBound") or reference in active:
                return None
            return resolve(case["target"], rotation, origin, active | {reference})
        if kind == "boolean":
            if value["operator"].lower() != "union" or not value["children"]:
                return None
            results = [resolve(child, rotation, origin, active) for child in value["children"]]
            return None if None in results else all(results)
        parameters = value["parameters"]
        if any(not math.isfinite(number) or number < 0 for number in parameters.values()):
            return None
        row = rotation[2]
        if value["kind"] == "box":
            corners = itertools.product(*((0, parameters[name]) for name in ("width", "height", "depth")))
            return bool(max(abs(row @ corner + origin[2]) for corner in corners) <= tolerance)
        if value["kind"] == "cylinder":
            radius, height = (parameters[name] for name in ("radius", "height"))
            base = row @ (radius, 0, radius) + origin[2]
            axial = row[1] * height
            radial = radius * np.linalg.norm(row[[0, 2]])
            return bool(max(abs(base + min(axial, 0) - radial), abs(base + max(axial, 0) + radial)) <= tolerance)
        if value["kind"] == "sphere":
            radius = parameters["radius"]
            center = row @ (radius, radius, radius) + origin[2]
            return bool(abs(center) + radius * np.linalg.norm(row) <= tolerance)
        return None

    result = resolve(case["geometry"], np.eye(3), np.zeros(3), set())
    return {True: "Pass", False: "Fail", None: "UnverifiedBasis"}[result]


cases = json.loads(fixture.read_text())
if "--oracle-only" in sys.argv:
    for case in cases:
        observed = oracle(case)
        assert observed == case["expected"], (case["id"], observed, case["expected"])
        print(case["id"], observed)
    sys.exit(0)

scratch_root = ticket / "🗑️generated"
scratch_root.mkdir(exist_ok=True)
with TemporaryDirectory(dir=scratch_root) as scratch:
    scratch = Path(scratch)
    driver = scratch / "w.rs"
    driver.write_text(f"""#![allow(dead_code, unused_mut, unused_variables)]
use std::collections::BTreeMap;
type IdMap<V> = BTreeMap<String,V>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum BooleanOperator {{Union,Intersection,Difference}}
struct BoundingBox {{min:[f64;3],max:[f64;3]}}
#[derive(Default)]
struct GeometryCatalogue {{objects:IdMap<GeometryObject>}}
struct GeometryObject {{shape:Option<GeometryNode>,parameter_bindings:IdMap<String>}}
enum GeometryNode {{
    Primitive {{kind:String,parameters:IdMap<f64>}},
    Transform {{translation:[f64;3],rotation_deg:[f64;3],child:Box<GeometryNode>}},
    Boolean {{operator:BooleanOperator,children:Vec<GeometryNode>}},
    Reference {{geometry_id:String}},
}}
#[path = {quoted(str(production))}] mod production;
fn main() {{
{chr(10).join(map(case_statement,cases))}
}}
""", encoding="utf-8")
    program = scratch / "w"
    subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--edition=2021", str(driver), "-o", str(program)], check=True)
    subprocess.run([str(program)], check=True)
