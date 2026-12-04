"""💽️ Independent SQLite decision oracle for the shared serial admission corpus."""
import json, sqlite3, sys
cases = json.load(open(sys.argv[1], encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
query = """SELECT CASE WHEN max(minimum, (planned * share + 9999) / 10000) - min(max(minimum, (planned * share + 9999) / 10000), max(0, slack) * credit / 10000) + reserve <= free THEN 'whole-build' WHEN allowed AND free >= minimum + reserve THEN 'serial-passes' ELSE 'refused' END FROM (SELECT ? free, ? planned, ? minimum, ? reserve, ? slack, ? share, ? credit, ? allowed)"""
print(json.dumps([db.execute(query, (c["hostFreeBytes"], c["plannedBytes"], c["minimumBytes"], c["reserveBytes"], c["slackBytes"], c["planShareBasisPoints"], c["slackCreditBasisPoints"], c["allowSerial"])).fetchone()[0] for c in cases]))
