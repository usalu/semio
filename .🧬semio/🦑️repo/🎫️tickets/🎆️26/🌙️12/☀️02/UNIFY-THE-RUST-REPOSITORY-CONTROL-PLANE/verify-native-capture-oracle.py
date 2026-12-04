import hashlib
import json
from pathlib import Path
import sys

witness = json.loads(Path(sys.argv[1]).read_text())
protocol = witness["protocol"]
answers = {}
for case in witness["cases"]:
    active = case["active"]
    groups = [(name, group) for name, group in protocol["inferrers"].items() if name not in protocol["derived"] or name in active]
    def contains(path, fragments):
        return any(fragment in path for fragment in fragments)
    rows = [row for row in case["raw"] if not contains(row["path"], protocol["none"]) and not any(contains(row["path"], group["sources"]) for _, group in groups)]
    rows += [{"kind":"stamp", "path":"inferrer:" + name, "fact":active.get(name, group["stamp"]), "scope":group["scope"]} for name, group in groups]
    assert rows == case["classified"], case["name"]
    facts = [[row["kind"], row["path"], row["fact"] if row["kind"] == "stamp" else row["fact"]["sha256"]] for row in rows]
    facts.sort(key=lambda row:(row[1],row[2]))
    digest = hashlib.sha256(json.dumps(facts,ensure_ascii=False,separators=(",",":")).encode()).hexdigest()
    answers[case["name"]] = digest
    print(case["name"], len(case["raw"]), len(rows), digest)
assert answers["both-settled"] == answers["changed-ignored-section"]
assert answers["both-settled"] != answers["changed-kept-section"]
assert answers["both-settled"] != answers["changed-unclassified"]
assert len({answers["both-settled"],answers["precision-unavailable"],answers["both-unavailable"]}) == 3
print("six retained classifier cases and independent digest checks passed")
