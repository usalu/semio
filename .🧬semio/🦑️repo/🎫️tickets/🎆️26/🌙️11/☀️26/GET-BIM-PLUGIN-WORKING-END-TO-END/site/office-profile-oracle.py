"""🏗️ Read Office IFC beam identity and profile-family solids with pinned IfcOpenShell."""
import json
import sys
from collections import Counter
from importlib.metadata import version
from pathlib import Path

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.element
import ifcopenshell.util.shape

reader_version = version("ifcopenshell")
if reader_version != "0.8.4.post1" or ifcopenshell.version != reader_version:
    raise RuntimeError("Expected IfcOpenShell 0.8.4.post1")
spec = json.loads((Path(__file__).parent / "office-profile-spec.json").read_text(encoding="utf-8"))

def inspect_model(model):
    if model.schema != "IFC4":
        raise ValueError("Expected IFC4")
    beams = model.by_type("IfcBeam")
    guids = {}
    for beam in beams:
        if not beam.Tag or not beam.GlobalId or beam.Tag in guids:
            raise ValueError("Missing or duplicate IFC beam identity")
        guids[beam.Tag] = beam.GlobalId
    if len(set(guids.values())) != len(guids):
        raise ValueError("Duplicate IFC beam GlobalId")
    targets = {}
    for tag in spec["targets"]:
        matches = [beam for beam in beams if beam.Tag == tag]
        if len(matches) != 1:
            raise ValueError("Missing profile-family beam " + tag)
        beam = matches[0]
        kind = ifcopenshell.util.element.get_type(beam)
        if kind is None:
            raise ValueError("Missing IFC beam type for " + tag)
        props = ifcopenshell.util.element.get_psets(kind).get("Semio_Authoring", {})
        settings = ifcopenshell.geom.settings()
        settings.set("use-world-coords", True)
        shape = ifcopenshell.geom.create_shape(settings, beam)
        geometry = shape.geometry
        vertices = ifcopenshell.util.shape.get_vertices(geometry)
        if not len(vertices):
            raise ValueError("Missing IFC beam geometry for " + tag)
        low, high = ifcopenshell.util.shape.get_bbox(vertices)
        faces = ifcopenshell.util.shape.get_faces(geometry)
        edges = Counter(tuple(sorted((int(face[i]), int(face[(i + 1) % 3])))) for face in faces for i in range(3))
        watertight = bool(len(faces)) and all(len(set(int(value) for value in face)) == 3 for face in faces) and all(count == 2 for count in edges.values())
        section = sorted({(round(float(point[1] - low[1]), 8), round(float(point[2] - low[2]), 8)) for point in vertices})
        targets[tag] = {"guid": beam.GlobalId, "type": kind.Tag, "profileKind": props.get("ProfileKind"), "family": props.get("Family"), "volume": float(ifcopenshell.util.shape.get_volume(geometry)), "extents": sorted(float(value) for value in high - low), "section": section, "watertight": watertight}
    return {"tags": sorted(guids), "guids": guids, "targets": targets}

if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: office-profile-oracle.py FIRST.ifc SAVED.ifc OUTPUT.json")
    result = {"version": reader_version, "first": inspect_model(ifcopenshell.open(sys.argv[1])), "saved": inspect_model(ifcopenshell.open(sys.argv[2]))}
    Path(sys.argv[3]).write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print("IfcOpenShell independently inspected", len(result["first"]["tags"]), "and", len(result["saved"]["tags"]), "IFC beams")
