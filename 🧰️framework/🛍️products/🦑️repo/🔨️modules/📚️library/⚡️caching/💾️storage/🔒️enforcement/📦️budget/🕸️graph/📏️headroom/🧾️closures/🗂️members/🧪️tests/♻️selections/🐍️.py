"""Independent oracle of the retirement of whole selections: a selection is a candidate when it holds bytes and no live retirement plan, pin, writer lease, caller exclusion or write within the protected idle time references it; candidates go least recently written first (ties by identity) while all selections hold more than the target. Member roles come from the patterns of the closure schema (argv[2]). Reads {"cases"} from the file in argv[1] and prints, per case, the sorted retired identities, the remaining bytes and the bytes per member role of the retired selections."""
import json
import re
import sys

schema = json.load(open(sys.argv[2], encoding="utf8"))
selection = schema["definitions"]["Protocol"]["const"]["retirementSelection"]
roles = [(name, re.compile(pattern)) for name, pattern in selection["roles"].items()]


def role(name):
    for key, pattern in roles:
        if pattern.search(name):
            return key
    return "index" if name.endswith("/members.jsonl") else "other"


def referenced(case, unit):
    return unit["pinned"] or unit["planned"] or unit["excluded"] or unit["busy"] or case["now"] - unit["newest"] < case["protectedMs"]


def retire(case):
    units = case["units"]
    remaining, retired, per_role = sum(sum(f["bytes"] for f in u["files"]) for u in units), [], {}
    for unit in sorted(units, key=lambda u: (u["newest"], u["id"])):
        size = sum(f["bytes"] for f in unit["files"])
        if remaining <= case["targetBytes"]:
            break
        if size == 0 or referenced(case, unit):
            continue
        retired.append(unit["id"])
        remaining -= size
        for f in unit["files"]:
            per_role[role(f["rel"])] = per_role.get(role(f["rel"]), 0) + f["bytes"]
    return {"retired": sorted(retired), "remaining": remaining, "roles": dict(sorted(per_role.items()))}


if len(sys.argv) > 3 and sys.argv[3] == "roles":
    print(json.dumps([role(name) for name in json.load(open(sys.argv[1], encoding="utf8"))["names"]]))
else:
    print(json.dumps([retire(case) for case in json.load(open(sys.argv[1], encoding="utf8"))["cases"]]))
