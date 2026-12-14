from pathlib import Path
import json, ifcopenshell
rows=json.loads(Path(__file__).with_name("part21-layout-vectors.json").read_text())
for row in rows:
    actual="#1="+(" " if row["space"] else "")+"IFCCARTESIANPOINT((1.,2.,3.));"+row["line_ending"]
    assert actual.encode()==row["expected"].encode()
    text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('"+row["schema"]+"'));ENDSEC;DATA;"+actual+"ENDSEC;END-ISO-10303-21;"
    assert ifcopenshell.file.from_string(text).by_id(1).Coordinates == (1.,2.,3.)
print("IFC2X3 CRLF and spaced equals, IFC4 LF and compact equals: fixture bytes and IfcOpenShell decode pass")
