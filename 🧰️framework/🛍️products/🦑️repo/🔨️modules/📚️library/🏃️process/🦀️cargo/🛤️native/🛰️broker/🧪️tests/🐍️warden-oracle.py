import csv
from pathlib import Path
import sqlite3
import sys


query = """
WITH RECURSIVE observation(
  sequence, name, now, maximum_age, publication, broker_start, expected, latest, actual
) AS (
  SELECT 0, '', 0, 0, NULL, 0, '', NULL, ''
  UNION ALL
  SELECT input.sequence, input.name, input.now, input.maximum_age, input.publication,
    input.broker_start, input.expected,
    CASE WHEN input.publication BETWEEN input.now - input.maximum_age AND input.now
      AND input.publication >= coalesce(observation.latest, 0)
      AND (NOT :previous OR input.publication >= input.broker_start)
      THEN input.publication ELSE observation.latest END,
    CASE WHEN input.publication BETWEEN input.now - input.maximum_age AND input.now
      AND input.publication >= coalesce(observation.latest, 0) THEN 'observed'
      WHEN observation.latest IS NOT NULL THEN 'lost' ELSE 'bootstrap' END
  FROM observation JOIN input ON input.sequence = observation.sequence + 1
)
SELECT name, expected, actual FROM observation WHERE sequence > 0 AND actual <> expected
"""
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE input(sequence, name, now, maximum_age, publication, broker_start, expected)")
with Path(__file__).with_name("🔣️warden.tsv").open() as fixture:
    cases = list(csv.DictReader(fixture, delimiter="\t"))
for sequence, row in enumerate(cases, 1):
    values = (sequence, row["name"], int(row["now"]), int(row["maximumAge"]),
              None if row["publication"] == "-" else int(row["publication"]),
              int(row["brokerStart"]), row["decision"])
    db.execute("INSERT INTO input VALUES (?, ?, ?, ?, ?, ?, ?)", values)
previous = "--previous" in sys.argv
differences = db.execute(query, {"previous": previous}).fetchall()
if differences:
    for name, expected, actual in differences:
        print(f"{name}: expected {expected}, got {actual}")
    sys.exit(1)
print(f"{len(cases)} Warden observations match the SQLite oracle")
