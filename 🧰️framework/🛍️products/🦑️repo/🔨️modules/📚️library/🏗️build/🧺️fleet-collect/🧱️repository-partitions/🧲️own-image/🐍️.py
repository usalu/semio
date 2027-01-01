"""🧲️ Independent reading of the own-image rule: the partitions whose images are detached before a collection, over `🧪️vectors.json`. Prints one line per mismatch."""
import json
import pathlib

vectors = json.loads((pathlib.Path(__file__).parent / "🧪️vectors.json").read_text(encoding="utf8"))
FOLDERS = {"products": "p", "nx": "n", "diagnostics": "o", "rust": "r"}


def detached(case):
    if case["attached"] is None or case["rows"] is None or case.get("late"):
        return []
    sizes = case.get("bytes", dict.fromkeys(FOLDERS, 1))
    wanted, done = case.get("target", 1000), []
    for name in sorted(sizes, key=lambda key: -sizes[key]):
        folder, freed = FOLDERS[name], True
        if wanted <= 0:
            break
        if folder in case["attached"]:
            used = any(row["path"].split("/")[0] == folder and row["command"] != "helper" for row in case["rows"])
            freed = not used and case.get("lease") != folder and not any(case.get(key) for key in ("refused", "deviceless", "renumbered"))
            if freed:
                done.append(name)
        if freed:
            wanted -= sizes[name]
    return done


for case in vectors["detachments"]:
    if detached(case) != case["expect"]:
        print("detachment", case["name"], detached(case))
