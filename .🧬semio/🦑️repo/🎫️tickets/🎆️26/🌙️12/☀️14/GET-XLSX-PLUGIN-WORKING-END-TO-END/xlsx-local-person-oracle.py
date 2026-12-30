"""🧪 Synthetic local-person custody law with independent OOXML parsing; not a real issuer."""
import copy
import importlib.util
import json
from pathlib import Path
import jsonschema
from lxml import etree

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("fixture", HERE / "xlsx-comment-ooxml-oracle.py")
fixture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixture)
table = json.loads((HERE / "xlsx-local-person-cases.json").read_text())
jsonschema.validate(table, json.loads((HERE / "xlsx-local-person-cases.schema.json").read_text()))
Q = fixture.Q
NEW = "{00000000-0000-0000-0000-000000000099}"


def run(case):
    change = case["change"]
    original = fixture.fixture("roundtrip")
    parts = fixture.read_parts(original)
    root = etree.fromstring(parts[fixture.PN])
    if change == "duplicate-person":
        root.append(copy.deepcopy(root[0]))
    if change == "external-marker":
        root[0].set("providerId", "synthetic-local-marker")
        root[0].set("userId", "actor-1")
    if change == "id-collision":
        root[0].set("id", NEW)
    if change == "changed-person":
        root[1].set("displayName", "Changed after issue")
    baseline = [etree.tostring(x) for x in root]
    captured = ("doc-1", "actor-1", "gen-1", "revision-1", "lease-1")
    current = list(captured)
    for key, index in {"foreign-document":0, "foreign-actor":1, "stale-generation":2, "stale-revision":3, "foreign-lease":4}.items():
        if change == key:
            current[index] += "-other"
    ids = [row.get("id", "").lower() for row in root if row.tag == Q(fixture.T, "person")]
    if change == "denied":
        outcome = "wait"
    elif change in {"no-actor", "cancelled"} or tuple(current) != captured or len(ids) != len(set(ids)):
        outcome = "refuse"
    elif change in {"reuse", "changed-person"}:
        issued = fixture.SPEC["responder"].lower()
        selected = [x for x in root if x.get("id", "").lower() == issued]
        expected = etree.fromstring(fixture.read_parts(original)[fixture.PN])[1]
        outcome = "reuse" if len(selected) == 1 and etree.tostring(selected[0]) == etree.tostring(expected) else "refuse"
    elif NEW.lower() in ids:
        outcome = "refuse"
    else:
        # The provider encoding is deliberately unspecified: this only tests the shape and isolation law.
        etree.SubElement(root, Q(fixture.T, "person"), id=NEW, displayName="Local actor")
        outcome = "create"
    if outcome == "create":
        assert [etree.tostring(x) for x in root[:-1]] == baseline
        assert root[-1].get("id") == NEW
    else:
        assert [etree.tostring(x) for x in root] == baseline
    assert fixture.read_parts(original)[fixture.NOTE] == parts[fixture.NOTE]
    assert fixture.read_parts(original)[fixture.VML] == parts[fixture.VML]
    return outcome


def main():
    for case in table["cases"]:
        result = run(case)
        assert result == case["expect"], (case["id"], result)
    print("local person custody oracle passed", len(table["cases"]), "synthetic cases; no real actor issuer exercised")

if __name__ == "__main__":
    main()
