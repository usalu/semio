"""🐍️ Independent oracle of the convergence rules: which remedy a differing field gets, how fields with one remedy fold into one row, which status a plan has, and which self-check reports of a newer child an older daemon accepts, derived with plain Python rules (no shared code, no policy table) and compared with the fixture."""
import json,os,re,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
bad=[]
ORDER=["clear-exclude","report-tracked-ignored","guards-differ","code-refused","code-adopting","rescan","git-heal","view-differs"]
AUTO={"clear-exclude":True,"report-tracked-ignored":False,"guards-differ":False,"code-refused":False,"code-adopting":True,"rescan":True,"git-heal":True,"view-differs":False}
def remedy(field,exclude,pending):
    if field=="guards.infoExclude":return "clear-exclude"
    if field=="guards.trackedIgnored":return "clear-exclude" if exclude=="present" else "report-tracked-ignored"
    if field.startswith("guards."):return "guards-differ"
    if field=="code":return "code-refused" if pending=="refused" else "code-adopting"
    if field=="manifest":return "rescan"
    if field in("head.commit","indexTree"):return "git-heal"
    if field=="view.digest":return "view-differs"
    return None
def plan(fields,exclude,pending):
    rows={}
    for f in fields:
        r=remedy(f,exclude,pending)
        if r is not None:rows.setdefault(r,[]).append(f)
    return [{"remedy":r,"auto":AUTO[r],"fields":rows[r]} for r in ORDER if r in rows]
def status(rows,healed):
    if not rows:return "converged"
    if any(not r["auto"] for r in rows):return "blocked"
    return "healing" if healed else "waiting"
for case in fx["plans"]:
    rows=plan(case["differs"],case["exclude"],case["pending"])
    if rows!=case["remedies"]:bad.append(("plan",case["id"],rows))
    if status(rows,case.get("healed",False))!=case["status"]:bad.append(("status",case["id"]))
sha=re.compile(r"^[0-9a-f]{64}$")
def count(v):return isinstance(v,int) and not isinstance(v,bool) and v>=0
def accepted(line):
    try:
        if line.get("version")!=1 or not isinstance(line.get("ok"),bool):return False
        d=line.get("digest")
        if not(d is None or (isinstance(d,str) and sha.match(d))):return False
        if not all(count(line.get(k)) for k in("modules","schemas","texts")):return False
        e=line.get("error",0)
        if not(e is None or (isinstance(e,str) and len(e)<=2048)):return False
        if "skipped" in line:
            s=line["skipped"]
            if not(isinstance(s,list) and all(isinstance(x,str) and 1<=len(x)<=64 for x in s) and len(set(s))==len(s)):return False
        return True
    except Exception:return False
for row in fx["reports"]:
    if accepted(row["line"])!=row["accepted"]:bad.append(("report",row["id"]))
if bad:
    print("oracle disagrees:",bad);sys.exit(1)
print("oracle agrees: %d plans, %d reports"%(len(fx["plans"]),len(fx["reports"])))
