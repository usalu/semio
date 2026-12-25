import json
import sys


def judge(case):
    ids = [stage["id"] for stage in case["stages"]]
    owner = {path: stage["id"] for stage in case["stages"] for path in stage["paths"]}
    memo, left, runs = {}, [], 0

    def red(held):
        nonlocal runs
        if held not in memo:
            runs += 1
            memo[held] = [cause["file"] for cause in case["causes"] if cause["stage"] in held]
        return memo[held]

    alive, known = tuple(ids), 0
    while alive and (files := red(alive)):
        named = [key for key in alive if key in {owner.get(file) for file in files}]
        if named and len(named) < len(alive):
            known = min(known, alive.index(named[0]))
            left += named
            alive = tuple(key for key in alive if key not in named)
            continue
        good, bad = known, len(alive)
        while bad - good > 1:
            middle = (good + bad) // 2
            if red(alive[:middle]):
                bad = middle
            else:
                good = middle
        left.append(alive[bad - 1])
        alive, known = alive[: bad - 1] + alive[bad:], good
    return {"landed": list(alive), "left": [key for key in ids if key in left], "runs": runs}


json.dump([judge(case) for case in json.load(sys.stdin)["cases"]], sys.stdout)
