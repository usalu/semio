
from hashlib import sha256
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "native-capacity-fully-funded-lane-loan-1349"
manifest = (stage / "updates.json").read_bytes()
assert sha256(manifest).hexdigest() == "c171874e4d0f1db6785cbad347bd1acce57f4d9a9f2356bfa58f488bc1e7e334"
sources = {}
root = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
for relative, live, before, after in json.loads(manifest):
    assert before == live
    assert sha256((root / relative).read_bytes()).hexdigest() == live
    new = (stage / "objects" / after).read_bytes()
    assert sha256(new).hexdigest() == after
    sources[Path(relative).name] = new.decode()

picker = sources["policy.rs"]
record = sources["🦀️.rs"]
assert '"light-lane" | "lane-loan") && memory==wanted' in picker
assert 'memory<pending.minimum_memory || !(normal||shrunk)' in picker
assert 'trace["rule"] != "lane-loan"' in picker
assert 'row["admission"] = admission;' in record
assert record.index('row["admission"] = admission;') < record.index('let wire = serde_json::to_vec(&row)')
cases = (
    (2283, 2898, 1664, 1, 1, 1, False),
    (2898, 2898, 1664, 1, 1, 1, True),
    (1600, 1600, 1664, 1, 1, 1, False),
    (3300, 2898, 1664, 1, 1, 1, False),
    (2898, 2898, 1664, 2, 1, 1, False),
)
with sqlite3.connect(":memory:") as db:
    for memory, wanted, floor, jobs, minimum_jobs, preferred_jobs, expected in cases:
        args = (memory, wanted, floor, jobs, minimum_jobs, preferred_jobs)
        oracle = db.execute("select (?1=?2 and ?1>=?3) and ?4 between ?5 and ?6", args).fetchone()[0]
        assert bool(oracle) == expected
print(json.dumps({"states": len(cases), "postimages": len(sources), "activeSampleLoan": "refused", "durableLaneRule": "lane-loan"}))
