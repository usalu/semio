"""🧪 Round-trip the native existing-owner relationship fixtures with OpenPyXL."""
from pathlib import Path
import json
from openpyxl.packaging.relationship import Relationship, RelationshipList
from openpyxl.xml.functions import fromstring, tostring

fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️result-apply/relationships.json").read_text())

def round_trip(rows):
    package = RelationshipList([
        Relationship(Id=row["id"], Type=row["type"], Target=row["target"],
                     TargetMode="External" if row["external"] else None)
        for row in rows
    ])
    decoded = RelationshipList.from_tree(fromstring(tostring(package.to_tree())))
    return [(row.Id, row.Type, row.Target, row.TargetMode) for row in decoded]

for case in fixture["cases"]:
    rows = [dict(row) for row in fixture["base"]]
    original = round_trip(rows)
    kind = case["kind"]
    if kind == "insert":
        rows.insert(case["index"], {field: case[field] for field in ("id", "type", "target", "external")})
    elif kind == "modify":
        next(row for row in rows if row["id"] == case["id"])["target"] = case["target"]
    else:
        position = case.get("from", case.get("index"))
        if rows[position]["id"] != case["id"]:
            assert case["error"] == "mutation.apply.missing-target"
            assert round_trip(rows) == original
            continue
        row = rows.pop(position)
        if kind == "move":
            rows.insert(case["to"], row)

    actual = round_trip(rows)
    assert [row[0] for row in actual] == case["expected"]
    assert [row[1] for row in actual] == [source["type"] for source in rows]
    assert [row[3] for row in actual] == ["External" if source["external"] else None for source in rows]
    if "target" in case:
        assert next(row[2] for row in actual if row[0] == case["id"]) == case["target"]
    assert round_trip(fixture["base"]) == original

row = fixture["ownerLifecycle"]["row"]
assert round_trip([row]) == [(row["id"], row["type"], row["target"], "External")]
print("OpenPyXL relationship XML round-tripped existing-owner and owner-lifecycle cases")

central = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/cases.json").read_text())
for name in ("relationshipMove", "relationshipRemove", "relationshipModify", "relationshipInsert"):
    case = central[name]
    rows = [dict(row, id=id, target="https://example.invalid/" + id) for id in case["relationships"]]
    if name == "relationshipInsert":
        rows.insert(case["from"], dict(row, id=case["selected"], target=case["target"]))
    elif name == "relationshipModify":
        selected = rows[case["from"]]
        assert selected["id"] == case["selected"]
        selected["target"] = case["target"]
    else:
        selected = rows.pop(case["from"])
        assert selected["id"] == case["selected"]
        if "to" in case:
            rows.insert(case["to"], selected)
    actual = round_trip(rows)
    assert [entry[0] for entry in actual] == case["expectedRelationships"]
    if "target" in case:
        assert next(entry[2] for entry in actual if entry[0] == case["selected"]) == case["target"]
print("OpenPyXL round-tripped all four central retained relationship fixture shapes")

structural = central["relationshipOwnerRemove"]
owner_rows = [dict(row, id=id, target="https://example.invalid/" + id) for id in structural["relationships"]]
owners = {structural["owner"]: round_trip(owner_rows), structural["otherOwner"]: round_trip(fixture["base"])}
other_before = owners[structural["otherOwner"]]
removed = owners.pop(structural["owner"])
assert [entry[0] for entry in removed] == structural["relationships"]
assert owners == {structural["otherOwner"]: other_before}
print("OpenPyXL round-tripped the detached whole owner's nested relationship rows")
