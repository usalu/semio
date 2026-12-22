"""⏸️ Independent Python oracle (standard library only) of the pause proof of the host warden: after pauseJudgeTicks ticks the swap-out rate must have fallen to pauseEffectiveBasisPoints of the rate at the pause or less, else the pause is ineffective and the subject is not paused again for the churn times pauseBackoffMillisecondsPerMegabytePerSecond. `python3 🐍️.py --run <cases.json>` prints the verdicts; `--write` stores them as `expect`; `--check` fails when they are stale.
@see ../../🧬️schema/🔣️.json (Policy)"""
import importlib.util
from pathlib import Path
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
POLICY = json.load(open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]


def judge(case):
    if case["ticksSincePause"] < POLICY["pauseJudgeTicks"]:
        return {"verdict": "waiting", "backoffMilliseconds": 0}
    if case["churnNow"] * 10000 <= case["churnAtPause"] * POLICY["pauseEffectiveBasisPoints"]:
        return {"verdict": "effective", "backoffMilliseconds": 0}
    return {"verdict": "ineffective", "backoffMilliseconds": math.ceil(case["churnNow"] * POLICY["pauseBackoffMillisecondsPerMegabytePerSecond"])}


def main():
    mode, path = sys.argv[1], sys.argv[2]
    document = json.load(open(path, encoding="utf8"))
    results = [judge(case) for case in document["cases"]]
    if mode == "--run":
        print(json.dumps(results))
    elif mode == "--expect":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        print(fixture_update.expect_fixture(path, json.dumps(document, ensure_ascii=False, indent=1)))
    else:
        sys.exit("usage: --run|--expect <cases.json>")


if __name__ == "__main__":
    main()
