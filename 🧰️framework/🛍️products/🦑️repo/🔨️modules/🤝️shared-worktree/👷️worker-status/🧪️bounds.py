"""🧮️ Independent Python oracle (standard library only) of the memory bounds of the worker status service: written from `🧬️service.json#/$defs/bounds`, sharing no code with `🟨️status.mjs`. `python3 🧪️bounds.py --run 🧪️bounds.json` prints the verdict of every case, `--write` stores them as `expect`, `--check` fails when `expect` is stale.
@see ./🧬️service.json
@see ./🟨️status.mjs"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, "🧬️service.json"), encoding="utf8") as handle:
    BOUNDS = json.load(handle)["$defs"]["bounds"]["const"]


def run(case):
    given = case["input"]
    if case["kind"] == "resident":
        return "recycle" if given["megabytes"] > BOUNDS["residentBudgetMegabytes"] else "keep"
    if given["backlogBytes"] <= BOUNDS["watchBacklogBytes"]:
        return {"action": "send", "stalledSinceMs": 0}
    since = given["stalledSinceMs"] if given["stalledSinceMs"] > 0 else given["nowMs"]
    waited = given["nowMs"] - since
    return {"action": "close" if waited >= BOUNDS["watchStalledMilliseconds"] else "hold", "stalledSinceMs": since}


def main(argv):
    mode, path = argv[1], argv[2]
    with open(path, encoding="utf8") as handle:
        document = json.load(handle)
    results = [run(case) for case in document["cases"]]
    if mode == "--run":
        print(json.dumps(results))
        return 0
    if mode == "--write":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        with open(path, "w", encoding="utf8") as handle:
            json.dump(document, handle, ensure_ascii=False, indent=1)
            handle.write("\n")
        return 0
    if mode == "--check":
        return 0 if all(case.get("expect") == result for case, result in zip(document["cases"], results)) else 1
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
