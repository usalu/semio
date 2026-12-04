"""🧪 Check selected payload bounds with a SQLite window oracle."""
import json,sqlite3
from pathlib import Path
here=Path(__file__).resolve().parent
rows=json.loads((here/"cad-ledger-payload-bound-vectors.json").read_text())
with sqlite3.connect(":memory:") as db:
 for row in rows:
  totals=db.execute("select sum(case when json_extract(value, \"$.selected\") then json_extract(value, \"$.forward\") + json_extract(value, \"$.inverse\") else 0 end) over (order by cast(key as integer)) from json_each(?)",(json.dumps(row["rows"]),)).fetchall()
  admissible=[n for (n,) in totals if n<=row["limit"]]
  accepted=len(admissible)==len(totals);used=admissible[-1] if admissible else 0
  assert (accepted,used)==(row["accepted"],row["used"]),row["id"]
laws=(here/"cad-ledger-payload-bound-laws.rs").read_text()
for i,row in enumerate(rows):
 adds="".join("if accepted { accepted = b.charge("+str(x["selected"]).lower()+","+str(x["forward"])+","+str(x["inverse"])+").is_ok(); }" for x in row["rows"])
 budget="budget::TailPayloadBudget::new(Some("+str(row["limit"])+"));"
 if adds:
  body="let mut b="+budget+"let mut accepted=true;"+adds+"assert_eq!(accepted,"+str(row["accepted"]).lower()+");"
 else:
  assert row["accepted"],row["id"]
  body="let b="+budget
 expected="#[test] fn vector_"+str(i)+"(){"+body+"assert_eq!(b.used(),"+str(row["used"])+");}"
 assert expected in laws,row["id"]
assert laws.count("#[test] fn vector_")==len(rows)
print(f"{len(rows)} vectors matched SQLite and native law inputs")
