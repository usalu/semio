"""🐍️ Independent oracle of the ensure rules of the mesh: plays the language-agnostic fixture (gate version of a program text, whether a machine starts its enrolment, which store snapshot is the source) with its own code.
@see ../../🧬️schema/🔣️.json
"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"..","..","🧪️tests","🧫️fixtures","🛰️ensure.json"),encoding="utf-8"))
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
RULE=POLICY["ensure"]

def gate_version(text):
    key=RULE["gateVersionPattern"]
    at=text.find(key)
    if at<0: return 0
    digits=""
    for ch in text[at+len(key):]:
        if not ch.isdigit() or not ch.isascii(): break
        digits+=ch
    return int(digits) if digits else 0

def decision(facts):
    if facts["machine"] is not True: return "unknown"
    if facts["listening"] and facts["roster"] and facts["installedVersion"]>=POLICY["gateVersion"]: return "ready"
    stamp=facts["stamp"]
    age=None if stamp is None else facts["nowMs"]-stamp["atMs"]
    if age is not None and age>=0:
        if stamp["alive"] and age<RULE["runningMilliseconds"]: return "running"
        if age<RULE["intervalMilliseconds"]: return "recent"
    return "run"

def pick(candidates):
    def sound(candidate):
        rows=[r for r in candidate["files"] if not any(part in r["path"] for part in RULE["excluded"])]
        return any(r["path"]==RULE["program"] for r in rows) and all(any(r["path"].startswith(p) for r in rows) for p in RULE["required"]) and all(r["actual"] is not None and r["actual"]==r["sealed"] for r in rows)
    good=sorted((c for c in candidates if sound(c)),key=lambda c:(-c["createdMs"],c["digest"]))
    return good[0]["digest"] if good else None

checks=mismatches=0
def check(name,got,expected):
    global checks,mismatches
    checks+=1
    if got!=expected:
        mismatches+=1
        print(f"MISMATCH {name}: got {got!r}, expected {expected!r}",file=sys.stderr)

for row in FIXTURE["gateVersion"]: check("gateVersion "+row["text"][:20],gate_version(row["text"]),row["expected"])
for row in FIXTURE["decision"]: check(row["name"],decision(row["facts"]),row["expected"])
for row in FIXTURE["pick"]: check(row["name"],pick(row["candidates"]),row["expected"])
print(f"{checks} checks, {mismatches} mismatches")
sys.exit(1 if mismatches else 0)
