"""🔮️ Compiles the codecs standalone, runs their tests and checks the output with three.js, zipfile, ElementTree, csv and json."""

import csv
import io
import json
import os
import pathlib
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile

tests = pathlib.Path(__file__).resolve().parent.parent
module = tests.parent
repo = next(p for p in module.parents if (p / "node_modules").is_dir() and (p / "AGENTS.md").is_file())
fixtures_path = tests / "🧫️fixtures" / "🔣️.json"
fixtures = json.loads(fixtures_path.read_text("utf-8"))


def run(*command, **options):
    subprocess.run([str(c) for c in command], check=True, **options)


with tempfile.TemporaryDirectory() as temporary:
    out = pathlib.Path(temporary)
    binary = out / "mesh_formats_tests.exe"
    three = module / "🧪️tests" / "🔮️oracle" / "🟨️.mjs"
    run("rustc", "--edition", "2021", "--test", "-D", "warnings", "--crate-name", "mesh_formats", module / "🦀️.rs", "-o", binary)
    run("node", three, "write", out, fixtures_path, repo)
    run(binary, "-q", env={**os.environ, "NEST_ORACLE_DIR": str(out)})
    run("node", three, "read", out, fixtures_path, repo)

    with zipfile.ZipFile(out / "ours.3mf") as package:
        assert package.testzip() is None
        assert package.namelist() == ["[Content_Types].xml", "_rels/.rels", "3D/3dmodel.model"]
        for name in package.namelist():
            ET.fromstring(package.read(name))
        model = ET.fromstring(package.read("3D/3dmodel.model"))
    ns = "{http://schemas.microsoft.com/3dmanufacturing/core/2015/02}"
    assert model.get("unit") == "millimeter"
    assert model.find(f".//{ns}object").get("name") == "Teil <ä>"
    vertices = [[float(v.get(a)) for a in "xyz"] for v in model.iter(f"{ns}vertex")]
    assert sum(vertices, []) == fixtures["tetrahedron"]["positions"]
    assert [int(t.get(a)) for t in model.iter(f"{ns}triangle") for a in ("v1", "v2", "v3")] == fixtures["tetrahedron"]["indices"]
    m = [float(v) for v in model.find(f".//{ns}item").get("transform").split()]
    placed = [sum(p[r] * m[3 * r + c] for r in range(3)) + m[9 + c] for p in vertices for c in range(3)]
    world = json.loads((out / "ours-world.json").read_text())
    assert len(placed) == len(world) and all(abs(a - b) < 1e-9 for a, b in zip(placed, world))

    rows = list(csv.reader(io.StringIO((out / "ours.csv").read_text("utf-8"), newline=""), strict=True))
    assert rows[0][0] == "Teil" and all(len(r) == len(rows[0]) for r in rows)
    assert [r[0] for r in rows[1:]] == fixtures["csvFirstColumn"]
    assert rows[1][2] == fixtures["items"][0]["label"]
    assert [float(v) for v in rows[1][5:12]] == fixtures["items"][0]["pose"]

    report = json.loads((out / "ours-report.json").read_text("utf-8"))
    got, want = report["containers"][0].pop("centreOfMass"), dict(fixtures["report"]["containers"][0])
    assert all(abs(a - b) < 1e-9 for a, b in zip(got, want.pop("centreOfMass")))
    assert report == {**fixtures["report"], "containers": [want]}
    print("zipfile/xml/csv/json oracle: ok")
