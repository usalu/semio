"""Independent Python implementation of the floor lookahead: reads {policy, cases} from stdin and prints the bytes counted as already spent per case."""
import json
import sys
from pathlib import PurePosixPath


def scaled(rule, total):
    if total is None or total <= 0:
        return rule["maximumBytes"]
    return min(rule["maximumBytes"], max(rule["minimumBytes"], total * rule["basisPoints"] // 10000))


def lookahead(rule, case):
    total = case.get("totalBytes")
    if case["freeBytes"] >= scaled(rule["engageBelow"], total):
        return 0
    outstanding = 0
    for image in case["images"]:
        used = image["capacityBytes"] - image["freeBytes"]
        outstanding += max(0, image["capacityBytes"] - image.get("allocatedBytes", used))
    return min(scaled(rule["lookaheadMaximum"], total), outstanding * rule["lookaheadSharePercent"] // 100)


def sparse_measure(policy, overlay, case):
    home = PurePosixPath(case["home"])
    facts = []
    for row in policy["sparseImages"]:
        if row["id"] == "overlay":
            backing = str(home / overlay["image"])
            mount = str(home / overlay["directory"])
        else:
            backing = row["backing"].replace("{home}", str(home), 1)
            mount = row["mount"].replace("{home}", str(home), 1)
        if backing not in case["backing"] or mount not in case["free"]:
            continue
        physical = case["backing"][backing]
        facts.append({"id": row["id"], "capacityBytes": physical["size"],
                      "freeBytes": min(physical["size"], case["free"][mount]),
                      "allocatedBytes": physical["blocks"] * 512})
    return facts


def main():
    data = json.load(sys.stdin)
    if sys.argv[1:] == ["--sparse"]:
        print(json.dumps([sparse_measure(data["policy"], data["overlay"], case) for case in data["cases"]]))
    else:
        print(json.dumps([lookahead(data["policy"], case) for case in data["cases"]]))


if __name__ == "__main__":
    main()
