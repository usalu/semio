"""🏢 Verify the authored House grid product, placement and second wall receipt."""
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
key = "bldg-1"
grid_lines = [(k, v) for k, v in sorted(source["grids"].items()) if v["building"] == key]
def vertical(line):
    a, b = line["start"], line["end"]
    return abs(b["x"] - a["x"]) < abs(b["y"] - a["y"])

u = [i for i, (_, line) in enumerate(grid_lines) if vertical(line)]
v = [i for i, (_, line) in enumerate(grid_lines) if not vertical(line)]
wall_key = sorted(source["wall_types"])[1]
wall_source = source["wall_types"][wall_key]
assert wall_key == "wt-base-25" and len(wall_source["layers"]) == 1
layer_source = wall_source["layers"][0]
material_name = source["materials"][layer_source["material"]]["name"]

for cut in vectors["captureCuts"]:
    graph = ifcopenshell.open(str(ticket / cut))
    grid = graph.by_id(3400)
    placement = graph.by_id(3399)
    building = next(row for row in graph.by_type("IfcBuilding") if row.ObjectType == key)
    assert grid.GlobalId == "2_Awmpinge$7fgamsbzpia"
    assert grid.ObjectPlacement == placement
    assert placement.PlacementRelTo == building.ObjectPlacement
    assert placement.RelativePlacement.id() == 2 and placement.RelativePlacement.is_a("IfcAxis2Placement3D")
    assert tuple(placement.RelativePlacement.Location.Coordinates) == (0.0, 0.0, 0.0)
    assert grid.ObjectType == ",".join(grid_lines[i][0] for i in u + v)
    assert [row.AxisTag for row in grid.UAxes] == [grid_lines[i][1]["label"] for i in u]
    assert [row.AxisTag for row in grid.VAxes] == [grid_lines[i][1]["label"] for i in v]
    assert grid.WAxes is None

    wall = next(row for row in graph.by_type("IfcWallType") if row.Tag == wall_key)
    assert wall.Name == wall_source["name"]
    data = next(p for p in wall.HasPropertySets if p.Name == "Semio_Authoring")
    functions = next(p for p in data.HasProperties if p.Name == "LayerFunctions")
    assert functions.NominalValue.wrappedValue == layer_source["function"]
    layer_set = next(row for row in graph.by_type("IfcMaterialLayerSet") if row.LayerSetName == wall.Name)
    assert len(layer_set.MaterialLayers) == 1
    layer = layer_set.MaterialLayers[0]
    assert (layer.Material.Name, layer.LayerThickness) == (material_name, layer_source["thickness"])
    extras_key = "wt-ext-37"
    model_extras = source["properties"][extras_key]["Pset_WallCommon"]
    expected = {
        name: next(iter(model_extras[name].values()))["value"]
        for name in ("FireRating", "IsExternal", "ThermalTransmittance")
    }
    external_wall = next(row for row in graph.by_type("IfcWallType") if row.Tag == extras_key)
    sets = external_wall.HasPropertySets
    assert [row.Name for row in sets] == ["Semio_Authoring", "Pset_WallCommon"]
    observed = {row.Name: row.NominalValue.wrappedValue for row in sets[1].HasProperties}
    assert observed == expected
    assert [row.Name for row in sets[1].HasProperties] == list(expected)
    print(f"{cut}: building-relative IFCGRID, second wall type and source-authored wall properties match")

f = ifcopenshell.file(schema="IFC4")
point_a = f.create_entity("IfcCartesianPoint", Coordinates=[0.0, 0.0])
point_b = f.create_entity("IfcCartesianPoint", Coordinates=[1.0, 0.0])
curve = f.create_entity("IfcPolyline", Points=[point_a, point_b])
axis = f.create_entity("IfcGridAxis", AxisTag="A", AxisCurve=curve, SameSense=True)
copy = f.create_entity("IfcGridAxis", AxisTag="A", AxisCurve=curve, SameSense=True)
f.create_entity("IfcGrid", GlobalId="2_Awmpinge$7fgamsbzpia", ObjectType="g-a", UAxes=[copy], VAxes=[axis])
grid = ifcopenshell.file.from_string(f.to_string()).by_type("IfcGrid")[0]
assert grid.ObjectType == "g-a" and grid.UAxes[0] != grid.VAxes[0]
assert grid.UAxes[0].AxisCurve == grid.VAxes[0].AxisCurve
print("IfcOpenShell round-tripped the one-direction grid's distinct duplicate axis")
