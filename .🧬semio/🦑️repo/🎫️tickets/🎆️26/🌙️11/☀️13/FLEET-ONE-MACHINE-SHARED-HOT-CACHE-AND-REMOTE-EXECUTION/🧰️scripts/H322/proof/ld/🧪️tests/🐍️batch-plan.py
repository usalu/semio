import json
import sys


def verdict(case, keys):
    held = set(keys)
    if held & set(case["poison"]) or any(set(pair) <= held for pair in case["pairs"]):
        return "red"
    if held & set(case["bound"]):
        return "bound-tests"
    return None


def one_by_one(case):
    kept, left, gone = [], {}, set()
    for stage in case["stages"]:
        key = stage["key"]
        if any(name in gone for name in stage["after"]):
            gone.add(key)
            left[key] = "dependency"
            continue
        reason = verdict(case, kept + [key])
        if reason is None:
            kept.append(key)
        else:
            gone.add(key)
            left[key] = reason
    return {"kept": kept, "left": left}


json.dump([one_by_one(case) for case in json.load(sys.stdin)["cases"]], sys.stdout)
