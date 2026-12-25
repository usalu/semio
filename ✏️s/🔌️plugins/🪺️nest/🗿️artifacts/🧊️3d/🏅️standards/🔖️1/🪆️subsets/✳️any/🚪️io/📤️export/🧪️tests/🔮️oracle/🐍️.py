"""🔮️ Recomputes the packing list and report of the fixture document with CPython alone and compares the committed CSV, JSON and text goldens."""
import csv
import io
import json
import math
import pathlib

fixture = json.loads((pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🔣️.json").read_text("utf-8"))
document, golden = fixture["document"], fixture["golden"]
parts = {row["id"]: row for row in document["parts"]}
containers = {row["id"]: row for row in document["containers"]}


def rotated(q, v):
    x, y, z, w = q
    t = [2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])]
    return [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]


def solid(shape):
    if shape["kind"] == "box":
        w, d, h = shape["width"], shape["depth"], shape["height"]
        return w * d * h, [w / 2, d / 2, h / 2], [[a, b, c] for a in (0, w) for b in (0, d) for c in (0, h)]
    points = [shape["positions"][i:i + 3] for i in range(0, len(shape["positions"]), 3)]
    six, moment = 0.0, [0.0, 0.0, 0.0]
    for i in range(0, len(shape["indices"]), 3):
        a, b, c = (points[k] for k in shape["indices"][i:i + 3])
        v = a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])
        six += v
        moment = [moment[k] + v * (a[k] + b[k] + c[k]) / 4 for k in range(3)]
    return six / 6, [m / six for m in moment], points


def capacity(shape):
    return math.pi * shape["radius"] ** 2 * shape["height"] if shape["kind"] == "cylinder" else shape["width"] * shape["depth"] * shape["height"]


used = {}
for row in document["placements"]:
    part, pose = parts[row["partId"]], row["pose"]
    volume, centre, points = solid(part["shape"])
    q = [pose[k] for k in ("qx", "qy", "qz", "qw")]
    world = lambda p: [a + pose[k] for a, k in zip(rotated(q, p), "xyz")]
    box = used.setdefault((row["containerId"], row["containerCopy"]), {"items": 0, "mass": 0.0, "volume": 0.0, "moment": [0.0] * 3, "top": 0.0})
    box["items"] += 1
    box["mass"] += part["mass"]
    box["volume"] += volume
    box["moment"] = [m + part["mass"] * c for m, c in zip(box["moment"], world(centre))]
    box["top"] = max([box["top"]] + [world(p)[2] for p in points])

taken = {(row["partId"], row["copy"]) for row in document["placements"]}
unplaced = [{"partId": part["id"], "copy": copy} for part in document["parts"] for copy in range(part["quantity"]) if (part["id"], copy) not in taken]

report = json.loads(golden["json"])
assert report["placed"] == len(document["placements"])
assert report["unplaced"] == unplaced
assert math.isclose(report["totalMass"], sum(box["mass"] for box in used.values()))
assert [(c["containerId"], c["copy"]) for c in report["containers"]] == sorted(used)
for found in report["containers"]:
    box, container = used[(found["containerId"], found["copy"])], containers[found["containerId"]]
    assert found["items"] == box["items"]
    assert math.isclose(found["mass"], box["mass"])
    assert found["overweight"] == ("maxMass" in container and box["mass"] > container["maxMass"])
    assert math.isclose(found["fillRatio"], box["volume"] / capacity(container["shape"]))
    assert math.isclose(found["usedHeight"], box["top"])
    assert all(math.isclose(a, m / box["mass"], abs_tol=1e-9) for a, m in zip(found["centreOfMass"], box["moment"]))

for language, header, yes, no in (("En", "part,copy,label,container,container copy,x mm,y mm,z mm,qx,qy,qz,qw,mass kg,pinned", "yes", "no"), ("De", "Teil,Kopie,Bezeichnung,Behälter,Behälterkopie,x mm,y mm,z mm,qx,qy,qz,qw,Masse kg,fixiert", "ja", "nein")):
    rows = list(csv.reader(io.StringIO(golden["csv" + language], newline="")))
    assert rows[0] == header.split(",")
    assert len(rows) == 1 + len(document["placements"])
    for cells, row in zip(rows[1:], document["placements"]):
        assert cells[:5] == [row["partId"], str(row["copy"]), parts[row["partId"]].get("label", ""), row["containerId"], str(row["containerCopy"])]
        assert [float(v) for v in cells[5:13]] == [row["pose"][k] for k in ("x", "y", "z", "qx", "qy", "qz", "qw")] + [parts[row["partId"]]["mass"]]
        assert cells[13] == (yes if row["pinned"] else no)

for language, words, mark in (("En", ("Packing report", "Fill rate", "exceeds limit"), "."), ("De", ("Packbericht", "Füllgrad", "über dem Grenzwert"), ",")):
    text = golden["text" + language]
    assert all(word in text for word in words)
    for (identity, copy), box in used.items():
        assert f"{identity} #{copy + 1}" in text
        ratio = f"{box['volume'] / capacity(containers[identity]['shape']) * 100:.1f}".replace(".", mark)
        assert f"{ratio} %" in text
    for row in unplaced:
        assert f"{row['partId']} #{row['copy'] + 1}" in text
print("cpython oracle ok")
