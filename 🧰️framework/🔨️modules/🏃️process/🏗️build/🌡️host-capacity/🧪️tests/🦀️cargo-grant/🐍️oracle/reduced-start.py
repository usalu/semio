"""🪫 Independent model of the start of a Cargo request: it requires the orchestrating process plus its first unit of the subcommand, and takes its whole booking when that is free. Prints the expected vector (`--check` compares it with the fixture)."""
import json
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
policy = json.loads((here.parent.parent.parent / "🦀️cargo-grant" / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
fixture = here.parent / "🧫️fixtures" / "reduced-start.json"


def expected(row):
    unit = policy["subcommandUnitMegabytes"].get(row["subcommand"], policy["typicalUnitMegabytes"])
    first = policy["orchestration"]["floorMegabytes"] + unit
    per_job = max(row["declaredPerJobMegabytes"], unit)
    wanted = row["fixedMegabytes"] + per_job
    least = min(wanted, first)
    room = row["roomMegabytes"]
    verdict = {"verdict": "admit", "reservedMegabytes": min(wanted, room)} if room >= least else {"verdict": "wait"}
    return {"perJobMegabytes": per_job, "minimumMegabytes": least, **verdict}


cases = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
actual = [expected(row) for row in cases]
if "--check" in sys.argv:
    wrong = [row["name"] for row, got in zip(cases, actual) if row["expected"] != got]
    print("consistent" if not wrong else "differs: " + ", ".join(wrong))
    sys.exit(1 if wrong else 0)
print(json.dumps(actual, indent=2))
