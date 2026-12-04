"""🚦 Independent SQLite oracle for edit-health admission."""
import json, sqlite3, sys
cases=json.load(sys.stdin)["cases"]
db=sqlite3.connect(":memory:")
print(json.dumps([db.execute("select case when ? = 'edit-health typescript' then 4096 else null end, case when ? then 'done' else 'refused' end, case when ? in ('edit-health typescript', 'edit-health rust') then 'batch' else 'interactive' end",(c["label"],c["granted"],c["label"])).fetchone() for c in cases]))
