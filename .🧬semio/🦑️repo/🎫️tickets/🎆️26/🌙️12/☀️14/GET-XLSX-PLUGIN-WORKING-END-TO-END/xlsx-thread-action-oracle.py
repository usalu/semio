"""🧪 Synthetic authority matrix and independent OOXML action oracle, not Store proof."""
import importlib.util
import json
from pathlib import Path
import jsonschema

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("selection", HERE / "xlsx-thread-target-oracle.py")
selection = importlib.util.module_from_spec(spec)
spec.loader.exec_module(selection)
fixture = selection.fixture
schema = json.loads((HERE / "xlsx-thread-action.schema.json").read_text())
table = json.loads((HERE / "xlsx-thread-action-cases.json").read_text())
jsonschema.validate(table, json.loads((HERE / "xlsx-thread-action-cases.schema.json").read_text()))
cases = table["cases"]


def run(row):
    change = row["change"]
    data = fixture.fixture("roundtrip")
    if change in {"duplicate-root-id", "duplicate-person-id", "external-thread-target"}:
        data = selection.changed(data, change)
    request = {"baseRevision": "a" * 64, "worksheet": "Data", "rootId": fixture.SPEC["root"], "action": {"kind": row["kind"]}}
    if row["kind"] == "reply":
        request["action"]["text"] = fixture.SPEC["text"]
    jsonschema.validate(request, schema)
    source = ("generation-1", "lease-1", "turn-1", "actor-1")
    current = list(source)
    for key, index in {"generation": 0, "lease": 1, "turn": 2, "actor": 3}.items():
        if change == key:
            current[index] += "-foreign"
    bindings = [] if change == "missing-person" else [fixture.SPEC["responder"]]
    if change == "ambiguous-person":
        bindings.append(fixture.SPEC["author"])
    revision = "b" * 64 if change == "revision" else request["baseRevision"]
    status, target = selection.project(data, "A1", request["baseRevision"], revision)
    if change == "root":
        request["rootId"] = fixture.SPEC["oldReply"]
    if tuple(current) != source or len(bindings) != 1 or status != "target" or selection.identity(request["rootId"]) != selection.identity("{" + target[3] + "}"):
        return "refused", data, None
    persons = selection.xml(fixture.read_parts(data)[target[1]])
    matching = [x for x in persons if x.tag == selection.Q(fixture.T, "person") and selection.identity(x.get("id")) == selection.identity(bindings[0])]
    if len(matching) != 1:
        return "refused", data, None
    result = fixture.synthetic(data, row["kind"])
    fixture.verify(data, result, row["kind"])
    return row["kind"], data, result


def main():
    for row in cases:
        actual, before, after = run(row)
        assert actual == row["expect"], (row["id"], actual)
        if actual == "refused":
            assert after is None
        else:
            assert fixture.read_parts(before)[fixture.NOTE] == fixture.read_parts(after)[fixture.NOTE]
            assert fixture.read_parts(before)[fixture.VML] == fixture.read_parts(after)[fixture.VML]
    forged = {"baseRevision": "a" * 64, "worksheet": "Data", "rootId": fixture.SPEC["root"], "action": {"kind": "reply", "text": "hi", "personId": fixture.SPEC["author"]}}
    try:
        jsonschema.validate(forged, schema)
    except jsonschema.ValidationError:
        pass
    else:
        raise AssertionError("caller-supplied person accepted")
    print("synthetic authority and independent OOXML action oracle passed", len(cases), "cases; no Store issuer exercised")

if __name__ == "__main__":
    main()
