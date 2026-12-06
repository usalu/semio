import json
import sqlite3
from pathlib import Path

cases=json.loads((Path(__file__).parent / "🧫️fixtures/adaptive-work.json").read_text())
db=sqlite3.connect(":memory:")
for c in cases:
    q="select case when :held is null then min(:maximum,max(0,:turn-10),max(0,:free-10)) else max(min(:maximum,:turn,max(0,:held-4)),min(:maximum,max(0,:turn-1),max(0,:free+:held-5))) end"
    actual=db.execute(q,c).fetchone()[0]
    assert actual==c["offered"],(c,actual)
print("adaptive work SQLite oracle passed")
