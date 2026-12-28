"""🩺️ Independent oracle of the program-end vectors: decides from the schema policy alone."""
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
POLICY = json.loads((HERE.parents[1] / "🩺️program-end" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
CASES = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))


def reported(end):
    if end["expired"] or "counts" in end:
        return True
    lines = end["output"].splitlines()
    if any(line.startswith("(fail) ") for line in lines):
        return True
    if any(re.search(pattern, line) for pattern in POLICY["diagnostics"] for line in lines):
        return True
    own = [line for line in lines if line.strip() and not line.startswith(tuple(POLICY["frameLines"]))]
    return bool(end["freeform"] and end["signal"] is None and end["exitCode"] is not None and own)


def holds(steps):
    count, last, until = 0, None, 0
    for step in steps:
        now = step["atSeconds"]
        if step["fault"]:
            count = count + 1 if last is not None and now - last <= POLICY["windowSeconds"] else 1
            last = now
            if count >= POLICY["faults"]:
                count, until = 0, now + POLICY["holdSeconds"]
        else:
            count = 0
        yield step, count, max(0, until - now)


def verdict(result):
    rows = result.get("files") if result else None
    failed = any(row["status"] == "failed" for row in rows or [])
    faulted = rows is None or any(row.get("notRun") == "fault" for row in rows)
    return ("failed" if failed else "no-result"), faulted


def main():
    wrong = [case["name"] for case in CASES["ends"] if reported(case) is not case["reported"]]
    for case in CASES["holds"]:
        wrong += [case["name"] for step, count, held in holds(case["steps"]) if (count, held) != (step["count"], step["heldSeconds"])]
    wrong += [case["name"] for case in CASES["verdicts"] if verdict(case["result"]) != (case["kind"], case["faulted"])]
    print(f"{len(CASES['ends'])} ends, {len(CASES['holds'])} holds, {len(CASES['verdicts'])} verdicts, {len(wrong)} disagreement(s)")
    for name in wrong:
        print("  " + name)
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
