#!/usr/bin/env python3
"""🧪️ Exercises referenced intersection representation without erasing its constraints."""
import copy, json, runpy
from pathlib import Path
base = Path(__file__).resolve().parents[1]
m = runpy.run_path(str(base / "🐍️check.py"))
fixture = json.loads((Path(__file__).parent / "allof.json").read_text())
root = Path(m["NORM"]) / "🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
unit = root / "🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema"
m["REF_CTX"]["dir"] = str(unit)
module = m["parse_json"](str(unit / "🔣️.json"))
field = next(f for f in module.recs["OpenTankShellAssessment"].fields if f.name == "assessment")
assert field.ty.kind == "ref" and field.ty.name == fixture["representation"]
assert field.extra["schema"]["allOf"][1]["properties"]["sections"] == fixture["constraint"]
node = field.extra["schema"]
for edit in ("unresolved", "unrelated", "contradiction", "unrecognised", "invalid-bound"):
    changed = copy.deepcopy(node)
    if edit == "unresolved": changed["allOf"][0]["$ref"] += "Missing"
    if edit == "unrelated": changed["allOf"][0]["$ref"] = changed["allOf"][0]["$ref"].replace("/en1998/", "/en1999/")
    if edit == "contradiction": changed["allOf"][1]["properties"]["sections"]["minItems"] = 1
    if edit == "unrecognised": changed["allOf"][1]["properties"]["sections"]["maxItems"] = 1
    if edit == "invalid-bound": changed["allOf"][1]["properties"]["sections"]["maxItems"] = False
    assert m["json_type"](changed, {}, {})[0].kind != "ref", edit
for directory in (root, root / "📸️snapshot"):
    proto = m["parse_proto"](directory / "🛰️.proto")
    assert proto.enums["T1Method"] == ["CT", "RAYLEIGH", "GIVEN"]
Ty, Field, Rec = m["Ty"], m["Field"], m["Rec"]
assert not m["compatible"](Ty("enum", members=fixture["enumOrder"]), Ty("enum", members=list(reversed(fixture["enumOrder"]))))
source = Rec("X", [Field(name, Ty("string")) for name in fixture["wireOrder"]])
twin = Rec("X", [Field(name, Ty("string")) for name in reversed(fixture["wireOrder"])])
issues = []
m["compare_type"]("fixture", "X", source, "ts", twin, issues)
assert any(issue[1] == "order" for issue in issues)
print("referenced intersection, constraints, refusal, enum and order checks passed")
