import json
from pathlib import Path
import sqlite3
import sys


fixture = json.loads(Path(__file__).with_name("🔣️warden-read.json").read_text())
db = sqlite3.connect(":memory:")
red = "--whole-file" in sys.argv
differences = []
for case in fixture["files"]:
    query = """
    SELECT
      CASE WHEN :red
        THEN CASE WHEN :kind = 'directory' THEN 0 ELSE :actualBytes END
        WHEN :kind = 'file' AND :declaredBytes BETWEEN 1 AND :maximum
          THEN min(:actualBytes, :declaredBytes + 1)
        ELSE 0 END,
      CASE WHEN :red THEN :kind <> 'directory' AND :actualBytes > 0
        ELSE :kind = 'file' AND :declaredBytes BETWEEN 1 AND :maximum
          AND :declaredBytes = :actualBytes AND :stable END
    """
    actual = db.execute(query, {"red": red, "maximum": fixture["maximumStateBytes"], **case}).fetchone()
    expected = (case["readBytes"], case["accepted"])
    if actual != expected:
        differences.append((case["name"], expected, actual))

for case in fixture["content"]:
    sample = json.dumps(case["sample"])
    query = """
    SELECT json_type(:value,'$.version')='integer' AND json_extract(:value,'$.version')=1
      AND json_type(:value,'$.atMs')='integer' AND json_extract(:value,'$.atMs')>=0
      AND json_extract(:value,'$.level') IN ('calm','guard','danger')
      AND json_type(:value,'$.suspended')='array'
      AND (json_type(:value,'$.host.swapOutMegabytesPerSecond')='null'
        OR (json_type(:value,'$.host.swapOutMegabytesPerSecond') IN ('real','integer')
            AND json_extract(:value,'$.host.swapOutMegabytesPerSecond')>=0)),
      CAST(ceil(json_extract(:value,'$.host.swapOutMegabytesPerSecond') * 1048576) AS INTEGER)
    """
    accepted, rate = db.execute(query, {"value": sample}).fetchone()
    if bool(accepted) != case["accepted"] or accepted and rate != case.get("swapBytes"):
        differences.append((case["name"], case["accepted"], bool(accepted)))
for row in differences:
    print(row)
if differences:
    sys.exit(1)
print(f'{len(fixture["files"])} file-read vectors · {len(fixture["content"])} pressure projections')
