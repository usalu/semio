import json
import sqlite3
from pathlib import Path

path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧪️tests/structured-optional-dedup.json")
case = json.loads(path.read_text())
small = case["expected"]
large = json.loads(json.dumps(small))
large[0]["topicContribution"]["payload"]["label"] = "x" * case["oversizedLabelBytes"]
encode = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
db = sqlite3.connect(":memory:")
db.execute("create table candidates(position integer, module text, bytes integer)")
for index, value in enumerate([large, small]):
    payload = value[0]["topicContribution"]["payload"]
    db.execute("insert into candidates values (?, ?, ?)", (index, payload["moduleId"], len(encode(value).encode())))
entry_limit = len(encode(small).encode())
large_limit = len(encode(large).encode())
assert entry_limit < large_limit
for total_limit in (entry_limit, large_limit, case["outputLimit"]):
    selected = db.execute("select position from candidates where bytes <= ? and bytes <= ? order by position limit 1", (entry_limit, total_limit)).fetchone()[0]
    assert selected == case["selectedIndex"]
assert small[0]["topicContribution"]["payload"]["label"] == case["smallLabel"]
print("optional dedup fixture oracle passed")
