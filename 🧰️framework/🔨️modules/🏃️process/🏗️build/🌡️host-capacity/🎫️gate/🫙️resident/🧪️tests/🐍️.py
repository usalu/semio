"""Independent oracle: resident megabytes per grant and the memory each grant still takes from the available memory."""
import json
import sys


def resident(case):
    rows = {row["pid"]: row for row in case["processes"]}
    holders = {grant["pid"] for grant in case["grants"]}
    measured = {grant["pid"] for grant in case["grants"] if grant["measuredMegabytes"] is not None}
    taken = set()
    answers = []
    for grant in case["grants"]:
        pid = grant["pid"]
        chain, at = [], pid
        while at in rows and at > 1:
            chain.append(at)
            at = rows[at]["parent"]
        if grant["measuredMegabytes"] is not None or not grant["same"] or pid in taken or pid not in rows or measured & set(chain):
            answers.append(0)
            continue
        taken.add(pid)
        total = 0
        for row in case["processes"]:
            at, reached = row["pid"], False
            while at in rows:
                if at == pid:
                    reached = True
                    break
                if at in holders:
                    break
                at = rows[at]["parent"]
            total += row["megabytes"] if reached else 0
        answers.append(total)
    return answers


def unrealized(case, answers):
    return [max(0, grant["bookedMegabytes"] - (grant["measuredMegabytes"] or found)) for grant, found in zip(case["grants"], answers)]


document = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps([{"resident": resident(case), "unrealized": unrealized(case, resident(case))} for case in document["cases"]]))
