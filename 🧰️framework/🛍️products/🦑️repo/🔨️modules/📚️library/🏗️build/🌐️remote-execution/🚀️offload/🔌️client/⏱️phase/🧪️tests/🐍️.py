"""⌛️ Independent model of the responsive budget: each look credits the elapsed time up to one step; spent once the credit reaches the limit or the wall time reaches its cap. Reads the fixture and writes the number of the look after which each case is spent, null if never."""
import itertools
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
answers = []
for case in fixture["cases"]:
    looks = zip(itertools.accumulate(min(value, fixture["step"]) for value in case["elapsed"]), itertools.accumulate(case["elapsed"]))
    answers.append(next((number for number, (credit, wall) in enumerate(looks, 1) if credit >= fixture["limit"] or wall >= fixture["wall"]), None))
print(json.dumps(answers))
