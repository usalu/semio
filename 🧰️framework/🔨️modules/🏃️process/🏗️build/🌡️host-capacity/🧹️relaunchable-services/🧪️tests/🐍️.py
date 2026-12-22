"""🧹️ Independent Python oracle (standard library only) of the relaunchable-service rule of the host warden (2026-12-16): written from the schema, sharing no code with the TypeScript implementation. `python3 🐍️.py --run <cases.json>` prints the victims of every case, `--write` stores them as `expect`, `--check` fails when it is stale.
@see ../🧬️schema/🔣️.json
@see ../🟦️.ts"""
import importlib.util
from pathlib import Path
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
with open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8") as handle:
    POLICY = json.load(handle)["definitions"]["Policy"]["const"]


def listed(entry, command):
    if "executable" in entry:
        return command == entry["executable"] or command.startswith(entry["executable"] + " ")
    return re.search(entry["commandPattern"], command) is not None


def run(case):
    given = case["input"]
    if given["platform"] not in POLICY["platforms"]:
        return []
    guarded = given["level"] in POLICY["levels"]
    found = []
    for row in given["rows"]:
        entry = next((e for e in POLICY["services"] if listed(e, row["command"])), None)
        if entry is None or row["uid"] != given["selfUid"] or row["start"] <= 0 or row["pid"] < 2:
            continue
        threshold = max(entry["thresholdMinimumMegabytes"], given["totalMegabytes"] * entry["thresholdBasisPoints"] // 10000)
        if not guarded:
            if "calmThresholdMegabytes" not in entry:
                continue
            threshold = max(threshold, entry["calmThresholdMegabytes"])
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
    if mode == "--expect":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        print(fixture_update.expect_fixture(path, json.dumps(document, ensure_ascii=False, indent=1) + "\n"))
        return 0
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
