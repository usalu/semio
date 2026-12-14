from pathlib import Path
import json, ifcopenshell
cases=json.loads(Path(__file__).with_name("part21-header-selection.json").read_text())
def quoted(value): return "\x27"+value.replace("\x27","\x27\x27")+"\x27"
def value(item):
    if "text" in item: return quoted(item["text"])
    return "("+",".join(quoted(v) for v in item["list"])+")"
for case in cases:
    fields=[]
    for index in range(max(len(case["attributes"]),len(case["args"]))):
        attr=case["attributes"][index] if index<len(case["attributes"]) else None
        arg=case["args"][index] if index<len(case["args"]) else None
        if arg is None or (attr=="list" and arg=={"list":[]}): arg={"list":[""]} if attr=="list" else {"text":""}
        fields.append(value(arg))
    assert case["name"]+"("+",".join(fields)+");"==case["expected"]
text="ISO-10303-21;HEADER;"+"".join(c["expected"] for c in cases)+"ENDSEC;DATA;#1=IFCCARTESIANPOINT((1.,2.));ENDSEC;END-ISO-10303-21;"
assert list(ifcopenshell.file.from_string(text).by_id(1).Coordinates)==[1.,2.]
print("three header selection fixtures and IFC2X3 decode pass")
