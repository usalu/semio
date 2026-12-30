"""🔎️ SQLite reference for proposed exact native capture receipt decisions."""
import json
import pathlib
import sqlite3

data = json.loads(pathlib.Path(__file__).with_name("🧫️archive-capture-receipt.json").read_text())
database = sqlite3.connect(":memory:")
query = """
SELECT CASE
 WHEN NOT :available THEN 'unavailable'
 WHEN :cancelled THEN 'cancelled'
 WHEN json_extract(:before,'$.revision') <> json_extract(:after,'$.revision')
   OR json_extract(:before,'$.generation') <> json_extract(:after,'$.generation')
   OR json_extract(:before,'$.children') <> json_extract(:after,'$.children')
   OR json_extract(:before,'$.incarnation') <> json_extract(:after,'$.incarnation') THEN 'stale'
 WHEN :archive + :receipt + :other > :limit THEN 'over-budget'
 WHEN :instance <> :recipient_instance OR :operation <> :recipient_operation THEN 'foreign'
 ELSE 'received' END
"""
for row in data["cases"]:
    value = data["base"] | row["change"]
    parameters = {"available": value["available"], "cancelled": value["cancelled"],
                  "before": json.dumps(value["before"]), "after": json.dumps(value["after"]),
                  "archive": value["archiveBytes"], "receipt": value["receiptBytes"], "other": value["otherFrameBytes"], "limit": value["frameLimit"],
                  "instance": value["instance"], "recipient_instance": value["recipientInstance"],
                  "operation": value["operation"], "recipient_operation": value["recipientOperation"]}
    actual = database.execute(query, parameters).fetchone()[0]
    assert actual == row["expected"], (row["name"], actual, row["expected"])
print(f"SQLite {sqlite3.sqlite_version}: {len(data['cases'])} proposed receipt outcomes passed")
