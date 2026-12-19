"""🧹️ Independent Python oracle (standard library only) of the relaunchable-service rule of the host warden (2026-12-16): written from the schema, sharing no code with the TypeScript implementation. `python3 🐍️.py --run <cases.json>` prints the victims of every case, `--write` stores them as `expect`, `--check` fails when it is stale.
@see ../🧬️schema/🔣️.json
@see ../🟦️.ts"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8") as handle:
    POLICY = json.load(handle)["definitions"]["Policy"]["const"]


def run(case):
    given = case["input"]
    if given["platform"] not in POLICY["platforms"] or given["level"] not in POLICY["levels"]:
        return []
    found = []
    for row in given["rows"]:
        entry = next((e for e in POLICY["services"] if row["command"] == e["executable"] or row["command"].startswith(e["executable"] + " ")), None)
        if entry is None or row["uid"] != given["selfUid"] or row["start"] <= 0 or row["pid"] < 2:
            continue
        threshold = max(entry["thresholdMinimumMegabytes"], given["totalMegabytes"] * entry["thresholdBasisPoints"] // 10000)
        ended = given["last"].get(entry["name"])
        if row["megabytes"] < threshold or (ended is not None and given["nowMs"] - ended < POLICY["minimumIntervalMilliseconds"]):
            continue
        found.append({"name": entry["name"], "pid": row["pid"], "start": row["start"], "megabytes": row["megabytes"], "thresholdMegabytes": threshold})
    found.sort(key=lambda v: (-v["megabytes"], v["pid"]))
    return found[: POLICY["maximumPerTick"]]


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
