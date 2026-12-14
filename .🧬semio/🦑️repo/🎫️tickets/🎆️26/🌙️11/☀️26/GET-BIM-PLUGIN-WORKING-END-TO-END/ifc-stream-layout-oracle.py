from pathlib import Path
import json
import ifcopenshell

cases = json.loads(Path(__file__).with_name("ifc-stream-layout-vectors.json").read_text())
for row in cases:
    eol = row["eol"]
    schema = row["schema"]
    space = " " if row["space_after_equals"] else ""
    lines = ["ENDSEC;"]
    if row["blank_before_data"]:
        lines += [""]
    lines += ["DATA;", f"#1={space}IFCCARTESIANPOINT((1.,2.,3.));", "ENDSEC;"]
    if row["blank_before_terminator"]:
        lines += [""]
    lines += ["END-ISO-10303-21;", ""]
    tail = eol.join(lines)
    assert tail.encode() == row["tail"].encode(), schema
    header = eol.join(["ISO-10303-21;", "HEADER;", "FILE_DESCRIPTION((''),'2;1');",
                       "FILE_NAME('','',(''),(''),'','','');", f"FILE_SCHEMA(('{schema}'));", ""])
    model = ifcopenshell.file.from_string(header + tail)
    assert model.schema == schema
    assert model.by_id(1).Coordinates == (1., 2., 3.)
print(f"Verified the exact tails and IfcOpenShell decode for {len(cases)} IFC dialects")
