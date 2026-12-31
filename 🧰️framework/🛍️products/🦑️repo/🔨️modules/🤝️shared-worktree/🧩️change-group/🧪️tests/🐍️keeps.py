"""🔮️ Second reading of the keeping vectors: which own texts have to be copied before a group folder goes, and which are named."""
import json
import sys


def judge(case):
    own = [name for name in case["own"] if name not in case["received"]]
    copied, named = {}, []
    for at, name in enumerate(own):
        if name == case["tree"]:
            continue
        newest = at == len(own) - 1
        copied[name] = "newest" if newest else "older"
        if newest:
            named.append(name)
    return copied, named


cases = json.load(open(sys.argv[1], encoding="utf-8"))
failures = [case["id"] for case in cases if judge(case) != (case["copied"], case["named"])]
json.dump({"cases": len(cases), "failures": failures}, sys.stdout, ensure_ascii=False)

