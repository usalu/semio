import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "editor-roof-mesh-quantities.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    for expected in vectors["walls"]:
        relation = model.by_id(expected["attachment"])
        assert relation.is_a("IfcRelDefinesByProperties")
        assert relation.RelatingPropertyDefinition.Name == "Semio_WallAttach"
        (wall,) = relation.RelatedObjects
        assert (wall.id(), wall.Tag) == (expected["id"], expected["tag"])
        (quantity_set,) = (
            definition.RelatingPropertyDefinition
            for definition in wall.IsDefinedBy
            if definition.RelatingPropertyDefinition.is_a("IfcElementQuantity")
            and definition.RelatingPropertyDefinition.Name == vectors["quantity_set"]
        )
        assert [quantity.Name for quantity in quantity_set.Quantities] == vectors["names"]
        assert [quantity[3] for quantity in quantity_set.Quantities] == vectors["values"]
print(f"{len(vectors['walls'])} mesh-wall attachments and eight quantities matched in each of {len(captures)} retained IFC captures")
