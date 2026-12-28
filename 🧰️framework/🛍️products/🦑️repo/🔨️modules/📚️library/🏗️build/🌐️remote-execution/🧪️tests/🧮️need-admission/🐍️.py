"""🪅️ Independent Python oracle of the need admission: whether a machine takes one gate action of a declared need (the typecheck gate or one test file of a land gate; a compile unit keeps the ledger admission) beside its own work, judged by the memory physically free above the floor (critical pressure and swapping refuse, a warden holding for a hard trigger refuses, raised pressure needs a margin above 1024 MB, a warden above calm needs its guard line after the action, background work that may pause is counted as a yield), over the worker states of 11/29 14:50 to 14:55 (the real rows of the 16 GB Macs) and every action class. Reads the numbers from the schema. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=os.path.join(HERE,"..","..","🌡️load","🧮️need","🧬️schema","🔣️.json")
RULES=json.load(open(SCHEMA))["definitions"]["Policy"]["const"]
TARGET=os.path.join(HERE,"🔣️.json")
KINDS=RULES["yield"]["kinds"]

def floor_of(total):
    return min(total,max(1536,min(4096,total*1250//10000)))

def need_of(klass,declared=None):
    bounds=RULES["declared"]
    if isinstance(declared,int) and not isinstance(declared,bool) and bounds["minimumMegabytes"]<=declared<=bounds["maximumMegabytes"]:return declared
    return RULES["classes"][klass]["megabytes"]

def decide(klass,state,declared=None):
    need=need_of(klass,declared)
    total,avail,pressure,swap,warden,background=state["total"],state["available"],state["pressure"],state.get("swapOut"),state.get("warden"),state.get("background",[])
    ungrown=state.get("ungrown",0);floor=floor_of(total);room=avail-floor-ungrown
    facts={"need":need,"room":room,"usable":room-need,"paused":0}
    if pressure=="critical":return {"verdict":"refuse","reason":"pressure-critical","facts":facts}
    if swap is not None and swap*10000>=total*RULES["swapActiveBasisPointsPerSecond"]:return {"verdict":"refuse","reason":"swap-activity","facts":facts}
    held=warden is not None and warden["level"]!="calm"
    if held and (warden["trigger"] is None or warden["trigger"] in RULES["wardenHardTriggers"]):return {"verdict":"refuse","reason":"warden","facts":facts}
    paused=0
    if room<need:
        rows=sorted([row for row in background if row["kind"] in KINDS],key=lambda row:(-row["megabytes"],row["kind"]))
        missing=need-room;freed=0;used=[]
        for row in rows:
            if freed>=missing:break
            used.append(row);freed+=row["megabytes"]*RULES["yield"]["shareBasisPoints"]//10000
        if freed<missing:
            potential=sum(row["megabytes"]*RULES["yield"]["shareBasisPoints"]//10000 for row in rows)
            return {"verdict":"refuse","reason":"memory","facts":{**facts,"paused":potential}}
        paused=freed
    facts={"need":need,"room":room,"usable":room+paused-need,"paused":paused}
    if pressure=="warn" and need>RULES["warnMaximumMegabytes"] and facts["usable"]<RULES["warnMarginMegabytes"]:return {"verdict":"refuse","reason":"pressure-warn","facts":facts}
    if held and ((warden["level"]=="danger" and need>RULES["dangerSmallMaximumMegabytes"]) or avail-ungrown+paused-need<warden["guardMegabytes"]):return {"verdict":"refuse","reason":"warden","facts":facts}
    return {"verdict":"yield" if paused>0 else "admit","facts":facts}

def w(level,trigger,guard=1638):return {"level":level,"trigger":trigger,"guardMegabytes":guard}
def b(**kinds):return [{"kind":k.replace("_","-"),"megabytes":v} for k,v in kinds.items()]
STATES=[
 ("g1-m01 11/29 14:50 danger compressed warn",{"total":16384,"available":3435,"pressure":"warn","swapOut":0,"warden":w("danger","compressed"),"background":b(pool_child=1332,stage=3540,local_unit=318)}),
 ("g1-m01 11/29 14:55 calm",{"total":16384,"available":5533,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(pool_child=400,local_unit=300)}),
 ("g1-m02 11/29 14:50 danger swap-free warn",{"total":16384,"available":3951,"pressure":"warn","swapOut":1.5,"warden":w("danger","swap-free"),"background":b(slice_worker=3912,stage=3452,local_unit=2726)}),
 ("g1-m03 11/29 14:55 guard swap-free",{"total":16384,"available":5777,"pressure":"normal","swapOut":0,"warden":w("guard","swap-free"),"background":b(vitest_worker=617,browser=235)}),
 ("g1-m07 11/29 14:50 danger compressed warn swapping",{"total":16384,"available":3326,"pressure":"warn","swapOut":7.67,"warden":w("danger","compressed"),"background":b(slice_worker=8484,cargo=620)}),
 ("g1-m07 11/29 14:55 calm",{"total":16384,"available":4627,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(local_unit=84)}),
 ("g1-m10 11/29 14:55 calm",{"total":16384,"available":5381,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(pool_child=176)}),
 ("g1-m11 11/29 14:55 danger swap-free",{"total":16384,"available":4578,"pressure":"normal","swapOut":0,"warden":w("danger","swap-free"),"background":b(pool_child=678,browser=1846)}),
 ("g1-m12 11/29 14:50 guard swap-free",{"total":16384,"available":4734,"pressure":"normal","swapOut":0,"warden":w("guard","swap-free"),"background":[]}),
 ("g1-m12 11/29 14:55 guard compressed",{"total":16384,"available":4204,"pressure":"normal","swapOut":0,"warden":w("guard","compressed"),"background":[]}),
 ("g1-m13 11/29 14:55 guard swap-free",{"total":16384,"available":5245,"pressure":"normal","swapOut":0,"warden":w("guard","swap-free"),"background":b(local_unit=1754)}),
 ("g1-m14 11/29 14:55 calm slice worker",{"total":16384,"available":5548,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(slice_worker=3286,pool_child=165)}),
 ("g1-m15 11/29 14:55 calm slice worker",{"total":16384,"available":5578,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(slice_worker=3198,pool_child=181)}),
 ("g1-m16 11/29 14:50 critical swap-used",{"total":16384,"available":836,"pressure":"critical","swapOut":34.14,"warden":w("danger","swap-used"),"background":b(foreign_git_read=841)}),
 ("g1-m04 11/29 14:55 guard grant 15848 MB",{"total":15848,"available":6164,"pressure":"normal","swapOut":0,"warden":w("guard","grant",1584),"background":b(local_unit=413)}),
 ("g1-m02 01:58 11/29 danger available (H198)",{"total":16384,"available":1400,"pressure":"warn","swapOut":0,"warden":w("danger","available"),"background":b(slice_worker=3500,local_unit=3600)}),
 ("two units admitted a second apart: the first has not grown (ungrown 2048)",{"total":16384,"available":6000,"pressure":"normal","swapOut":0,"warden":None,"ungrown":2048,"background":[]}),
 ("no warden calm normal 6000",{"total":16384,"available":6000,"pressure":"normal","swapOut":None,"warden":None,"background":[]}),
 ("no warden warn 5200 swapping hard",{"total":16384,"available":5200,"pressure":"warn","swapOut":20.0,"warden":None,"background":[]}),
 ("no warden warn 5800 margin",{"total":16384,"available":5800,"pressure":"warn","swapOut":0,"warden":None,"background":[]}),
 ("yield slice worker frees room",{"total":16384,"available":3400,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(slice_worker=3500,stage=3000)}),
 ("yield not enough unpausable work",{"total":16384,"available":3000,"pressure":"normal","swapOut":0,"warden":w("calm",None),"background":b(browser=3000,cargo=2000)}),
 ("guard line after action",{"total":16384,"available":3700,"pressure":"normal","swapOut":0,"warden":w("guard","pressure-free",4000),"background":[]}),
]
CLASSES=["typecheck","test-file"]
DECLARED=[("test-file",900),("test-file",1400),("test-file",3187),("test-file",4600),("test-file",511),("test-file",9000),("test-file",1400.5),("typecheck",2000)]
DECLARED_STATES=("g1-m01 11/29 14:55 calm","g1-m12 11/29 14:55 guard compressed","g1-m07 11/29 14:55 calm","g1-m03 11/29 14:55 guard swap-free","yield slice worker frees room")
PLATFORMS=[
 ([{"name":"semio-need-class","value":"typecheck"}],"typecheck"),
 ([{"name":"OSFamily","value":"macos"},{"name":"semio-need-class","value":"test-file"},{"name":"semio-peak-mb","value":"2304"}],"test-file"),
 ([{"name":"semio-peak-mb","value":"3600"}],None),
 ([{"name":"semio-need-class","value":"other"}],None),
 ([{"name":"semio-need-class","value":"constructor"}],None),
 ([],None),
]
MOMENTARY=["memory","pressure-warn","pressure-critical","swap-activity","swap","load"]
NOT_MOMENTARY=["not-ready","disk","draining","input-differs","replica-behind","implementation-behind","queue-order","slots","warden-cancelled"]

def build():
    cases=[]
    for name,state in STATES:
        for klass in CLASSES:
            cases.append({"name":f"{name} / {klass}","class":klass,"state":state,"expected":decide(klass,state)})
    chosen=[(name,state) for name,state in STATES if name in DECLARED_STATES]
    for name,state in chosen:
        for klass,declared in DECLARED:
            cases.append({"name":f"{name} / {klass} declaring {declared}","class":klass,"declared":declared,"state":state,"expected":decide(klass,state,declared)})
    platforms=[{"platform":platform,"class":klass} for platform,klass in PLATFORMS]
    momentary=[{"reason":reason,"momentary":True} for reason in MOMENTARY]+[{"reason":reason,"momentary":False} for reason in NOT_MOMENTARY]
    return {"rules":RULES,"floorBasisPoints":1250,"cases":cases,"platforms":platforms,"momentary":momentary}

if __name__=="__main__":
    text=json.dumps(build(),indent=1,ensure_ascii=False)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
