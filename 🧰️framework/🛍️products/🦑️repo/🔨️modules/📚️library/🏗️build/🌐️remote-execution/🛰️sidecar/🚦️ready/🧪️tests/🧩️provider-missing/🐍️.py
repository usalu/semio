"""🐍️ Independent Python oracle of the missing-provider rules of the readiness loop: which failure lines of the stage tools name a package missing from the dependency store (and which package, range and declaring manifest), how often the same fault met the same digest, and when the loop stops with one typed refusal. Reads the limit from the schema. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=os.path.join(HERE,"..","..","🧬️schema","🔣️.json")
POLICY=json.load(open(SCHEMA))["definitions"]["Policy"]["const"]
TARGET=os.path.join(HERE,"🔣️.json")
MARKERS=[POLICY["providerMissingPattern"],POLICY["providerMissingPatternDe"],POLICY["providerMissingKey"]]
LIMIT=POLICY["providerRepeatLimit"]

EVIDENCE=[
 ("the line of g1-m12 (11/30 05:33), bare","tools",["Internal error: Original physical body, drain and cleanup settlement failed: Protected maintenance and accepted drainage failed: Producer reader and completed input validation failed: Required declared runtime provider missing; Original process admission closed - first failure: Required declared runtime provider missing"]),
 ("the line with the package named","tools",["Internal error: Producer reader and completed input validation failed: Required declared runtime provider missing {\"package\":\"@semio-tech/framework-filesystem\",\"range\":\"workspace:*\",\"from\":\"j/98bcd02f92e33a230c9a/w/0\"}"]),
 ("the line with the package and the declaring manifest","tools",["Internal error: Producer reader failed: Required declared runtime provider missing {\"package\":\"@semio-tech/print\",\"range\":\"workspace:*\",\"from\":\"j/4eab113fe6aca4aa0688\",\"manifest\":\"🧰️framework/🛍️products/📓️print/🧬️schema/💡️inferences/📦️packages/🟦️typescript/package.json\"}; Original process admission closed"]),
 ("the machine line of g1-m13 (12/19 03:52), the refusal key with its nested fault","tools",["Internal error: Original physical body, drain and cleanup settlement failed: Protected maintenance and accepted drainage failed: Producer reader and completed input validation failed: invalid caching.bootstrap.declared-runtime-provider-missing {\"fault\":\"{\\\"package\\\":\\\"@semio-tech/print\\\",\\\"range\\\":\\\"workspace:*\\\",\\\"from\\\":\\\"j/07c216e0176dc54f1c7e\\\",\\\"manifest\\\":\\\"♻️mit-bestand/package.json\\\"}\",\"package\":\"@semio-tech/print\",\"range\":\"workspace:*\",\"from\":\"j/07c216e0176dc54f1c7e\",\"manifest\":\"♻️mit-bestand/package.json\"}"]),
 ("another failure of tools","tools",["[tools:setup-refusal] {\"id\":\"rustup\",\"phase\":\"verify\",\"status\":\"differs\",\"pin\":\"1.29.0\",\"found\":\"1.29.2\",\"location\":\"/x\",\"primary\":null}","repository:command failed with exit code 1"]),
 ("the same text in another stage","dependencies",["Required declared runtime provider missing"]),
 ("no lines","tools",[]),
]
RERUN=[
 ("tools",True,True,False),("tools",True,True,True),("tools",True,False,False),("tools",False,True,False),("native",True,True,False),
]

def object_after(line,at):
    start=line.find("{",at)
    if start<0:return {}
    depth=0;quoted=False;escaped=False
    for index in range(start,len(line)):
        char=line[index]
        if quoted:
            if escaped:escaped=False
            elif char=="\\":escaped=True
            elif char=='"':quoted=False
            continue
        if char=='"':quoted=True
        elif char=="{":depth+=1
        elif char=="}":
            depth-=1
            if depth==0:
                try:row=json.loads(line[start:index+1])
                except ValueError:return {}
                return row if isinstance(row,dict) else {}
    return {}

def fault_of(stage,lines):
    if stage!="tools":return None
    for line in lines:
        found=[line.find(marker) for marker in MARKERS if marker in line]
        if not found:continue
        row=object_after(line,min(found))
        def text(key):
            value=row.get(key)
            return value if isinstance(value,str) and value else "-"
        return {"package":text("package"),"range":text("range"),"manifest":text("manifest")}
    return None

def repeats_of(before,digest,fault):
    if fault is None:return 0
    if before is not None and before["digest"]==digest and before["package"]==fault["package"] and before["manifest"]==fault["manifest"]:return before["repeats"]+1
    return 1

def record(digest,package,manifest,repeats):
    return {"digest":digest,"package":package,"range":"workspace:*","manifest":manifest,"repeats":repeats}

PRINT={"package":"@semio-tech/print","manifest":"a/package.json"}
SEQUENCE=[
 ("no fault","d1",None,None),
 ("a first fault","d1",None,PRINT),
 ("the same fault again","d1",record("d1","@semio-tech/print","a/package.json",1),PRINT),
 ("the same fault at the limit","d1",record("d1","@semio-tech/print","a/package.json",LIMIT-1),PRINT),
 ("the same fault past the limit","d1",record("d1","@semio-tech/print","a/package.json",LIMIT),PRINT),
 ("a changed digest starts again","d2",record("d1","@semio-tech/print","a/package.json",LIMIT),PRINT),
 ("another package starts again","d1",record("d1","@semio-tech/print","a/package.json",LIMIT),{"package":"@semio-tech/other","manifest":"a/package.json"}),
 ("another declaring manifest starts again","d1",record("d1","@semio-tech/print","a/package.json",LIMIT),{"package":"@semio-tech/print","manifest":"b/package.json"}),
 ("another failure leaves the record to the caller","d1",record("d1","@semio-tech/print","a/package.json",2),None),
]

def build():
    evidence=[]
    for name,stage,lines in EVIDENCE:
        fault=fault_of(stage,lines)
        evidence.append({"name":name,"stage":stage,"lines":lines,"lacking":fault is not None,"fault":fault})
    rerun=[{"stage":s,"lacking":l,"dependencies":d,"sent":n,"rerun":s=="tools" and l and d and not n} for s,l,d,n in RERUN]
    repeats=[]
    for name,digest,before,fault in SEQUENCE:
        full=None if fault is None else {"package":fault["package"],"manifest":fault["manifest"]}
        count=repeats_of(before,digest,full)
        repeats.append({"name":name,"digest":digest,"before":before,"fault":full,"repeats":count,"refused":count>=LIMIT})
    return {"version":1,"limit":LIMIT,"evidence":evidence,"rerun":rerun,"repeats":repeats}

if __name__=="__main__":
    text=json.dumps(build(),indent=1,ensure_ascii=False)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
