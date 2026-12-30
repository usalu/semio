import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("signature-cache-cases.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for c in cases:
    a,b=c["first"],c["second"]
    result=db.execute("select case when ?=? and ?=? and ?=? then ? else ? end",(a["revision"],b["revision"],a["objects"],b["objects"],a["document"],b["document"],a["signed"],b["signed"])).fetchone()[0]
    assert bool(result)==c["cachedSigned"],c["id"]
print(f"SQLite cache-key oracle: {len(cases)} cases passed")
