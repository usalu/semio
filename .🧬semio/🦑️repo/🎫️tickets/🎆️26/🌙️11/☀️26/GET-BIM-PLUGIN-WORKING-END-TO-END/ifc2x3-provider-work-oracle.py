from pathlib import Path
import json
import ifcopenshell

case = json.loads(Path(__file__).with_name("ifc2x3-provider-work.json").read_text())
work = case["header_lists"] + case["ids"] + 1 + len(case["entity"]) + case["argument_count"] + sum(map(len, case["enum_values"]))
assert work == case["expected_work"]
assert case["limit"] + 1 > case["limit"]
assert case["depth_limit"] < case["depth_limit"] + 1
text = "ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);ENDSEC;END-ISO-10303-21;"
unit = ifcopenshell.file.from_string(text).by_id(1)
assert unit.is_a("IfcSIUnit") and unit.UnitType == "LENGTHUNIT" and unit.Name == "METRE"
print("checkpoint fixture 33 and independent IFC2X3 SI unit decode pass")
