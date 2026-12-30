"""🔎️ Independent SQLite and hashlib check of proposed import decisions."""
import hashlib
import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name("🧫️explicit-import-ingress.json").read_text())
db = sqlite3.connect(":memory:")
query = """
WITH pages AS (
 SELECT CAST(key AS INTEGER) AS n, json_extract(value,'$.offset') AS off,
        json_extract(value,'$.hex') AS octets, length(json_extract(value,'$.hex')) / 2 AS size
 FROM json_each(:pages)
), ordered AS (
 SELECT *, coalesce(sum(size) OVER (ORDER BY n ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),0) AS expected_offset
 FROM pages
), facts AS (
 SELECT coalesce(sum(size),0) AS extent, coalesce(sum(off <> expected_offset OR size = 0),0) AS broken,
        coalesce(group_concat(octets,'' ORDER BY n),'') AS octets FROM ordered
)
SELECT CASE
 WHEN :members <> 0 THEN 'recursive-fallback'
 WHEN :length <> :sealed_length OR :sha <> :sealed_sha THEN 'seal-refused'
 WHEN extent <> :length OR broken <> 0 OR octets <> :selected THEN 'page-refused'
 WHEN :native_schema <> :app_schema THEN 'schema-refused'
 WHEN :picker_source <> :admitted_source OR :picker_operation <> :operation THEN 'source-refused'
 WHEN :captured_revision <> :current_revision OR :admitted_a <> :current_a OR :admitted_b <> :current_b THEN 'stale-target'
 WHEN :cancel = 'before-publish' THEN 'cancel-before-publish'
 WHEN (:instance <> :terminal_instance OR :operation <> :terminal_operation) AND :cancel = 'after-publish' THEN 'cancel-pending'
 WHEN :instance <> :terminal_instance OR :operation <> :terminal_operation THEN 'terminal-pending'
 WHEN :terminal = 'refused' THEN 'terminal-refused'
 WHEN :terminal = 'pending' AND :cancel = 'after-publish' THEN 'cancel-pending'
 WHEN :terminal = 'pending' THEN 'terminal-pending'
 ELSE 'completed' END FROM facts
"""
for row in fixture["cases"]:
    value = fixture["base"] | row["change"]
    data = bytes.fromhex(value["selectedHex"])
    args = {
        "pages": json.dumps(value["pages"]), "members": value["memberCount"],
        "length": len(data), "sealed_length": value["sealLength"],
        "sha": hashlib.sha256(data).hexdigest(), "sealed_sha": value["sealSha256"],
        "selected": value["selectedHex"], "native_schema": value["nativeSchema"], "app_schema": value["appSchema"],
        "admitted_a": value["admittedWitness"][0], "admitted_b": value["admittedWitness"][1],
        "current_a": value["currentWitness"][0], "current_b": value["currentWitness"][1],
        "instance": value["instance"], "operation": value["operation"],
        "terminal_instance": value["terminalInstance"], "terminal_operation": value["terminalOperation"],
        "picker_source": value["pickerSource"], "admitted_source": value["admittedSource"], "picker_operation": value["pickerOperation"],
        "captured_revision": value["capturedRevision"], "current_revision": value["currentRevision"],
        "cancel": value["cancel"], "terminal": value["terminal"],
    }
    actual = db.execute(query, args).fetchone()[0]
    assert actual == row["expected"], (row["name"], actual, row["expected"])
print(f"SQLite {sqlite3.sqlite_version}: {len(fixture['cases'])} independent outcomes passed")
