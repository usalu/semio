"""🐍️ Independent oracle of the kill record prune: which names of a record folder one prune removes, oldest first."""
import json, re, sys

RECORD = re.compile(r"^([0-9]+)-[0-9]+-[0-9]+\.json$")

def prune(case):
    policy, now = case["policy"], case["now"]
    records = sorted((int(match.group(1)), name) for name in case["names"] for match in [RECORD.match(name)] if match)
    expired = [row for row in records if now - row[0] > policy["killJournalRetentionMilliseconds"]]
    young = [row for row in records if row not in expired]
    over = young[: max(0, len(young) - policy["killRecordLimit"])]
    return [name for _, name in sorted(expired + over)][: policy["killRecordPruneBatch"]]

with open(sys.argv[1], encoding="utf-8") as source:
    print(json.dumps([prune(case) for case in json.load(source)]))
