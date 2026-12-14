import hashlib
import json
import math
from pathlib import Path
from importlib.metadata import version

import ifcopenshell
from ifcopenshell import geom
from ifcopenshell.util.shape import get_volume

fixture = json.loads(Path(__file__).with_name("ifc-staged-circular-column.vectors.json").read_text(encoding="utf-8"))
assert fixture["version"] == 1
assert version("ifcopenshell") == ifcopenshell.version == "0.8.4.post1"
source = fixture["source"]
source_bytes = Path(source["path"]).read_bytes()
assert hashlib.sha256(source_bytes).hexdigest() == source["sha256"]
house = json.loads(source_bytes)
column = house["columns"][source["id"]]
pinned = fixture["cases"][0]
assert pinned["id"] == source["id"]
assert house["column_types"][column["column_type"]]["profile"] == {"Circle": {"diameter": pinned["diameter"]}}
assert math.isclose(house["storeys"][column["storey"]]["height"] + column["top"]["StoreyTop"]["offset"] - column["base_offset"], pinned["depth"])

settings = geom.settings()
settings.set("mesher-linear-deflection", 0.00001)
for schema in ("IFC2X3", "IFC4"):
    for case in fixture["cases"]:
        model = ifcopenshell.file(schema=schema)
        radius = case["diameter"] / 2
        circle = model.create_entity(
            "IfcCircleProfileDef",
            ProfileType="AREA",
            Position=model.create_entity("IfcAxis2Placement2D", Location=model.create_entity("IfcCartesianPoint", (0.0, 0.0))),
            Radius=radius,
        )
        solid = model.create_entity(
            "IfcExtrudedAreaSolid",
            SweptArea=circle,
            Position=model.create_entity("IfcAxis2Placement3D", Location=model.create_entity("IfcCartesianPoint", (0.0, 0.0, 0.0))),
            ExtrudedDirection=model.create_entity("IfcDirection", (0.0, 0.0, 1.0)),
            Depth=case["depth"],
        )
        observed = get_volume(geom.create_shape(settings, solid))
        assert math.isclose(observed, math.pi * radius ** 2 * case["depth"], rel_tol=0.001), (schema, case, observed)
print("Pinned IfcOpenShell geometry agrees with both circular column vectors in IFC2X3 and IFC4")
