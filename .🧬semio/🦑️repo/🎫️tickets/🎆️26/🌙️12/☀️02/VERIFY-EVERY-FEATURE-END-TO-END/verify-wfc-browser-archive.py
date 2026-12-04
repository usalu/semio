import hashlib
import json
import pathlib
import sqlite3
import sys


folder = pathlib.Path(sys.argv[1])
evidence = json.loads((folder / "archive-evidence.json").read_text(encoding="utf-8"))
payload = (folder / "wfc-authored-pin.semio-archive").read_bytes()
assert payload[0] == 1
at = 1


def varint():
    global at
    result = 0
    for shift in range(0, 64, 7):
        byte = payload[at]
        at += 1
        result |= (byte & 0x7f) << shift
        if byte < 128:
            assert shift == 0 or byte
            return result
    raise ValueError("Invalid archive length")


def field():
    global at
    count = varint()
    value = payload[at:at + count]
    assert len(value) == count and value
    at += count
    return value


def sha256(data):
    return hashlib.sha256(data).hexdigest()


pack, history = field(), field()
assert varint() == 0 and at == len(payload)
assert evidence["archive"] == {
    "bytes": len(payload), "sha256": sha256(payload),
    "parentPack": sha256(pack), "parentHistory": sha256(history),
}
assert evidence["errors"] == []

with sqlite3.connect(":memory:") as sql:
    same = sql.execute(
        "SELECT json_extract(?, '$.edited') = json_extract(?, '$.restored')",
        (json.dumps(evidence), json.dumps(evidence)),
    ).fetchone()
    assert same == (1,)
    evidence_json = json.dumps(evidence)
    if evidence["variant"] == "wfc3d":
        pin = sql.execute(
            """SELECT json_extract(?, '$.restored[0].id'), json_extract(?, '$.restored[0].label'),
                      json_array_length(?, '$.fresh'), json_array_length(?, '$.restored')""",
            (evidence_json,) * 4,
        ).fetchone()
        assert pin == ("room-a", "room-a · room", 0, 1)
    else:
        pixel = sql.execute("SELECT value FROM json_each(?, '$.restored') ORDER BY key", (evidence_json,))
        assert [row[0] for row in pixel] == [96, 165, 250, 255]
print(f'{evidence["variant"]} archive framing, SHA-256, and restored pin match the independent reference.')
