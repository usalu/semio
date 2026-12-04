"""🧪️ Compare supervised fallback verdicts with SQLite and neutral cases."""
import json,runpy,sqlite3
from pathlib import Path
p=Path(__file__).parent
a=runpy.run_path(str(p/"watch-hub-live-fallback.py"))
cases=json.loads((p/"hub-live-fallback-cases.json").read_text())
db=sqlite3.connect(":memory:")
for row in cases["decision"]:
    values=[row[k] for k in ("live","code","planning","executed")]
    oracle=db.execute("select case when ?1 or ?2 is null then 'wait' when ?2=0 and ?4 then 'complete' when ?2 between 1 and 123 and ?3 and not ?4 then 'retry' else 'refuse' end",values).fetchone()[0]
    assert a["retry_decision"](*values)==oracle==row["expected"],row
for row in cases["verdict"]:
    result={"version":1,"status":row["status"],"counts":{"passed":1,"failed":0,"skipped":0,"notRun":0},"files":[{"file":a["FILE"],"mode":"suite","table":"hub-cad-acceptance","suite":"authenticated-cad","status":row["rowStatus"],"pass":row["pass"],"fail":row["fail"]}]}
    output=(a["MARKER"]+"\n")*row["marker"]
    oracle=db.execute("select ?1=0 and ?2='passed' and ?3='passed' and ?4>0 and ?5=0 and ?6=1",[row[k] for k in ("exit","status","rowStatus","pass","fail","marker")]).fetchone()[0]
    assert a["valid_verdict"](row["exit"],result,output)==bool(oracle)==row["expected"],row
    if row["expected"]:
        for change in ({"shared":True},{"unverified":[{}]},{"ranOn":"remote"},{"file":"wrong"},{"table":"wrong"},{"suite":"wrong"}):
            modified=json.loads(json.dumps(result));modified["files"][0].update(change);assert not a["valid_verdict"](0,modified,output),change
print("Live fallback decision and verdict cases agree with SQLite")

ready={"host":{"atMs":10000},"warden":{"atMs":10000,"mode":"enforce","hold":False,"pid":100},"evaluation":{"headroomMegabytes":100},"grants":[],"waiters":[]}
a["admission_clear"].__globals__["RUNNER"]["CONFIRMED_ALIVE"]=lambda pid:pid==100
assert a["admission_clear"](ready,10001)
for path,value in [("stale",True),("hold",True),("hub",True),("suite",True)]:
    bad=json.loads(json.dumps(ready))
    if path=="stale":bad["host"]["atMs"]=0
    elif path=="hold":bad["warden"]["hold"]=True
    elif path=="unknown":bad["waiters"]=[{}]
    elif path=="hub":bad["grants"]=[{"label":"os-hub-ts:two-client-e2e"}]
    else:bad["waiters"]=[{"label":"test-file authenticated-cad"}]
    assert not a["admission_clear"](bad,20000),path
print("Fresh admission and duplicate-owner refusals passed")

start="Starting "+a["PHASE"]+": "+json.dumps(a["ORIGINAL"],ensure_ascii=False)
history=start+"\nhub-authenticated exit 1\n"
graph="Host graph service unavailable (lost)"
assert a["owner_terminal_decision"](history,graph+"\n")=="retry"
assert a["owner_terminal_decision"](history,graph+"\nError: unrelated terminal\n")=="refuse"
assert a["owner_terminal_decision"](history,graph+"\n RUN v1.0\n")=="refuse"
assert a["owner_terminal_decision"](history,graph,"unexpected stdout")=="refuse"
for broken in (history+"hub-authenticated exit 1\n",history+start+"\n","hub-authenticated exit 1\n"):
    try:a["owner_terminal_decision"](broken,graph)
    except ValueError:pass
    else:raise AssertionError("ambiguous owner terminal admitted")
for clear in (False,True):
    for expired in (False,True):
        for live in (False,True):
            for decision in ("retry","refuse"):
                expected=db.execute("select case when ?1 or ?2 or ?3<>?4 then ?5 when ?6 then ?7 else ?8 end",(expired,live,decision,"retry","refuse",clear,"ready","wait")).fetchone()[0]
                assert a["admission_decision"](clear,expired,live,decision)==expected
print("Terminal ordering, ambiguity and transient-admission cases passed")

unlabelled=json.loads(json.dumps(ready));unlabelled["waiters"]=[{"pid":44}]
assert a["admission_clear"](unlabelled,10001)
print("Unlabelled unrelated capacity waiters remain admissible")

named=json.loads(json.dumps(ready));named["waiters"]=[{"label":"os-hub-ts:test-authenticated-cad"}]
assert not a["admission_clear"](named,10001)

for row in json.loads((p/"hub-live-stale-cases.json").read_text())["cases"]:
    sample=start+"\nhub-authenticated exit "+str(row["code"])+"\n"
    assert (a["owner_terminal_decision"](sample,"\n".join(row["lines"]))=="retry")==row["accept"],row["id"]
print("Typed terminal publication-stale cases passed")

prefix=" NX   stale build.graph.publication-source-stale "
for row in json.loads((p/"hub-live-stale-cases.json").read_text())["cases"]:
    line=row["lines"][0];payload=line[len(prefix):]
    valid=db.execute("select case when json_valid(?1) then length(json_extract(?1,?2))=64 and json_extract(?1,?2) not glob ?3 and json_type(?1,?4)=?5 and json_extract(?1,?4) between 1 and 9007199254740991 and json_type(?1,?6)=?7 else 0 end",(payload,"$.manifest","*[^0-9a-f]*","$.count","integer","$.files","text")).fetchone()[0]
    expected=bool(valid and row["code"] in (75,79))
    assert a["final_publication_stale"](line+"\nStale graph publication source manifest; restart required",row["code"])==expected,row["id"]
print("Typed stale JSON facts agree with SQLite JSON")
