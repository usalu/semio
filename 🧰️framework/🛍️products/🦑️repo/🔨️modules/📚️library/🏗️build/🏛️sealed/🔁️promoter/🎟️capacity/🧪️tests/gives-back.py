"""🫴️ Second implementation of what a renewal holds while its publication memory does not come."""
import json, pathlib, sys

table = json.loads((pathlib.Path(sys.argv[1]) / "gives-back.json").read_text(encoding="utf-8"))
degrade, defer, check = table["degradeAfterMilliseconds"], table["deferAfterMilliseconds"], table["checkMegabytes"]

def judge(case):
    granted = case["check"] == "granted"
    asked = [check]
    if granted:
        asked += [case["need"], min(case["need"], case["segment"])]
    held = [sum(check for _ in range(case["renewals"]) if granted and at < degrade) for at in (degrade - 1000, degrade + 1000)]
    if not granted:
        ends, refused = ("refused", check) if case["run"] == "promote" else ("waiting", None)
    elif case["rest"] == "after":
        ends, refused = "published", None
    else:
        ends, refused = "refused", min(case["need"], case["segment"])
    return {"held": held, "asked": asked, "ends": ends, **({} if refused is None else {"refusedMegabytes": refused})}

print(json.dumps([judge(case) for case in table["cases"]]))
