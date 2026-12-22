"""✅️ Independent Python oracle of the verified promotion: the measured time a candidate may take to load (the larger of the floor and the multiple of its predecessor's measured load time, stretched by the load per core of the host, never above the ceiling), the stretched time of one self-check command, which starts count as test operations, and when a promotion commits or rolls back (only when no entry is refused and, for a test operation, the suites ran and passed). Reads every number from the policy of the sealed store. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys,math
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","..","🔣️.json"),encoding="utf8"))
TARGET=os.path.join(HERE,"🔣️.json")
CHECK=POLICY["check"];OPS=POLICY["promotion"]["verify"]["operations"];LEADING=POLICY["leadingWords"]

def stretch(load,cores):
    if load is None or load<=0:return 10000
    permille=int(math.floor(load*1000+0.5))
    per_core=permille*10//max(1,cores)
    return min(CHECK["loadStretchMaximumBasisPoints"],max(10000,per_core))

def budget(baseline,load,cores):
    measured=0 if baseline is None else -(-baseline*CHECK["baselineMultiplierBasisPoints"]//10000)
    return min(CHECK["ceilingMilliseconds"],-(-max(CHECK["floorMilliseconds"],measured)*stretch(load,cores)//10000))

def command_budget(load,cores):
    return min(CHECK["ceilingMilliseconds"],-(-CHECK["commandMilliseconds"]*stretch(load,cores)//10000))

def verify_command(argv):
    words=[t for t in argv if not t.startswith("-")]
    first=next((t for t in words if t not in LEADING),None)
    return first is not None and first in OPS and words.index(first)<len(words)-1

def verdict(entries,required,ran,code):
    for refusal in ("blocked","unstable","lock-timeout","load-timeout"):
        if refusal in entries:return ("rollback",refusal)
    if required:
        if not ran or code is None:return ("rollback","tests-not-run")
        if code!=0:return ("rollback","tests-failed")
    return ("commit","green" if "staged" in entries else "nothing-staged")

REASONS=["green","nothing-staged","blocked","unstable","lock-timeout","load-timeout","commit-lock-missing","stage-missing","moved","group-failed","commit-failed","tests-failed","tests-not-run"]
ROLLBACK=["blocked","unstable","lock-timeout","load-timeout","commit-lock-missing","stage-missing","moved","group-failed","commit-failed","tests-failed","tests-not-run"]

def commit_failure(status):
    return "commit-lock-missing" if status=="no-lock" else "stage-missing" if status=="unstaged" else "moved" if status=="moved" else "commit-failed"

def rollback_key(reason):
    return "rolledBack"+"".join(w[:1].upper()+w[1:] for w in reason.split("-"))

def trees_equal(left,right):
    key=lambda rows:sorted(r[0]+"\0"+r[1] for r in rows)
    return len(left)==len(right) and key(left)==key(right)

def peer_changes(based,current,candidate):
    before,after,tested=dict(based),dict(current),dict(candidate)
    subsumed=outside=0;intersecting=[]
    for path in set(before)|set(after):
        if before.get(path)==after.get(path):continue
        if tested.get(path)==after.get(path):subsumed+=1
        elif path not in tested:outside+=1
        else:intersecting.append(path)
    return {"subsumed":subsumed,"outside":outside,"intersecting":sorted(intersecting)}

def moved_action(current,staged,equal,peer=None):
    if current is not None and current==staged:return "already"
    if current is not None and equal:return "restage"
    if current is not None and peer is not None and not peer["intersecting"]:return "rebase"
    return "refuse"

def moved_refusal(current,peer):
    return "not-comparable" if current is None else "unreadable" if peer is None else "intersects"

def build():
    budgets=[]
    for baseline in [None,0,1000,50000,100000,200000,400000,1000000]:
        for load in [None,0,0.4,1,2.5,8,13.7,40,200]:
            for cores in [1,4,8,16]:
                budgets.append({"baseline":baseline,"load":load,"cores":cores,"stretch":stretch(load,cores),"budget":budget(baseline,load,cores),"command":command_budget(load,cores)})
    argvs=[["repo","test-file","a.ts"],["test-file","a.ts"],["repo","test-rust","x::y"],["repo","--json","test-file","a.ts"],["repo","capacity","status"],["repo"],[],["repo","build","test-file","a.ts"],["repo","run","p:t"],["repo","help"],["repo","test","x"],["repo","test-file"],["repo","--json","test-file"],["test-rust"],["repo","test-file","--affected","a.ts"]]
    verify=[{"argv":a,"verify":verify_command(a)} for a in argvs]
    kinds=["staged","current","blocked","unstable","lock-timeout","load-timeout"]
    verdicts=[]
    for a in kinds:
        for b in kinds:
            for required in (False,True):
                for ran,code in ((False,None),(True,0),(True,1),(True,137)):
                    action,reason=verdict([a,b],required,ran,code)
                    verdicts.append({"entries":[a,b],"required":required,"ran":ran,"exitCode":code,"action":action,"reason":reason})
    failures=[{"status":x,"reason":commit_failure(x)} for x in ["no-lock","unstaged","moved","busy","blocked","staged","fresh","promoted"]]
    keys=[{"reason":r,"key":rollback_key(r)} for r in ROLLBACK]
    pairs=[([["a","1"],["b","2"]],[["b","2"],["a","1"]]),([["a","1"]],[["a","2"]]),([["a","1"]],[["a","1"],["b","2"]]),([],[]),([["a","1"],["a","1"]],[["a","1"],["a","1"]]),([["a","1"],["b","2"]],[["a","1"],["c","2"]])]
    trees=[{"left":l,"right":r,"equal":trees_equal(l,r)} for l,r in pairs]
    moved=[{"current":c,"staged":"s","treesEqual":e,"action":moved_action(c,"s",e)} for c in [None,"s","x"] for e in (False,True)]
    base=[["a","1"],["b","1"],["c","1"]]
    peers=[
     {"label":"peer changed a file the candidate already holds with its content","based":base,"current":[["a","2"],["b","1"],["c","1"]],"candidate":[["a","2"],["b","1"],["c","1"]]},
     {"label":"peer changed a file outside the tested tree","based":base+[["z","1"]],"current":base+[["z","2"]],"candidate":base},
     {"label":"peer added a file outside the tested tree","based":base,"current":base+[["n","1"]],"candidate":base},
     {"label":"peer changed a file the candidate holds with other content","based":base,"current":[["a","2"],["b","1"],["c","1"]],"candidate":base},
     {"label":"peer deleted a file the candidate holds","based":base,"current":[["a","1"],["b","1"]],"candidate":base},
     {"label":"peer deleted a file the candidate lacks too","based":base,"current":[["a","1"],["b","1"]],"candidate":[["a","1"],["b","1"]]},
     {"label":"peer changed nothing","based":base,"current":base,"candidate":[["a","9"]]},
     {"label":"mixed: one subsumed, one outside, one intersecting","based":base+[["z","1"]],"current":[["a","2"],["b","2"],["c","1"],["z","2"]],"candidate":[["a","2"],["b","3"],["c","1"]]},
    ]
    for row in peers:row["peer"]=peer_changes(row["based"],row["current"],row["candidate"])
    rebase=[{"current":"x","staged":"s","treesEqual":False,"peer":row["peer"],"action":moved_action("x","s",False,row["peer"]),"refusal":moved_refusal("x",row["peer"])} for row in peers]
    rebase+=[{"current":"x","staged":"s","treesEqual":False,"peer":None,"action":"refuse","refusal":"unreadable"},{"current":None,"staged":"s","treesEqual":False,"peer":None,"action":"refuse","refusal":"not-comparable"},{"current":"s","staged":"s","treesEqual":False,"peer":peer_changes(base,[["a","2"]],base),"action":"already","refusal":"intersects"}]
    return {"peers":peers,"rebase":rebase,"policy":{"check":CHECK,"operations":OPS,"leadingWords":LEADING},"budgets":budgets,"verify":verify,"verdicts":verdicts,"failures":failures,"keys":keys,"trees":trees,"moved":moved,"texts":ROLLBACK}

if __name__=="__main__":
    text=json.dumps(build(),ensure_ascii=False,indent=1)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
