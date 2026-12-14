"""🦴 Verify the authored House structural model and member inventory in retained IFC."""
import hashlib
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
provenance = json.loads((ticket / "house-zone-and-wall-frontier.vectors.json").read_text())
vectors = json.loads((ticket / "house-grid-dimension-and-wall-layers.vectors.json").read_text())
raw = Path(provenance["source"]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == provenance["sourceSha256"]
source = json.loads(raw)
assert not source.get("load_cases") and not source.get("loads") and not source.get("supports")

order = sorted((key, kind) for kind in ("beam", "column", "slab", "wall") for key in source[kind + "s"])
assert len(order) == 36 and order[:2] == [("bm-b-support", "beam"), ("c-b-support", "column")]

for cut in vectors["captureCuts"]:
    graph = ifcopenshell.open(str(ticket / cut))
    analysis, = graph.by_type("IfcStructuralAnalysisModel")
    assert analysis.id() == 3600 and analysis.GlobalId == "0j23ZjxB750TZcxSZ_yqf9"
    assert (analysis.Name, analysis.Description, analysis.PredefinedType) == (
        "Structural analysis", "s.bim.model.structural-solver@1", "LOADING_3D"
    )
    assert analysis.LoadedBy is None and analysis.HasResults is None
    placement = analysis.SharedPlacement
    assert placement.id() == 3599 and placement.PlacementRelTo is None
    assert placement.RelativePlacement.id() == 2
    assert tuple(placement.RelativePlacement.Location.Coordinates) == (0.0, 0.0, 0.0)

    membership, = analysis.IsGroupedBy
    members = membership.RelatedObjects
    assert membership.id() == 4115
    assert [(member.Name, member.ObjectType) for member in members] == order
    assert all(member.ObjectPlacement == placement for member in members)
    assert members[0].is_a() == "IfcStructuralCurveMember" and members[1].is_a() == "IfcStructuralCurveMember"
    assert all(member.is_a() == "IfcStructuralSurfaceMember" for member in members[2:])
    assert members[0].id() == 3606 and members[-1].id() == 4114
    first = members[0].Representation.Representations[0]
    assert (first.RepresentationIdentifier, first.RepresentationType, first.ContextOfItems.id()) == ("Reference", "Curve3D", 6)
    assert [point.id() for point in first.Items[0].Points] == [3601, 3602]
    print(f"{cut}: world-relative structural model and 36 ordered source members match")
