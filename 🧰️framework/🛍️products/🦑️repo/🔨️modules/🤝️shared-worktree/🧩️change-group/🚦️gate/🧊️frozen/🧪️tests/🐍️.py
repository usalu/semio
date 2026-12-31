"""🔮️ Second reading of the frozen-value vectors by the standard library alone: which values a set moves and which were already off."""
import json
import re
import sys

V = json.load(open(sys.argv[1], encoding="utf-8"))
LIST = sys.argv[2]


def judge(case):
    red, elsewhere = [], []
    if LIST in case["members"]:
        red.append("landing")
    for rule in V["rules"]:
        if rule["path"] not in case["members"]:
            continue

        def value(text):
            found = None if text is None else re.search(rule["pattern"], text)
            return found.group(1) if found else None

        after, before = value(case["after"]), value(case["before"])
        if after != rule["value"]:
            (elsewhere if after == before else red).append("nothing" if after is None else after)
    return red, elsewhere


failures = [case["id"] for case in V["cases"] if judge(case) != (case["red"], case["elsewhere"])]
json.dump({"cases": len(V["cases"]), "failures": failures}, sys.stdout, ensure_ascii=False)

