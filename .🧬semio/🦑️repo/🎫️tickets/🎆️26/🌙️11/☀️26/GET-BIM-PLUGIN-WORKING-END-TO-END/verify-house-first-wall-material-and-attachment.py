from hashlib import sha256
from pathlib import Path
import json

import ifcopenshell

ticket = Path(__file__).parent
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
expected_properties = (
    ("TopKind", "IfcLabel", "Roof"),
    ("TopTarget", "IfcLabel", "rf-main"),
    ("TopOffset", "IfcReal", 0.0),
    ("TopHeight", "IfcReal", 0.0),
    ("BaseSlab", "IfcLabel", ""),
    ("BaseOffset", "IfcReal", 0.0),
    ("Height", "IfcReal", 6.451167051),
    ("BaseLevel", "IfcReal", 0.0),
)
for capture in captures:
    artifact = ticket / capture["path"]
    assert sha256(artifact.read_bytes()).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(artifact))
    usage = source.by_id(504)
    assert usage.is_a("IfcMaterialLayerSetUsage")
    assert (usage.LayerSetDirection, usage.DirectionSense, usage.OffsetFromReferenceLine) == ("AXIS2", "NEGATIVE", 0.17)
    assert usage.ForLayerSet.id() == 253 and usage.ReferenceExtent is None
    wall = source.by_id(503)
    assert (wall.Name, wall.Tag) == ("Attic East", "w-a-east")
    assert any(item.is_a("IfcRelAssociatesMaterial") and item.RelatingMaterial == usage for item in wall.HasAssociations)
    attachment = source.by_id(513)
    assert (attachment.is_a(), attachment.Name) == ("IfcPropertySet", "Semio_WallAttach")
    assert tuple((row.Name, row.NominalValue.is_a(), row.NominalValue.wrappedValue) for row in attachment.HasProperties) == expected_properties
    relationship = source.by_id(514)
    assert relationship.RelatedObjects == (wall,) and relationship.RelatingPropertyDefinition == attachment

    target = ifcopenshell.file(schema="IFC2X3")
    layer_data = [(row.Material.Name, row.LayerThickness, row.IsVentilated) for row in usage.ForLayerSet.MaterialLayers]
    assert len(layer_data) == 4 and abs(sum(thickness for _, thickness, _ in layer_data) - 0.34) < 1e-12
    layers = [
        target.create_entity("IfcMaterialLayer",
            Material=target.create_entity("IfcMaterial", Name=name), LayerThickness=thickness, IsVentilated=ventilated)
        for name, thickness, ventilated in layer_data
    ]
    material_set = target.create_entity("IfcMaterialLayerSet", MaterialLayers=layers, LayerSetName=usage.ForLayerSet.LayerSetName)
    target.create_entity("IfcMaterialLayerSetUsage", ForLayerSet=material_set,
        LayerSetDirection=usage.LayerSetDirection, DirectionSense=usage.DirectionSense,
        OffsetFromReferenceLine=usage.OffsetFromReferenceLine)
    reopened = ifcopenshell.file.from_string(target.to_string())
    material_usage, = reopened.by_type("IfcMaterialLayerSetUsage")
    assert len(material_usage) == 4
    assert tuple(material_usage[index] for index in range(1, 4)) == ("AXIS2", "NEGATIVE", 0.17)
    assert [(row.Material.Name, row.LayerThickness, row.IsVentilated) for row in material_usage.ForLayerSet.MaterialLayers] == layer_data
    print(f"{artifact.relative_to(ticket)}: material usage and eight authored attachment fields match")
