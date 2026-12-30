"""🧑‍🏭️ Independent model of who cleans up a store: another process keeps its hands off exactly while the declared host is named, unexpired, alive and not itself. Reads the cases from the standard input."""
import json
import sys

facts = {"none": (False, False, False, False), "mine": (True, True, True, True), "other": (True, True, True, False), "dead": (True, True, False, False), "unnamed": (False, True, True, False), "expired": (True, False, True, False)}
answers = []
for case in json.load(sys.stdin)["cases"]:
    named, valid, alive, own = facts[case["host"]]
    answers.append(own or not (named and valid and alive))
print(json.dumps(answers))
