import json
import sqlite3
import sys
def cost(case, width, conservative=False):
    key = case["query"].encode()
    total = visits = matches = 0
    for value in (x.encode() for x in case["links"]):
        if len(value) != len(key):
            total += 1
            visits += 1
            continue
        for start in range(0, len(key), min(width, 64)):
            chunk = min(width, 64, len(key)-start)
            misses = [i+1 for i, (a,b) in enumerate(zip(value[start:start+chunk], key[start:start+chunk])) if a != b]
            total += chunk if conservative or not misses else misses[0]
            visits += 1
            if misses:
                break
        else:
            matches += 1
            if matches == 2:
                return total, visits
    return total+1, visits+1
with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)["cases"]
regressions=[]
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE links (id BLOB NOT NULL)")
    for case in cases:
        db.execute("DELETE FROM links")
        db.executemany("INSERT INTO links VALUES (?)", ((value.encode(),) for value in case["links"]))
        found, = db.execute("SELECT COUNT(*) FROM links WHERE id=?", (case["query"].encode(),)).fetchone()
        assert ["absent","missing","ambiguous"][min(found,2)] == case["expected"]
        for width in [1,2,7,64,128]:
            work, visits = cost(case,width)
            assert work == case["chargedWork"], case["id"]
            if width >= 64 and "visitsAt64" in case:
                assert visits == case["visitsAt64"], case["id"]
        previous, _ = cost(case,64,True)
        if previous != case["chargedWork"]:
            regressions.append([case["id"],previous,case["chargedWork"]])
assert ["early-mismatch-costs-one-byte",65,2] in regressions
print(json.dumps({"vectors":len(cases)*5,"previousOvercharges":regressions}))
