"""🔮️ Independent reader of the shared search cases: which files match by path and which markdown headings match, from the case files alone. Usage: python3 oracle.py"""
import json, os, sys

case = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "stream.json"), encoding="utf-8"))
failed = 0
for row in case["queries"]:
    term = row["query"].lower()
    files = sorted(path for path in case["files"] if term in path.lower())
    sections = sorted(line.lstrip("#").strip() for text in case["files"].values() for line in text.splitlines() if line.startswith("#") and term in line.lower())
    if (files, sections) != (sorted(row["files"]), sorted(row["sections"])):
        failed += 1
        print(f"{term}: files {files}, sections {sections}")
print(f"{len(case['queries']) - failed} of {len(case['queries'])} queries agree")
sys.exit(1 if failed else 0)
