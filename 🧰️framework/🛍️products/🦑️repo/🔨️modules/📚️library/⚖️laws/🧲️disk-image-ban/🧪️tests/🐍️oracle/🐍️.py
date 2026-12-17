"""🧲️ Independent oracle of the disk image ban: reads only the language-agnostic rows and the schema rules and prints the findings of every case."""
import json, re, sys

schema = json.load(open(sys.argv[1], encoding="utf8"))
rules = schema["definitions"]["Rules"]["const"]["denied"]
cases = json.load(open(sys.argv[2], encoding="utf8"))["cases"]
out = []
for case in cases:
    found = []
    for number, line in enumerate(case["text"].split("\n"), 1):
        for rule in rules:
            if re.search(rule["pattern"], line):
                found.append([number, rule["id"]])
    out.append(found)
print(json.dumps(out))
