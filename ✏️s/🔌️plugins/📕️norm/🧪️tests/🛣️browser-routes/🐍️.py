"""🐍️ Independent Python and SQLite oracle for Norm browser route selection and evidence verdicts."""
import json,os,re,sqlite3,sys
here=os.path.dirname(os.path.abspath(__file__))
table=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
policy=json.load(open(os.path.join(here,"🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
IDS=["din4108","din16798","din18599","en1990","en1991","en1992","en1993","en1994","en1995","en1996","en1997","en1998","en1999","iso16757","vdi3805"]
bad=[]
if table["locales"]!=policy["locales"]:bad.append(("locales",table["locales"]))
if sorted(r["id"] for r in table["routes"])!=sorted(IDS):bad.append(("ids",[r["id"] for r in table["routes"]]))
for r in table["routes"]:
    if sorted(r["checks"])!=sorted(policy["checks"]):bad.append(("checks",r["id"]))
rows={r["id"]:r for r in table["routes"]}
db = sqlite3.connect(":memory:")
for case in table["routeSelections"]:
    selected = set(re.findall(r"[^,\s]+(?:\s+[^,\s]+)*", case["input"]))
    ids = db.execute(
        "SELECT value FROM json_each(?) WHERE value IN (SELECT value FROM json_each(?)) ORDER BY key",
        (json.dumps(list(rows)), json.dumps(sorted(selected))),
    )
    actual = [route for (route,) in ids]
    if not selected:
        actual = "empty"
    elif len(actual) != len(selected):
        actual = "unknown"
    if actual != case["expected"]:
        bad.append(("route selection", case["input"], actual))
db.close()
def untranslated(e,row,en):
    raw=[re.compile(p,re.I) for p in policy["rawKeyPatterns"]];shared=[re.compile(p,re.I) for p in policy["sharedPatterns"]];word=re.compile(policy["wordPattern"],re.I)
    other=set(en["texts"]) if e["locale"]!="en" and en is not None else set()
    return [x for x in e["texts"] if any(r.search(x) for r in raw) or (x in other and word.search(x) and not any(s.search(x) for s in shared) and x not in row["shared"] and x not in policy["sharedTexts"])]
def route_failed(e,row,en=None):
    f=[];p=e.get("picker");d=e.get("draw")
    if e["shell"].get("shellReady")!=row["id"] or "shellError" in e["shell"]:f.append("route-loads")
    if not d or not d["vertices"]>0:f.append("canvas-draws")
    if not p or p["initial"]=="" or p["selected"]==p["initial"] or p["restored"]!=p["initial"] or not d or p["draws"]["selected"]==d["revision"] or p["draws"]["restored"]==p["draws"]["selected"]:f.append("picker-roundtrip")
    receipts=e["exampleReceipts"]
    if len(receipts)!=policy["receiptsPerPicker"] or any(seq<=0 for seq in receipts) or any(left>=right for left,right in zip(receipts,receipts[1:])):f.append("example-receipts")
    if e["faults"] or e["failedRequests"] or "error" in e:f.append("zero-faults")
    if e["pane"]["errors"]>0 or not e["pane"]["overviewButton"] or e["pane"]["windows"]<row["minimumWindows"]:f.append("pane")
    if e["lang"]!=e["locale"] or e["unnamed"]!=0 or untranslated(e,row,en):f.append("locale")
    return sorted(f)
for v in table["verdicts"]:
    got=route_failed(v["evidence"],rows[v["evidence"]["id"]],v.get("english"))
    if got!=sorted(v["failed"]):bad.append(("verdict",v["id"],got))
rem=table["remedy"]
def remedy_failed(e):
    revs=e["revisions"]
    ok=(e["before"]["percent"]>rem["limitPercent"] and re.search(rem["failPattern"],e["before"]["status"]) and e["after"]["percent"]<=rem["limitPercent"] and re.search(rem["passPattern"],e["after"]["status"])
        and e["undo"]["percent"]==e["before"]["percent"] and re.search(rem["failPattern"],e["undo"]["status"]) and len(revs)>=4 and all(revs[i]!=revs[i-1] for i in range(1,len(revs)))
        and all(e["actions"].get(a)=="applied" for a in rem["actions"]) and not e["faults"] and not e["failedRequests"] and "error" not in e)
    return [] if ok else [policy["remedyCheck"]]
for v in table["remedyVerdicts"]:
    got=remedy_failed(v["evidence"])
    if got!=v["failed"]:bad.append(("remedy",v["id"],got))
for b in bad:print("MISMATCH",b)
print(len(table["routes"]),"routes;",len(table["verdicts"]),"verdicts;",len(table["remedyVerdicts"]),"remedy verdicts;",len(bad),"mismatches")
sys.exit(1 if bad else 0)
