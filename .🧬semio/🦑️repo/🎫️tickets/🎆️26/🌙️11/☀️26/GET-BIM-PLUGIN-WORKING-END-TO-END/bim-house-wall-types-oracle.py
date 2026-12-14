import json
import sys
from pathlib import Path
import ifcopenshell

expected = json.loads(Path(sys.argv[1]).read_text())
for path in sys.argv[2:]:
    model = ifcopenshell.open(path)
    types = model.by_type("IfcWallType")
    sets = {item.LayerSetName: item for item in model.by_type("IfcMaterialLayerSet")}
    actual = []
    for wall in types:
        if wall.Name not in {row[0] for row in expected}:
            continue
        layers = sets[wall.Name].MaterialLayers
        actual.append([wall.Name, wall.Tag, [[item.Material.Name if item.Material else None, item.LayerThickness] for item in layers]])
    def check(rows):
        assert rows == expected, (path, rows)

    check(actual)
    exterior = next(w for w in types if w.Name == "Exterior Wall 37")
    common = [s for s in exterior.HasPropertySets if s.Name == "Pset_WallCommon"]
    assert len(common) == 1
    properties = {p.Name: p.NominalValue.wrappedValue for p in common[0].HasProperties}
    assert properties == {"FireRating": "REI 60", "IsExternal": True, "ThermalTransmittance": 0.24}
    altered = json.loads(json.dumps(actual))
    altered[-1][2][-1][1] += 0.001
    try:
        check(altered)
    except AssertionError:
        pass
    else:
        raise AssertionError("changed thickness accepted")
    print(path + ": all six wall types and exterior common properties verified; altered layer rejected")
