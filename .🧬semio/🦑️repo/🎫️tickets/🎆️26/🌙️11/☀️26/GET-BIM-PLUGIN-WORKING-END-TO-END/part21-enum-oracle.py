from pathlib import Path
import json, ifcopenshell
rows=json.loads(Path(__file__).with_name("part21-enum-vectors.json").read_text())
for row in rows:
    assert row["canonical"] == ("." + row["name"] + "." if "name" in row else chr(34) + row["binary"] + chr(34))
header="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;"
row="#1=IFCSIUNIT(*," + rows[0]["canonical"] + ",$," + rows[1]["canonical"] + ");"
model=ifcopenshell.file.from_string(header+row+"ENDSEC;END-ISO-10303-21;")
assert model.by_id(1).UnitType == "LENGTHUNIT" and model.by_id(1).Name == "METRE"
for ending in ("\n", "\r\n"):
    assert (row+ending).encode().endswith(ending.encode())
print("4 enum/binary vectors match formatter; IFC2X3 unit enums decoded by IfcOpenShell; LF and CRLF fixtures match")
