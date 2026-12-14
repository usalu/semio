from pathlib import Path
import json, ifcopenshell
v=json.loads(Path(__file__).with_name("ifc2x3-lexical-frontier.json").read_text())
for case in v["binary"]:
    x=case["value"]; valid=bool(x) and x[0] in "0123" and all(c in "0123456789ABCDEF" for c in x[1:])
    if valid: valid=(x[0]=="0") if len(x)==1 else int(x[1],16)<2**(4-int(x[0]))
    assert valid==case["valid"],case
for case in v["keyword"]:
    x=case["value"]; valid=bool(x) and all(c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ_" or (i>0 and c in "0123456789") for i,c in enumerate(x))
    assert valid==case["valid"],case
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);ENDSEC;END-ISO-10303-21;"
unit=ifcopenshell.file.from_string(text).by_id(1)
assert unit.UnitType=="LENGTHUNIT" and unit.Name=="METRE"
print("19 keyword/binary vectors pass; IFC2X3 entity and enum decode")
