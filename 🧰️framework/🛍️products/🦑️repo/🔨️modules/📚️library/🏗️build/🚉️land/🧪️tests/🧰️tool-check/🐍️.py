"""🧰️ Independent oracle of what a landing makes of a tool check answer: exits non-zero naming every case that differs from the fixture."""
import json, os, sys


def judge(case):
    """(verdict, row status): a fault is unverified; an own finding fails; a live one passes named; nothing examined is skipped."""
    if not case.get("store", True):
        return None, "skipped"
    report = case["report"]
    if report == "throws":
        return None, "unverified"
    if any(not row["alreadyOnLive"] for row in report["findings"]) and report["counted"]:
        return "caused", "failed"
    if report["findings"]:
        return "live-red", "passed"
    if not report["examined"] and case["members"]:
        return "unused", "skipped"
    return "passed", "passed"


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
wrong = [case["name"] for case in table["cases"] if judge(case) != (case["verdict"], case["status"])]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
