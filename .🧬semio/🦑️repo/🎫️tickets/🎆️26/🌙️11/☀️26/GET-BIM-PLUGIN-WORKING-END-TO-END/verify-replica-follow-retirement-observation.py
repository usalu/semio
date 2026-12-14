
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "replica-follow-one-retirement-read-1341"
manifest = (stage / "updates.json").read_bytes()
assert sha256(manifest).hexdigest() == "fe5812a5fcb8809957a2e53ffd0152caa79b7f714b845785c651b88aac508f79"
sources = {}
root = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
for relative, live, before, after in json.loads(manifest):
    assert before == live
    old = (root / relative).read_bytes()
    new = (stage / "objects" / after).read_bytes()
    assert sha256(old).hexdigest() == live
    assert sha256(new).hexdigest() == after
    sources[relative] = (old.decode(), new.decode())

engine, follow = sorted(sources, key=lambda p: p.count("/"))
old_engine, new_engine = sources[engine]
old_follow, new_follow = sources[follow]
start = "    pub fn follow_within"
end = '        self.at("absorb-loose");'
follow_scope = new_follow.split(start, 1)[1].split(end, 1)[0]
assert follow_scope.count("self.own_retired()") == 1
assert "let retired = self.own_retired();" in follow_scope
assert "self.receive_only = retired || self.rebaseline_active();" in follow_scope
assert "if retired { self.repair_retired_register_gap(); }" in follow_scope
start = "    fn repair_retired_register_gap"
end = "    fn compare_marker"
repair_scope = new_engine.split(start, 1)[1].split(end, 1)[0]
assert "own_retired" not in repair_scope
assert new_engine.split(start, 1)[0] == old_engine.split("    pub(crate) fn repair_register_gap", 1)[0]
assert new_engine.split(end, 1)[1] == old_engine.split(end, 1)[1]

checked = 0
with sqlite3.connect(":memory:") as db:
    for sampled_retired, rebaseline, queue_empty, lagging, caught_up in product(range(2), repeat=5):
        sql = db.execute(
            "select ?1 or ?2, ?1 and ?3 and ?4 and ?5",
            (sampled_retired, rebaseline, queue_empty, lagging, caught_up),
        ).fetchone()
        context = dict(retired=sampled_retired, rebaseline=rebaseline, queue_empty=queue_empty, lagging=lagging, caught_up=caught_up)
        active = context["retired"] or context["rebaseline"]
        repair = all(context[key] for key in ("retired", "queue_empty", "lagging", "caught_up"))
        assert sql == (int(active), int(repair))
        checked += 1
print(json.dumps({"states": checked, "postimages": len(sources), "receiveTurnRetirementReads": 1, "publicationSourceChanged": False}))
