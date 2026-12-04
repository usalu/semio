"""🐍️ Independent oracle of the closure stamp drift protocol: classifies stamps and replays the scripted steps of every scenario through the bounded snapshot layer, without sharing any code with the implementation."""
import json
import os
import sys


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def drift(expected, actual):
    if expected == actual:
        return "same"
    left, right = expected.split(":"), actual.split(":")
    if len(left) != 7 or len(right) != 7:
        return "moved"
    return "touched" if left[:6] == right[:6] else "moved"


def replay(steps, maximum):
    for attempt in range(1, maximum + 1):
        if steps[attempt - 1] != "edit":
            return {"result": "ok", "attempts": attempt}
    return {"result": "fails", "attempts": maximum}


def main(cases_path, churn_path):
    cases = load(cases_path)
    maximum = load(churn_path)["definitions"]["Protocol"]["const"]["profiles"]["snapshot"]["maximumAttempts"]
    print(json.dumps({
        "drift": {row["id"]: drift(row["expected"], row["actual"]) for row in cases["drift"]},
        "scenarios": {row["id"]: replay(row["steps"], maximum) for row in cases["scenarios"]},
    }, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
