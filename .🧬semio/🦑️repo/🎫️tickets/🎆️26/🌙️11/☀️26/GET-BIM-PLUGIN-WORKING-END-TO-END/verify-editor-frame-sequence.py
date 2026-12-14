import json
from math import isclose
from pathlib import Path
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.shape

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-frame-sequence.vectors.json").read_text())["frames"]
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for frame in expected:
        element = model.by_id(frame["product"])
        assert element.is_a(frame["kind"]) and element.Tag == frame["tag"]
        assert [row.RelatingStructure.Name for row in element.ContainedInStructure] == [frame["storey"]]
        representation, = element.Representation.Representations
        assert (representation.RepresentationIdentifier, representation.RepresentationType) == ("Body", "SweptSolid")
        extrusion, = representation.Items
        assert extrusion.is_a("IfcExtrudedAreaSolid") and extrusion.Depth == frame["depth"]
        profile = extrusion.SweptArea
        assert profile.id() == frame["profile"] and profile.is_a(frame["profile_class"])
        assert all(getattr(profile, name) == value for name, value in frame["dimensions"].items())
        if "volume" in frame:
            shape = ifcopenshell.geom.create_shape(ifcopenshell.geom.settings(), element)
            volume = ifcopenshell.util.shape.get_volume(shape.geometry)
            assert isclose(volume, frame["volume"], abs_tol=1e-10)
            assert isclose(volume / extrusion.Depth, frame["area"], abs_tol=1e-10)
            quantities, = (r.RelatingPropertyDefinition for r in element.IsDefinedBy
                           if r.RelatingPropertyDefinition.Name == "Qto_BeamBaseQuantities")
            assert {q.Name: q[3] for q in quantities.Quantities} == {
                "Length": frame["depth"], "CrossSectionArea": frame["area"],
                "GrossVolume": frame["volume"], "NetVolume": frame["volume"],
            }
print(f"Column and beam profiles, storey custody, and beam mesh volume matched in {len(captures)} retained IFC captures")
