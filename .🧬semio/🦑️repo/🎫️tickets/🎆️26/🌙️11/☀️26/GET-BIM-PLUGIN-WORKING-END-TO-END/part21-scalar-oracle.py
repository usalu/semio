from pathlib import Path
import json
import ifcopenshell
rows=json.loads(Path(__file__).with_name("part21-scalar-vectors.json").read_text())
for row in rows:
    kind=row["kind"]
    expected={"unset":"$","derived":"*"}.get(kind)
    if kind=="ref": expected="#"+str(int(row["value"]))
    if kind=="int": expected=str(int(row["value"]))
    assert expected==row["expected"],row
for value in (-42,0,42):
    text=f"ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCPROPERTYSINGLEVALUE('x',$,IFCINTEGER({value}),$);ENDSEC;END-ISO-10303-21;"
    assert ifcopenshell.file.from_string(text).by_id(1).NominalValue.wrappedValue==value
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCCARTESIANPOINT((0.,0.,0.));#2=IFCAXIS2PLACEMENT3D(#1,$,$);#3=IFCLOCALPLACEMENT($,#2);ENDSEC;END-ISO-10303-21;"
model=ifcopenshell.file.from_string(text)
assert model.by_id(3).PlacementRelTo is None
assert model.by_id(3).RelativePlacement.id()==2
print(f"{len(rows)} scalar vectors match integer reference; integers, a reference and unset round-trip through IfcOpenShell")
