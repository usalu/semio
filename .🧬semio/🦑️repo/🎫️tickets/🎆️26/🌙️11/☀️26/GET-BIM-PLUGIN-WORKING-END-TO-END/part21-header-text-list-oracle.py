from pathlib import Path
import json, ifcopenshell
v=json.loads(Path(__file__).with_name("part21-header-text-list.json").read_text())
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',"+v["canonical"]+",(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCCARTESIANPOINT((1.,2.));ENDSEC;END-ISO-10303-21;"
model=ifcopenshell.file.from_string(text)
assert list(model.header.file_name.author)==v["authors"]
assert list(model.by_id(1).Coordinates)==[1.,2.]
print("quoted header list decodes exactly with IfcOpenShell")
