import json
import sys


def cause(policy, answer):
    text = answer["tail"].lower()
    for row in policy["causes"]:
        when = row["when"]
        if when == "empty" and answer["tail"].strip() == "":
            return row["name"]
        if when == "crash" and not answer["totals"] and not answer["passed"] and any(word in text for word in policy["crash"]):
            return row["name"]
        if when == "no-totals" and not answer["totals"]:
            return row["name"]
        if when == "mismatch" and answer["totals"] and answer["parsed"] == "disagrees":
            return row["name"]
        if when == "invalid" and answer["totals"] and answer["parsed"] == "invalid":
            return row["name"]
    return None


if __name__ == "__main__":
    policy = json.load(open(sys.argv[1], encoding="utf-8"))
    json.dump([cause(policy, answer) for answer in json.load(sys.stdin)], sys.stdout)
