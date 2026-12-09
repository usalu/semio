"""🪫 Independent model of the reduced start of a Cargo request: the orchestrating process plus one unit of the subcommand, and the minimum a request that reserves more can shrink from. Prints the expected vector (`--check` compares it with the fixture)."""
import json
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
policy = json.loads((here.parent.parent.parent / "🦀️cargo-grant" / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
fixture = here.parent / "🧫️fixtures" / "reduced-start.json"


def expected(row):
    unit = policy["subcommandUnitMegabytes"].get(row["subcommand"], policy["typicalUnitMegabytes"])
    floor = policy["orchestration"]["floorMegabytes"] + unit
    per_job = max(row["declaredPerJobMegabytes"], unit, row["peakHintMegabytes"])
    minimum = row["fixedMegabytes"] + per_job
    return {"perJobMegabytes": per_job, **({"minimumMegabytes": minimum, "floorMegabytes": floor} if minimum > floor else {})}


cases = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
actual = [expected(row) for row in cases]
if "--check" in sys.argv:
    wrong = [row["name"] for row, got in zip(cases, actual) if row["expected"] != got]
    print("consistent" if not wrong else "differs: " + ", ".join(wrong))
    sys.exit(1 if wrong else 0)
print(json.dumps(actual, indent=2))
