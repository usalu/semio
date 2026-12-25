"""✋️ Independent Python oracle of the over-grant stop: a running task is stopped after `strikes` samples in a row in which it holds more than its grant with the tolerance while the machine is under its floor or under critical pressure. Reads the numbers from the schema of the need rule. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import importlib.util,json,pathlib,sys

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=pathlib.Path(__file__).resolve().parent
RULES=json.loads((HERE/".."/".."/"🌡️load"/"🧮️need"/"🧬️schema"/"🔣️.json").read_text())["definitions"]["OverGrant"]["const"]
GRANT,FLOOR=3072,3276
CALM=(2000,6000,"normal")
EATING=(4000,2000,"normal")
RUNS={
    "within the grant on a short machine":[(3000,1500,"normal")]*5,
    "inside the tolerance":[(3379,1500,"normal")]*5,
    "above the grant on a roomy machine":[(9000,9000,"normal")]*5,
    "above the grant, the floor eaten":[EATING]*5,
    "above the grant under critical pressure":[(4000,5000,"critical")]*4,
    "one calm sample starts over":[EATING,EATING,CALM,EATING,EATING,EATING],
}

def decide(used,available,pressure,strikes):
    over=used*10000>GRANT*RULES["toleranceBasisPoints"]
    short=available<FLOOR or pressure=="critical"
    strikes=strikes+1 if over and short else 0
    return strikes,strikes>=RULES["strikes"]

def build():
    rows=[]
    for name,samples in RUNS.items():
        strikes,stopped=0,None
        for index,(used,available,pressure) in enumerate(samples):
            strikes,stop=decide(used,available,pressure,strikes)
            if stop:
                stopped=index
                break
        rows.append({"name":name,"samples":[{"usedMegabytes":u,"availableMegabytes":a,"pressure":p} for u,a,p in samples],"stoppedAt":stopped})
    return {"grantMegabytes":GRANT,"floorMegabytes":FLOOR,"runs":rows}

if __name__=="__main__":
    try:
        fixtures.expect_fixture(str(HERE/"🔣️.json"),json.dumps(build(),ensure_ascii=False,indent=1)+"\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
