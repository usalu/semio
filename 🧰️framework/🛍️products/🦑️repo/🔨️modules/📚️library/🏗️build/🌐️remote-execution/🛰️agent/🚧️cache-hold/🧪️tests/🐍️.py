"""🚧️ Independent Python rendering of the sentence a held-back worker gives, with both moments in UTC to the second. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale.
Die unabhängige Darstellung des Satzes eines zurückgehaltenen Workers."""
import datetime,importlib.util,json,pathlib,sys

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=pathlib.Path(__file__).resolve().parent
HOLDS=[(1000,6000),(1798498800999,1798499400000)]


def moment(milliseconds):
    return datetime.datetime.fromtimestamp(milliseconds//1000,datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def build():
    return {"holds":[{"sinceMs":since,"untilMs":until,"en":f"the shared cache has not answered since {moment(since)}: this worker holds itself back until {moment(until)} and takes no jobs","de":f"der gemeinsame Cache antwortet seit {moment(since)} nicht: dieser Worker hält sich bis {moment(until)} zurück und nimmt keine Aufträge an"} for since,until in HOLDS],"contentPauseMilliseconds":3000}


if __name__=="__main__":
    try:
        fixtures.expect_fixture(str(HERE/"🔣️.json"),json.dumps(build(),indent=1,ensure_ascii=False)+"\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
