from pathlib import Path
import json, ifcopenshell
v=json.loads(Path(__file__).with_name("ifc-frozen-row.json").read_text())
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('"+v["schema"]+"'));ENDSEC;DATA;"+v["row"]+"ENDSEC;END-ISO-10303-21;"
assert v["row"].encode()==b"#1= IFCCARTESIANPOINT((1.,2.));\r\n"
assert list(ifcopenshell.file.from_string(text).by_id(1).Coordinates)==v["coordinates"]
print("frozen-row expected bytes decode as IFC2X3 point")
