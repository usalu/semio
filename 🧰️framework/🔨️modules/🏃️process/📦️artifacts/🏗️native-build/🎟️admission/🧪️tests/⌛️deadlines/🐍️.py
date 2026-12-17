"""🪟️ Independent oracle of the tempfail window: reads tempfail.json and prints, for every `windows` row, the instant the wrapper tempfails (or null).
See ../🧬️schema/🔣️.json (`VerdictV1.progress`, `Policy.bounds.tempfailMilliseconds`)."""
import json
import sys


def tempfail_at(lines, bound):
    began, was, seen = 0, False, 0
    for line in lines:
        growing = line.get("growing", False)
        if growing or was or line["progress"] != seen:
            began = line["atMs"]
        was = growing
        if not growing:
            seen = line["progress"]
        if line["atMs"] - began >= bound:
            return line["atMs"]
    return None


document = json.load(open(sys.argv[1], encoding="utf8"))
schema = json.load(open(sys.argv[2], encoding="utf8"))
bound = schema["definitions"]["Policy"]["const"]["bounds"]["tempfailMilliseconds"]
print(json.dumps([tempfail_at(row["lines"], bound) for row in document["windows"]]))
