"""Independent reading of the verdict of a test-file run, written from the documented rule and not from the TypeScript: a failed file makes the run failed; else a file not run for lack of capacity makes it incomplete (retry later); else passed. Also states the budget and wait fragments each row prints and checks the assembled result against the closed schema's required keys and enums. usage: python 🐍️.py <fixture.json> <schema.json>; prints one answer per case as JSON."""
import json
import sys

def verdict(rows):
    if any(row["status"] == "failed" for row in rows):
        return "failed"
    if any(row.get("notRun") == "capacity" for row in rows):
        return "incomplete"
    return "passed"


def tenth(milliseconds):
    return int(milliseconds / 100 + 0.5) / 10


def fragments(row):
    found = {}
    if "runningMs" in row and "budgetMs" in row:
        found["budget"] = [tenth(row["runningMs"]), tenth(row["budgetMs"])]
    if row.get("waitedMs", 0) >= 1000:
        found["waited"] = int(row["waitedMs"] / 1000 + 0.5)
    return found


def valid(document, definitions):
    result, row = definitions["Result"], definitions["Row"]
    if any(key not in document for key in result["required"]) or document["status"] not in result["properties"]["status"]["enum"]:
        return False
    return all(all(key in line for key in row["required"]) and line["status"] in row["properties"]["status"]["enum"] and line.get("notRun", "capacity") in row["properties"]["notRun"]["enum"] for line in document["files"])


def main():
    fixture = json.load(open(sys.argv[1], encoding="utf-8"))
    schema = json.load(open(sys.argv[2], encoding="utf-8"))
    definitions = schema["definitions"]
    answers = []
    for case in fixture["cases"]:
        rows = [{"mode": "plain", "table": None, "suite": "plain", **row} for row in case["rows"]]
        counts = {name: sum(1 for row in rows if row["status"] == status) for name, status in [("passed", "passed"), ("failed", "failed"), ("skipped", "skipped"), ("notRun", "not-run")]}
        document = {"version": 1, "status": verdict(rows), "seconds": 1, "bail": False, "counts": counts, "files": rows}
        answers.append({"id": case["id"], "status": document["status"], "counts": counts, "valid": valid(document, definitions), "fragments": [fragments(row) for row in case["rows"]]})
    json.dump(answers, sys.stdout, ensure_ascii=False)


main()
