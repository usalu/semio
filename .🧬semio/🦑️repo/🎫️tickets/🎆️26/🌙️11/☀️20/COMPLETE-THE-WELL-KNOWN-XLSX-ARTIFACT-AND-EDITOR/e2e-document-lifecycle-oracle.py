import json
import re
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("e2e-document-lifecycle-cases.json").read_text())
db = sqlite3.connect(":memory:")
name = cases["name"]

for item in cases["catalog"]:
    selected = db.execute("""
        SELECT row.value FROM json_each(?) row
        WHERE row.value ->> '$.name' = ?
          AND row.value ->> '$.id' NOT IN (SELECT value ->> '$.id' FROM json_each(?))
        ORDER BY row.key
    """, (json.dumps(item["after"]), name, json.dumps(item["before"]))).fetchall()
    documents = [json.loads(row[0]) for row in selected]
    if len(documents) > 1:
        actual = {"kind": "ambiguous", "ids": [document["id"] for document in documents]}
    elif documents and documents[0]["persisted"]:
        actual = {"kind": "kept", "document": documents[0]}
    else:
        actual = {"kind": "waiting"}
    assert actual == item["expected"], item

for require_live_receipt, group in [(True, "retention"), (False, "closed")]:
    for item in cases[group]:
        selected = db.execute("""
            SELECT value FROM json_each(?) WHERE value ->> '$.id' = ?
        """, (json.dumps(item["rows"]), item["document"]["id"])).fetchall()
        document = json.loads(selected[0][0]) if len(selected) == 1 else None
        actual = document if document and (document["persisted"] or not require_live_receipt) and document["name"] == item["document"]["name"] else None
        assert actual == item["expected"], item


def matching_codes(events, document_name):
    codes = set()
    rows = db.execute("""
        SELECT substr(value, length('shell.documentTransfer.') + 1,
                      instr(value, '|') - length('shell.documentTransfer.') - 1),
               substr(value, instr(value, '|') + 1)
        FROM json_each(?)
        WHERE value GLOB 'shell.documentTransfer.*|*'
    """, (json.dumps(events),)).fetchall()
    for code, text in rows:
        quoted = re.search(r"“(.*)”|„(.*)“", text)
        if quoted and (quoted.group(1) if quoted.group(1) is not None else quoted.group(2)) == document_name:
            codes.add(code)
    return codes


for item in cases["transfer"]:
    stop_codes = {
        "open": ("load-failed", "load-cancelled", "file-open-failed", "open-cancelled"),
        "save": ("file-save-failed", "file-save-cancelled", "file-save-history-active"),
    }
    complete = {"open": "file-opened", "save": "file-saved"}[item["transfer"]]
    codes = matching_codes(item["events"], item.get("documentName", name))
    actual = "failed" if codes.intersection(stop_codes[item["transfer"]]) else "complete" if complete in codes else "pending"
    assert actual == item["expected"], item

for item in cases["reopen"]:
    selected = db.execute("""
        SELECT value FROM json_each(?)
        WHERE value NOT IN (SELECT value FROM json_each(?))
        GROUP BY value ORDER BY min(key)
    """, (json.dumps(item["after"]), json.dumps(item["before"]))).fetchall()
    opened = "file-opened" in matching_codes(item["events"], item.get("documentName", name))
    actual = [row[0] for row in selected] if opened and selected else None
    assert actual == item["expected"], item

print("SQLite independently passed", sum(len(group) for group in cases.values() if isinstance(group, list)), "document lifecycle cases")
