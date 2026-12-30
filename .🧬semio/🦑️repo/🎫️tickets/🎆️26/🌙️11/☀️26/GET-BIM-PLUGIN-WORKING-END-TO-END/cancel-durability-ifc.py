"""🧬 Extract stable IFC element identities and semantic properties using IfcOpenShell."""
import json
import importlib.metadata
import sys
import ifcopenshell
import ifcopenshell.util.element

if importlib.metadata.version("ifcopenshell") != "0.8.4.post1" or ifcopenshell.version != "0.8.4.post1":
    raise RuntimeError("IfcOpenShell 0.8.4.post1 required")
model = ifcopenshell.open(sys.argv[1])
rows = []
for element in model.by_type("IfcElement"):
    values = {name: getattr(element, name, None) for name in ("Name", "Description", "ObjectType", "Tag", "PredefinedType")}
    sets = ifcopenshell.util.element.get_psets(element, should_inherit=False)
    for data in sets.values():
        data.pop("id", None)
    rows.append({"id": element.GlobalId, "type": element.is_a(), "properties": {"attributes": values, "sets": sets}})
rows.sort(key=lambda row: (row["id"] or "", row["type"]))
print("SEMIO_ELEMENTS=" + json.dumps(rows, sort_keys=True, ensure_ascii=False, separators=(",", ":")))
