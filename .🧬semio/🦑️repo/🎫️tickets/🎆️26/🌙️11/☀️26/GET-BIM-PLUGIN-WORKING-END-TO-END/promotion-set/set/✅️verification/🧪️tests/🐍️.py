"""✅️ Independent Python oracle of the verified promotion: the measured time a candidate may take to load (the larger of the floor and the multiple of its predecessor's measured load time, stretched by the load per core of the host, never above the ceiling), the stretched time of one self-check command, which starts count as test operations, and when a promotion commits or rolls back (only when no entry is refused and, for a test operation, the suites ran and passed). Reads every number from the policy of the sealed store. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys,math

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
    return first is not None and first in OPS

def verdict(entries,required,ran,code):
    for refusal in ("blocked","unstable","lock-timeout"):
        if refusal in entries:return ("rollback",refusal)
    if required:
        if not ran or code is None:return ("rollback","tests-not-run")
        if code!=0:return ("rollback","tests-failed")
    return ("commit","green" if "staged" in entries else "nothing-staged")

REASONS=["green","nothing-staged","blocked","unstable","lock-timeout","commit-lock-missing","moved","group-failed","commit-failed","tests-failed","tests-not-run"]
ROLLBACK=["blocked","unstable","lock-timeout","commit-lock-missing","moved","group-failed","commit-failed","tests-failed","tests-not-run"]

def commit_failure(status):
    return "commit-lock-missing" if status=="no-lock" else "moved" if status=="moved" else "commit-failed"

def rollback_key(reason):
    return "rolledBack"+"".join(w[:1].upper()+w[1:] for w in reason.split("-"))

def trees_equal(left,right):
    key=lambda rows:sorted(r[0]+"\0"+r[1] for r in rows)
    return len(left)==len(right) and key(left)==key(right)

def coherent(left,right):
    def matches(a,b):
        rows={r[0]:json.dumps(r[1:]) for r in a}
        return all(r[0] not in rows or rows[r[0]]==json.dumps(r[1:]) for r in b)
    pair=lambda rows:[[r[0],r[1]] for r in rows]
    if not matches(pair(left["files"]),pair(right["files"])) or not matches(left["directories"],right["directories"]) or not matches(left["listings"],right["listings"]):return False
    present=lambda t:{r[0] for r in t["files"]+t["directories"]+t["listings"]}
    a,b=present(left),present(right)
    return all(p not in b for p in left["absent"]) and all(p not in a for p in right["absent"])

def conflicting(rows):
    door=rows[0]["tree"] if rows else None
    if door is None:return []
    return [r["entry"] for r in rows[1:] if r["tree"] is not None and not coherent(door,r["tree"])]

def moved_action(current,staged,equal):
    if current is not None and current==staged:return "already"
    if current is not None and equal:return "restage"
    return "refuse"

def build():
    budgets=[]
    for baseline in [None,0,1000,50000,100000,200000,400000,1000000]:
        for load in [None,0,0.4,1,2.5,8,13.7,40,200]:
            for cores in [1,4,8,16]:
                budgets.append({"baseline":baseline,"load":load,"cores":cores,"stretch":stretch(load,cores),"budget":budget(baseline,load,cores),"command":command_budget(load,cores)})
    argvs=[["repo","test-file","a.ts"],["test-file","a.ts"],["repo","test-rust","x::y"],["repo","--json","test-file","a.ts"],["repo","capacity","status"],["repo"],[],["repo","build","test-file","a.ts"],["repo","run","p:t"],["repo","help"],["repo","test","x"]]
    verify=[{"argv":a,"verify":verify_command(a)} for a in argvs]
    kinds=["staged","current","blocked","unstable","lock-timeout"]
    verdicts=[]
    for a in kinds:
        for b in kinds:
            for required in (False,True):
                for ran,code in ((False,None),(True,0),(True,1),(True,137)):
                    action,reason=verdict([a,b],required,ran,code)
                    verdicts.append({"entries":[a,b],"required":required,"ran":ran,"exitCode":code,"action":action,"reason":reason})
    failures=[{"status":x,"reason":commit_failure(x)} for x in ["no-lock","moved","busy","blocked","staged","fresh","promoted"]]
    keys=[{"reason":r,"key":rollback_key(r)} for r in ROLLBACK]
    pairs=[([["a","1"],["b","2"]],[["b","2"],["a","1"]]),([["a","1"]],[["a","2"]]),([["a","1"]],[["a","1"],["b","2"]]),([],[]),([["a","1"],["a","1"]],[["a","1"],["a","1"]]),([["a","1"],["b","2"]],[["a","1"],["c","2"]])]
    trees=[{"left":l,"right":r,"equal":trees_equal(l,r)} for l,r in pairs]
    moved=[{"current":c,"staged":"s","treesEqual":e,"action":moved_action(c,"s",e)} for c in [None,"s","x"] for e in (False,True)]
    tree=lambda files,directories=(),listings=(),absent=():{"files":[list(f) for f in files],"directories":[list(d) for d in directories],"listings":[list(l) for l in listings],"absent":list(absent)}
    door=tree([("a","1","s1"),("b","2","s1")],[("d","dev","7")],[("d","L1")],["gone"])
    kernels={
     "same":tree([("a","1","s1"),("b","2","s1")],[("d","dev","7")],[("d","L1")],["gone"]),
     "touched":tree([("a","1","s9"),("b","2","s9")],[("d","dev","7")],[("d","L1")],["gone"]),
     "changed":tree([("a","9","s2")]),
     "listing":tree([("a","1","s1")],[],[("d","L2")]),
     "directory":tree([],[("d","dev","8")]),
     "created":tree([("gone","5","s1")]),
     "disjoint":tree([("z","3","s1")],[("q","dev","1")],[("q","L9")],["other"]),
     "none":None,
    }
    cases=[{"rows":[{"entry":"door","tree":door}]+[{"entry":k,"tree":t} for k,t in kernels.items()]}]
    cases.append({"rows":[{"entry":"door","tree":None},{"entry":"k","tree":kernels["changed"]}]})
    cases.append({"rows":[]})
    cases.append({"rows":[{"entry":"door","tree":door},{"entry":"a","tree":kernels["same"]},{"entry":"b","tree":kernels["touched"]}]})
    conflicts=[{"rows":c["rows"],"conflicting":conflicting(c["rows"])} for c in cases]
    return {"policy":{"check":CHECK,"operations":OPS,"leadingWords":LEADING},"budgets":budgets,"verify":verify,"verdicts":verdicts,"failures":failures,"keys":keys,"trees":trees,"moved":moved,"conflicts":conflicts,"texts":ROLLBACK}

if __name__=="__main__":
    text=json.dumps(build(),ensure_ascii=False,indent=1)+"\n"
    if "--check" in sys.argv:
        if open(TARGET,encoding="utf8").read()!=text:sys.exit("stale vectors: run python3 🐍️.py")
    else:open(TARGET,"w",encoding="utf8").write(text)
