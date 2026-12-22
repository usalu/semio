"""🎟️ Independent Python oracle of the fleet lease: the megabytes the grant of one fleet job books on the machine that runs it (the need of its gate class, a test file by its declared budget when within bounds, else the declared peak of any other action, else the build kind of the host policy), the label the grant carries in the ledger and the refusal reason the worker reports for a reason of the host capacity gate. Reads the numbers from the schema of the need rule. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import json,os,sys
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=os.path.dirname(os.path.abspath(__file__))
RULES=json.load(open(os.path.join(HERE,"..","..","🌡️load","🧮️need","🧬️schema","🔣️.json")))["definitions"]["Policy"]["const"]
TARGET=os.path.join(HERE,"🔣️.json")
BUILD=2048
MEMORY=["fits","reduced","override","shrunk","never","starved","lent","session-cap"]
PASSED=["load","pressure-warn","pressure-critical","queue-order","slots","disk","not-ready","draining","memory"]

def within(value):
    bounds=RULES["declared"]
    return value is not None and bounds["minimumMegabytes"]<=value<=bounds["maximumMegabytes"]

def need_of(klass,declared,learned):
    if within(declared):return declared
    if within(learned):return learned
    return RULES["classes"][klass]["megabytes"]

def megabytes(klass,declared,learned):
    if klass is not None:return need_of(klass,declared,learned)
    return declared if declared>0 else BUILD

def build():
    cases=[]
    for klass in [None]+sorted(RULES["classes"]):
        for declared in [0,1,RULES["declared"]["minimumMegabytes"],700,RULES["declared"]["maximumMegabytes"],RULES["declared"]["maximumMegabytes"]+1,3000]:
            for learned in [None,900,1,RULES["declared"]["maximumMegabytes"]+1]:
                cases.append({"class":klass,"declared":declared,"learned":learned,"megabytes":megabytes(klass,declared,learned),"label":"fleet:"+(klass or "action")})
    refusals=[{"reason":r,"refusal":"memory"} for r in MEMORY]+[{"reason":r,"refusal":r} for r in PASSED]
    admissions=[]
    for klass in sorted(RULES["classes"]):
        default=RULES["classes"][klass]["megabytes"]
        for learned in [None,700]:
            for room in [700,1500,default]:
                need=megabytes(klass,0,learned)
                admissions.append({"class":klass,"learned":learned,"room":room,"need":need,"verdict":"admit" if room>=need else "refuse"})
    return {"buildMegabytes":BUILD,"cases":cases,"refusals":refusals,"admissions":admissions}

if __name__=="__main__":
    text=json.dumps(build(),ensure_ascii=False,indent=1)+"\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
