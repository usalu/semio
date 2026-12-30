"""🚷️ Which machines their own record does not prove to hold the heads of the authority, written a second time; argument 1 holds the vectors, prints one list (or null) per case."""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))
now, limit = data["nowMs"], data["recentMilliseconds"]


def good(record):
    return record is not None and record["sync"] and -limit <= now - record["wallMs"] <= limit


def judge(case):
    heads = [case["records"][name].get("manifestHeads") for name in case["authorities"] if good(case["records"].get(name))]
    heads = [value for value in heads if value is not None]
    if not heads:
        return None
    result = []
    for name, record in case["records"].items():
        if name in case["authorities"]:
            continue
        if good(record) and record.get("manifestHeads") == heads[0] and not record.get("driftAudit", {}).get("holding", 0):
            continue
        result.append(name)
    return result


print(json.dumps([judge(case) for case in data["cases"]]))
