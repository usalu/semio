import json
from math import isclose
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-slab-sequence.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for product_id, usage_id, tag, floor, depth, holes, layers in expected["slabs"]:
        element = model.by_id(product_id)
        assert element.is_a("IfcSlab") and element.Tag == tag
        assert [row.RelatingStructure.Name for row in element.ContainedInStructure] == [floor]
        representation, = element.Representation.Representations
        assert (representation.RepresentationIdentifier, representation.RepresentationType) == ("Body", "SweptSolid")
        extrusion, = representation.Items
        assert extrusion.is_a("IfcExtrudedAreaSolid") and extrusion.Depth == depth
        profile = extrusion.SweptArea
        assert profile.is_a() == ("IfcArbitraryProfileDefWithVoids" if holes else "IfcArbitraryClosedProfileDef")
        assert len(getattr(profile, "InnerCurves", ())) == holes
        usage, = (r.RelatingMaterial for r in element.HasAssociations if r.is_a("IfcRelAssociatesMaterial"))
        assert usage.id() == usage_id and usage.is_a("IfcMaterialLayerSetUsage")
        assert (usage.LayerSetDirection, usage.DirectionSense, usage.OffsetFromReferenceLine) == ("AXIS3", "NEGATIVE", depth)
        assert usage.ForLayerSet.id() == layers
        assert isclose(sum(l.LayerThickness for l in usage.ForLayerSet.MaterialLayers), depth, abs_tol=1e-10)
    roof = model.by_id(expected["roof_product"])
    assert roof.is_a("IfcRoof") and roof.ObjectPlacement.id() == expected["roof_placement"]
print(f"Four slab profiles, storey and material receipts, and the first roof placement matched in {len(captures)} retained IFC captures")
