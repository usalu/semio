"""🖼️ Oracle of the tactics board: re-derives, with numpy and the standard library XML parser, where every player, the ball and every guide of the golden files must be, and checks the golden SVG against it.

`python 🐍️.py` (default `--check`) reads `🧫️fixtures/🖼️scene2d/🔣️.json` and exits 1 on the first disagreement. Drawing space: user units are metres; screen x is the court z, screen y is minus the court x.
"""
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🖼️scene2d" / "🔣️.json"
NS = {"s": "http://www.w3.org/2000/svg"}


def translate(el):
    t = el.attrib["transform"]
    return np.array([float(v) for v in t[len("translate("):-1].split(" ")])


def check(case):
    snap, root = case["snapshot"], ET.fromstring(case["svg"])
    ids = {el.attrib["id"]: el for el in root.iter() if "id" in el.attrib}
    assert len(ids) == len([e for e in root.iter() if "id" in e.attrib]), "ids are not unique"
    for p in snap["players"]:
        want = np.array([p["position"]["z"], -p["position"]["x"]])
        got = translate(ids[f"vb-player-{p['id']}"])
        assert np.allclose(got, want, atol=5e-4), (case["id"], p["id"], got, want)
    if snap["ball"]["visible"]:
        want = np.array([snap["ball"]["position"]["z"], -snap["ball"]["position"]["x"]])
        assert np.allclose(translate(ids["vb-ball"]), want, atol=5e-4), (case["id"], "ball")
    for g in snap["guides"]:
        line = ids[f"vb-guide-{g['id']}"].find("s:line", NS)
        a = np.array([float(line.attrib[k]) for k in ("x1", "y1", "x2", "y2")])
        assert np.allclose(a, [g["from"]["z"], -g["from"]["x"], g["to"]["z"], -g["to"]["x"]], atol=5e-4), (case["id"], g["id"])
    vb = np.array([float(v) for v in root.attrib["viewBox"].split()])
    assert np.isclose(vb[0], -vb[2] / 2) and np.isclose(vb[1], -vb[3] / 2), "viewBox is centred on the court centre"
    for arrow in snap["arrows"]:
        poly = ids[f"vb-arrow-{arrow['id']}"].find("s:polyline", NS)
        pts = np.array([[float(c) for c in p.split(",")] for p in poly.attrib["points"].split(" ")])
        assert np.allclose(pts, [[q["z"], -q["x"]] for q in arrow["points"]], atol=5e-4), (case["id"], arrow["id"])


def main():
    doc = json.loads(FIXTURE.read_text(encoding="utf8"))
    for case in doc["cases"]:
        check(case)
    print(f"{len(doc['cases'])} boards agree with numpy")
    return 0


if __name__ == "__main__":
    sys.exit(main())
