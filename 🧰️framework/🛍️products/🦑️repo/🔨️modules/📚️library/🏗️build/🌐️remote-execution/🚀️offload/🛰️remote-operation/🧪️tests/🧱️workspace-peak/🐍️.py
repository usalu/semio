"""🧱️ Independent Python oracle of the memory a workspace operation asks a worker for: unmeasured, the declared megabytes; measured, the peak times the margin of the checkout tests, at least the minimum of the operation and at most their maximum. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import importlib.util,json,math,pathlib,sys

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=pathlib.Path(__file__).resolve().parent
RULE=json.loads((HERE/".."/".."/"🧬️schema"/"🔣️.json").read_text())["policy"]["workspaceMeasured"]["cargo check"]
MEASURED=json.loads((HERE/".."/".."/".."/"🔬️checkout-test"/"🧬️schema"/"🔣️.json").read_text())["policy"]["measured"]

def need(learned):
    if learned is None or learned<=0:return RULE["unmeasuredMegabytes"]
    bounded=min(MEASURED["maximumMegabytes"],max(MEASURED["minimumMegabytes"],math.ceil(learned*MEASURED["marginBasisPoints"]/10000)))
    return max(RULE["minimumMegabytes"],bounded)

def build():
    return {"operation":"cargo check","cases":[{"learned":value,"megabytes":need(value)} for value in [None,0,188,466,1800,1893,3000,7167,20000]]}

if __name__=="__main__":
    try:
        fixtures.expect_fixture(str(HERE/"🔣️.json"),json.dumps(build(),indent=1)+"\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
