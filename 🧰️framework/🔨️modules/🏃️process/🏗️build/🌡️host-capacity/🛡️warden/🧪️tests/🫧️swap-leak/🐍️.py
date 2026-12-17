"""🫧️ Independent Python oracle (standard library only) of the swap-leak rule of the host warden (2026-12-16): written from the schema, sharing no code with the TypeScript implementation. `python3 🐍️.py --run <cases.json>` prints the verdict of every case, `--write` stores it as `expect`, `--check` fails when it is stale.
@see ../../🫧️swap-leak/🧬️schema/🔣️.json
@see ../../🫧️swap-leak/🟦️.ts"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, "..", "..", "🫧️swap-leak", "🧬️schema", "🔣️.json"), encoding="utf8") as handle:
    SCHEMA = json.load(handle)
POLICY, TEXTS = SCHEMA["policy"], SCHEMA["texts"]


def text(key, values):
    out = {}
    for language in ("en", "de"):
        line = TEXTS[key][language]
        for name, value in values.items():
            line = line.replace("{" + name + "}", str(value))
        out[language] = line
    return out


def run(case):
    host = case["host"]
    share = host["ownedShareBasisPoints"]
    stale = (
        host["swapUsedMegabytes"] >= POLICY["minimumSwapMegabytes"]
        and share is not None
        and share < POLICY["ownedShareBasisPoints"]
        and host["swapOutMegabytesPerSecond"] < POLICY["staleSwapOutMegabytesPerSecond"]
        and host["staleSeconds"] >= POLICY["staleSeconds"]
    )
    if not stale:
        return {"leak": False, "stopStage": False, "restart": [], "findings": []}
    top = sorted(host["holders"], key=lambda h: (-h["compressedMegabytes"], h["pid"]))[: POLICY["holderLimit"]]
    findings, restart = [], []
    for holder in top:
        idle = holder["class"] == "own" and holder["ageSeconds"] >= POLICY["idleAfterSeconds"] and holder["cpuBasisPoints"] < POLICY["idleCpuBasisPoints"]
        if idle:
            restart.append(holder["pid"])
            findings.append({"id": "swap-leak-own", "pid": holder["pid"], "command": holder["command"], "megabytes": holder["compressedMegabytes"], "text": text("own", {"command": holder["command"], "idle": holder["ageSeconds"], "megabytes": holder["compressedMegabytes"], "origin": host["origin"]})})
        elif holder["class"] == "foreign":
            findings.append({"id": "swap-leak-foreign", "pid": holder["pid"], "command": holder["command"], "megabytes": holder["compressedMegabytes"], "text": text("foreign", {"command": holder["command"], "megabytes": holder["compressedMegabytes"], "origin": host["origin"]})})
    if not restart and host["swapUsedMegabytes"] >= POLICY["rebootSwapMegabytes"] and host["leakSeconds"] >= POLICY["rebootAfterSeconds"]:
        findings.append({"id": "swap-leak-reboot", "pid": None, "command": None, "megabytes": host["swapUsedMegabytes"], "text": text("reboot", {"origin": host["origin"], "swap": host["swapUsedMegabytes"]})})
    return {"leak": True, "stopStage": False, "restart": restart, "findings": findings}


def main():
    mode, path = sys.argv[1], sys.argv[2]
    with open(path, encoding="utf8") as handle:
        document = json.load(handle)
    results = [run(case) for case in document["cases"]]
    if mode == "--run":
        print(json.dumps(results))
    elif mode == "--write":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        with open(path, "w", encoding="utf8") as handle:
            json.dump(document, handle, indent=1, ensure_ascii=False)
            handle.write("\n")
    elif mode == "--check":
        if [case.get("expect") for case in document["cases"]] != results:
            sys.exit("stale expectation: run --write")
    else:
        sys.exit("usage: --run|--write|--check <cases.json>")


if __name__ == "__main__":
    main()
