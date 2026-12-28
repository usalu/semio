"""Independent reading of the one repeat: which red files run once more and whether the repeat cleared one."""
import json
import sys


def plan(row, policy):
    refused, free = {}, []
    for file in row["files"]:
        if file in row["repeated"]:
            refused[file] = "already"
        elif row["times"].get(file, 0) >= policy["unsteadyTimesBeforeRed"]:
            refused[file] = "often"
        else:
            free.append(file)
    if len(set(row["repeated"])) + len(free) > policy["unsteadyFilesPerLanding"]:
        refused.update({file: "limit" for file in free})
        free = []
    return {"repeat": free, "refused": refused}


def green(row):
    repeat = row["repeat"]
    if repeat is None:
        return False
    return repeat["passed"] or (bool(repeat["names"]) and set(repeat["names"]) <= set(row["live"]))


def main():
    request = json.load(sys.stdin)
    json.dump({"plans": [plan(row, request["policy"]) for row in request["plans"]], "greens": [green(row) for row in request["greens"]]}, sys.stdout)


main()
