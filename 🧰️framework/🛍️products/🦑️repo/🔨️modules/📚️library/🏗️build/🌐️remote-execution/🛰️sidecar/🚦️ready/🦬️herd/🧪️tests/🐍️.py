"""🐍️ Independent Python oracle of the fleet single-flight of a readiness stage: for scenarios of 1 to 16 workers (one builder already running, nobody running, a failed or silent builder, ready peers, other digests, other stages, stale records, patience spent) it names who builds and who waits. Reads the policy from the schema. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import hashlib,json,os,sys
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=os.path.join(HERE,"..","🧬️schema","🔣️.json")
TARGET=os.path.join(HERE,"🔣️.json")
NOW=1_800_000_000_000
ORIGINS=["g1-m%02d"%n for n in range(1,17)]

def policy():return json.load(open(SCHEMA,encoding="utf8"))["definitions"]["Policy"]["const"]

def rank(digest,origin,rules):
    return int(hashlib.sha256((digest+"\n"+origin).encode()).hexdigest()[:rules["rankHexDigits"]],16)

def verdict(case,rules):
    if case["stage"] not in rules["stages"]:return ["go","not-herded",None]
    if case["waitedMilliseconds"]>=rules["patienceMilliseconds"]:return ["go","patience",None]
    live=[p for p in case["peers"] if p["origin"]!=case["origin"] and p["digest"]==case["digest"] and case["nowMs"]-p["updatedMs"]<=rules["freshMilliseconds"]]
    if any(p["ready"] for p in live):return ["go","published",None]
    key=lambda o:(rank(case["digest"],o,rules),o)
    building=sorted(p["origin"] for p in live if p["state"]=="running" and p["stage"]==case["stage"])
    building.sort(key=key)
    if building:return ["wait","building",building[0]]
    able=[p["origin"] for p in live if p["stage"]==case["stage"] and p["state"] in rules["candidateStates"] and p["refusal"] in (None,"fleet-building")]
    candidates=sorted([case["origin"]]+able,key=key)
    return ["go","leader",case["origin"]] if candidates[0]==case["origin"] else ["wait","follower",candidates[0]]

def peer(origin,state="waiting",stage="workspace",ready=False,refusal=None,digest="d1",age=1000):
    return {"origin":origin,"digest":digest,"state":state,"ready":ready,"stage":stage,"refusal":refusal,"updatedMs":NOW-age}

def build():
    rules=policy();cases=[]
    def add(name,origin,peers,stage="workspace",digest="d1",waited=0):
        case={"name":name,"stage":stage,"digest":digest,"origin":origin,"peers":peers,"nowMs":NOW,"waitedMilliseconds":waited}
        case["expected"]=verdict(case,rules);cases.append(case)
    everyone=lambda **kw:[peer(o,**kw) for o in ORIGINS]
    for digest in ["d1","d2","d3"]:
        for origin in ORIGINS:
            add("all-waiting-%s-%s"%(digest,origin),origin,[p for p in everyone(digest=digest) if p["origin"]!=origin],digest=digest)
    for origin in ORIGINS[:4]:
        add("one-builds-"+origin,origin,[peer("g1-m09","running")]+[peer(o) for o in ORIGINS if o not in (origin,"g1-m09")])
    add("two-build-lowest-rank-named","g1-m01",[peer("g1-m05","running"),peer("g1-m06","running")])
    add("builder-failed-backoff","g1-m02",[peer("g1-m01","backoff",refusal="stage-failed")]+[peer(o) for o in ORIGINS[2:]])
    add("builder-silent","g1-m02",[peer("g1-m01","running",age=rules["freshMilliseconds"]+1)]+[peer(o) for o in ORIGINS[2:6]])
    add("builder-fresh-edge","g1-m02",[peer("g1-m01","running",age=rules["freshMilliseconds"])])
    add("peer-ready-publishes","g1-m02",[peer("g1-m01","ready",stage=None,ready=True),peer("g1-m03","running")])
    add("peer-ready-stale-no","g1-m02",[peer("g1-m01","ready",stage=None,ready=True,age=rules["freshMilliseconds"]+1)])
    add("peer-ready-other-digest","g1-m02",[peer("g1-m01","ready",stage=None,ready=True,digest="d9")])
    add("candidate-low-memory-excluded","g1-m02",[peer("g1-m01","waiting",refusal="memory-low")])
    add("candidate-waiting-on-herd-counts","g1-m02",[peer("g1-m01","waiting",refusal="fleet-building")])
    add("peer-at-earlier-stage","g1-m02",[peer("g1-m01","running",stage="dependencies")])
    add("peer-other-digest-building","g1-m02",[peer("g1-m01","running",digest="d9")])
    add("not-herded-stage","g1-m02",[peer("g1-m01","running",stage="tools")],stage="tools")
    add("patience-spent","g1-m02",[peer("g1-m01","running")],waited=rules["patienceMilliseconds"])
    add("patience-almost","g1-m02",[peer("g1-m01","running")],waited=rules["patienceMilliseconds"]-1)
    add("alone","g1-m02",[])
    add("observing-peer-is-candidate","g1-m02",[peer("g1-m01","observing")])
    add("backoff-peer-not-candidate","g1-m02",[peer("g1-m01","backoff")])
    return {"policy":rules,"cases":cases}

def main():
    text=json.dumps(build(),indent=1,ensure_ascii=False)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
    print("vectors current")

main()
