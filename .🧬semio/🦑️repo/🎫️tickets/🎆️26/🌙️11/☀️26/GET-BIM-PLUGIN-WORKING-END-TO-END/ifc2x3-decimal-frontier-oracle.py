from pathlib import Path
import json, ifcopenshell
cases=json.loads(Path(__file__).with_name("ifc2x3-decimal-frontier.json").read_text())
for case in cases:
    raw=case["coefficient"].encode("utf-8")
    valid=bool(raw) and case["scale"]<=2147483647 and all(48<=byte<=57 for byte in raw)
    assert valid==case["valid"],case
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCPROPERTYSINGLEVALUE('x',$,IFCREAL(1.25E-7),$);ENDSEC;END-ISO-10303-21;"
assert ifcopenshell.file.from_string(text).by_id(1).NominalValue.wrappedValue==1.25e-7
print("six IFC2X3 decimal predicate vectors and IFCREAL decode pass")
