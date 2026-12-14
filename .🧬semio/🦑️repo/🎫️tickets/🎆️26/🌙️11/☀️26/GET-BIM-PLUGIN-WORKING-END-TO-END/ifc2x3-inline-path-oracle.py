from pathlib import Path
import json
import ifcopenshell

case = json.loads(Path(__file__).with_name("ifc2x3-inline-path.json").read_text())
root = [case["nested_references"]]
items = root
for index in case["path"][:-1]:
    items = items[index]
assert items[case["path"][-1]] == 1
text = "ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCCARTESIANPOINT((1.,2.));" + case["row"] + "ENDSEC;END-ISO-10303-21;"
row = ifcopenshell.file.from_string(text).by_id(2)
assert [point.id() for point in row.Points] == case["nested_references"]
print("nested value path fixture and IFC2X3 polyline decode pass")
