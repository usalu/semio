"""⏸️ Independent Python oracle (standard library only) of the pause proof of the host warden: after pauseJudgeTicks ticks the swap-out rate must have fallen to pauseEffectiveBasisPoints of the rate at the pause or less, else the pause is ineffective and the subject is not paused again for the churn times pauseBackoffMillisecondsPerMegabytePerSecond. `python3 🐍️.py --run <cases.json>` prints the verdicts; `--write` stores them as `expect`; `--check` fails when they are stale.
@see ../../🧬️schema/🔣️.json (Policy)"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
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
    elif mode == "--write":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        json.dump(document, open(path, "w", encoding="utf8"), ensure_ascii=False, indent=1)
    elif mode == "--check":
        if [case.get("expect") for case in document["cases"]] != results:
            sys.exit("stale expectation: run --write")
    else:
        sys.exit("usage: --run|--write|--check <cases.json>")


if __name__ == "__main__":
    main()
