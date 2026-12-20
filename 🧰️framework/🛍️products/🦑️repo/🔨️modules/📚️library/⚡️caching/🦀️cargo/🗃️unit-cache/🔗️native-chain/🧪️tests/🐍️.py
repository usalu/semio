"""🐍️ Independent oracle of the native session chain: reads the corpus (argv 1) and prints, for every case, the environment block the contract in the schema of the unit cache demands (the variables of the TS session, written down here from the specification and not from the TypeScript code); with `--write` it stores the answers as `expect` in the corpus."""
import json
import sys


def block(case):
    request, environment = case["request"], case["environment"]
    if environment.get("SEMIO_UNIT_CACHE") == "off":
        return {"SEMIO_UNIT_CACHE": "off"}
    result = {
        "RUSTC_WRAPPER": case["wrapper"],
        "SEMIO_UNIT_CACHE_ROOT": request["cacheRoot"],
        "SEMIO_UNIT_CACHE_LANE": request["lane"],
        "SEMIO_UNIT_CACHE_LANE_ROOT": request["laneRoot"],
        "SEMIO_UNIT_CACHE_INNER": json.dumps([request["scheduler"], request["compiler"]], separators=(",", ":")),
        "SEMIO_UNIT_CACHE_TOOLCHAIN": request["toolchain"],
        "SEMIO_UNIT_CACHE_SLOTS": str(request["slots"]),
        "SEMIO_UNIT_CACHE_FOCUS": ",".join(request["focus"]),
        "SEMIO_UNIT_CACHE_BUILD_SCRIPTS": "on",
        "SEMIO_UNIT_CACHE_BROKER_REPLAY": "unsupported",
    }
    if environment.get("SEMIO_UNIT_CACHE_REMOTE") == "off":
        result["SEMIO_UNIT_CACHE_REMOTE"] = "off"
    if request.get("lightSlots"):
        result["SEMIO_UNIT_CACHE_LIGHT_SLOTS"] = str(request["lightSlots"])
    if request.get("workspaceRoot") is not None:
        result["SEMIO_UNIT_CACHE_WORKSPACE_ROOT"] = request["workspaceRoot"]
    return result


path = [argument for argument in sys.argv[1:] if not argument.startswith("--")][0]
corpus = json.load(open(path, encoding="utf-8"))
answers = [block(case) for case in corpus["cases"]]
if "--write" in sys.argv:
    for case, answer in zip(corpus["cases"], answers):
        case["expect"] = answer
    json.dump(corpus, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    open(path, "a").write("\n")
else:
    print(json.dumps(answers))
