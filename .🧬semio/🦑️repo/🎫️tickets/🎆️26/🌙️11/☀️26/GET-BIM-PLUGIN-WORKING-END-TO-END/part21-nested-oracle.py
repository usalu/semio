from pathlib import Path
import json
import ifcopenshell
rows = json.loads(Path(__file__).with_name("part21-nested-vectors.json").read_text())
def emit(v):
    if "list" in v: return "(" + ",".join(map(emit, v["list"])) + ")"
    if "typed" in v: return v["typed"] + "(" + ",".join(map(emit, v["items"])) + ")"
    if "string" in v: return "\x27" + v["string"].replace("\x27", "\x27\x27") + "\x27"
    return v.get("real", v.get("atom"))
for row in rows:
    assert "#" + str(row["id"]) + "=" + row["name"] + "(" + ",".join(map(emit,row["args"])) + ");" == row["expected"]
text = "ISO-10303-21;HEADER;FILE_DESCRIPTION((\x27\x27),\x272;1\x27);FILE_NAME(\x27\x27,\x27\x27,(\x27\x27),(\x27\x27),\x27\x27,\x27\x27,\x27\x27);FILE_SCHEMA((\x27IFC2X3\x27));ENDSEC;DATA;" + "".join(r["expected"] for r in rows[:3]) + "ENDSEC;END-ISO-10303-21;"
model = ifcopenshell.file.from_string(text)
assert model.by_id(1).Coordinates == (1., 2., 3.)
assert model.by_id(2).NominalValue.wrappedValue == 1.25
assert [p.id() for p in model.by_id(3).Points] == [1, 1]
print("4 nested canonical vectors match independent formatter; 3 IFC rows decoded by IfcOpenShell")
