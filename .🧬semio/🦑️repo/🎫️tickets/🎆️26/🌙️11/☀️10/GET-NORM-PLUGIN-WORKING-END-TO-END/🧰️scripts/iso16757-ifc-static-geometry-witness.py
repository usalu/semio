import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

import ifcopenshell
import ifcopenshell.validate
import ifcopenshell.geom

workspace = Path.cwd()
command = workspace / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-ifc-geometry"
report = workspace / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
generated = report / "🗑️generated"
generated.mkdir(exist_ok=True)
serializer = json.dumps(str(command / "📜️serializer.rs"), ensure_ascii=False)
cases = json.loads((command / "🧪️tests/🔣️.json").read_text())["cases"]
cases = [case for case in cases if case["accepted"]]

with TemporaryDirectory(dir=generated) as scratch:
    scratch = Path(scratch)
    driver = scratch / "w.rs"
    driver.write_text(f"""#[path = {serializer}] mod production;
use production::{{GeometryReceipt, ReceiptPrimitive}};
fn main() {{
    let a: Vec<_> = std::env::args().skip(1).collect();
    let n = |index: usize| a[index].parse::<f64>().unwrap();
    let shape = match a[0].as_str() {{
        "box" => ReceiptPrimitive::Box([n(1), n(3), n(2)]),
        "cylinder" => ReceiptPrimitive::Cylinder {{ radius: n(1), height: n(2) }},
        "sphere" => ReceiptPrimitive::Sphere {{ radius: n(1) }},
        _ => unreachable!(),
    }};
    std::io::Write::write_all(&mut std::io::stdout(), GeometryReceipt::new(shape).unwrap().as_bytes()).unwrap();
}}
""", encoding="utf-8")
    program = scratch / "w"
    subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--edition=2021", str(driver), "-o", str(program)], check=True)
    for case in cases:
        args = [str(program), case["kind"], *map(str, case["dimensions"])]
        content = subprocess.check_output(args).decode("ascii")
        assert not re.search(r"\d+\.\d*e[+-]?\d+", content)
        assert re.search(r"\d+\.\d*E[+-]?\d+", content)
        model = ifcopenshell.file.from_string(content)
        logger = ifcopenshell.validate.json_logger()
        ifcopenshell.validate.validate(model, logger, express_rules=True)
        assert not logger.statements, logger.statements
        primitive, = model.by_type(case["ifc"])
        assert primitive.is_a(case["ifc"])
        assert primitive.Position.Location.Coordinates == tuple(case["position"])
        unit, = model.by_type("IfcSIUnit")
        assert unit.UnitType == "LENGTHUNIT" and unit.Name == "METRE" and unit.Prefix is None
        representation, = model.by_type("IfcRepresentationMap")
        solid, = representation.MappedRepresentation.Items
        if case["kind"] == "cylinder":
            assert representation.MappedRepresentation.RepresentationType == "SweptSolid"
            assert solid == primitive
            assert primitive.SweptArea.is_a("IfcCircleProfileDef")
            assert primitive.ExtrudedDirection.DirectionRatios == (0.0, 0.0, 1.0)
            radius, height = case["dimensions"]
            assert (primitive.SweptArea.Radius, primitive.Depth) == (radius, height)
            expected = (2 * radius, 2 * radius, height)
        else:
            assert representation.MappedRepresentation.RepresentationType == "CSG"
            assert solid.TreeRootExpression == primitive
            if case["kind"] == "box":
                width, height, depth = case["dimensions"]
                expected = (width, depth, height)
                assert (primitive.XLength, primitive.YLength, primitive.ZLength) == expected
            else:
                radius, = case["dimensions"]
                assert primitive.Radius == radius
                expected = (2 * radius,) * 3
        settings = ifcopenshell.geom.settings()
        settings.set("mesher-linear-deflection", 0.0001)
        shape = ifcopenshell.geom.create_shape(settings, solid)
        vertices = shape.verts
        assert vertices and len(vertices) % 3 == 0, case["name"]
        for axis, length in enumerate(expected):
            ordinates = vertices[axis::3]
            assert abs(min(ordinates)) < 0.001, (case["name"], axis, min(ordinates))
            assert abs(max(ordinates) - length) < 0.001, (case["name"], axis, max(ordinates), length)
        pocket = ifcopenshell.file.from_string(model.to_string())
        assert pocket.by_type(case["ifc"])[0].Position.Location.Coordinates == tuple(case["position"])
        print(case["name"], primitive.is_a(), primitive.Position.Location.Coordinates)
