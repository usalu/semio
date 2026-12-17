from pathlib import Path
import csv
import sqlite3

base = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = base / "🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/distribution.tsv"
db = sqlite3.connect(":memory:")
db.executescript((base / "🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql").read_text())
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
for ordinal, row in enumerate(rows, 1):
    for key, name in [("state", "distributionState"), ("scope", "distributionScope"), ("findings", "distributionFindings"), ("reference", "distributionReference")]:
        db.execute("INSERT INTO din16798_inspection_optional_text(inspection_id,kind,value) VALUES(?,?,?)", (ordinal, name, row[key]))
    status = db.execute("select case when trim(s.value) <> ? and trim(r.value) <> ? and (t.value = ? or (t.value = ? and trim(f.value) <> ?)) then ? else ? end from din16798_inspection_optional_text t join din16798_inspection_optional_text s on s.inspection_id=t.inspection_id and s.kind=? join din16798_inspection_optional_text f on f.inspection_id=t.inspection_id and f.kind=? join din16798_inspection_optional_text r on r.inspection_id=t.inspection_id and r.kind=? where t.inspection_id=? and t.kind=?", ("","","absent","present","","info","unverified","distributionScope","distributionFindings","distributionReference",ordinal,"distributionState")).fetchone()[0]
    assert status == row["expected"], row["case"]
try:
    db.execute("INSERT INTO din16798_inspection_optional_text(inspection_id,kind,value) VALUES(?,?,?)", (1,"distributionState","invalid"))
    raise AssertionError("invalid state accepted")
except sqlite3.IntegrityError:
    pass
print(f"SQLite checked {len(rows)} distribution cases and rejected an invalid state")
