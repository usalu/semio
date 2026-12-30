"""🐍️ Independent model of the access throttle: a list of admitted reads per generation, searched backwards. Reads cases from standard input, answers the admitted flags."""
import json
import sys


def play(case):
    generations, answers, began = [[]], [], None
    for key, at in case["reads"]:
        last = next((seen for rows in reversed(generations[-2:]) for name, seen in reversed(rows) if name == key), None)
        admitted = last is None or at - last >= case["windowMs"]
        if admitted:
            if began is None:
                began = at
            elif len({name for name, _ in generations[-1]}) >= case["maximum"] or at - began >= case["windowMs"]:
                generations.append([])
                began = at
            generations[-1].append((key, at))
        answers.append(admitted)
    return answers


print(json.dumps([play(case) for case in json.load(sys.stdin)]))
