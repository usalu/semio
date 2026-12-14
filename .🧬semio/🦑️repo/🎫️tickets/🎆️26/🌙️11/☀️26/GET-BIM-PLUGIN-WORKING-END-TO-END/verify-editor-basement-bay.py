import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-basement-bay.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    wall = model.by_id(expected["wall"])
    association = model.by_id(expected["association"])
    usage = model.by_id(expected["material_usage"])
    assert wall.is_a("IfcWall") and wall.Tag == expected["tag"]
    assert usage.is_a("IfcMaterialLayerSetUsage")
    assert association in wall.HasAssociations and association.RelatingMaterial == usage
    assert [[r.RepresentationIdentifier, r.RepresentationType] for r in wall.Representation.Representations] == expected["representations"]
    (quantity_set,) = (
        definition.RelatingPropertyDefinition
        for definition in wall.IsDefinedBy
        if definition.RelatingPropertyDefinition.is_a("IfcElementQuantity")
        and definition.RelatingPropertyDefinition.Name == "Qto_WallBaseQuantities"
    )
    assert [[quantity.Name, quantity[3]] for quantity in quantity_set.Quantities] == expected["quantities"]
print(f"Curved basement bay, material usage and eight quantities matched in {len(captures)} retained IFC captures")
