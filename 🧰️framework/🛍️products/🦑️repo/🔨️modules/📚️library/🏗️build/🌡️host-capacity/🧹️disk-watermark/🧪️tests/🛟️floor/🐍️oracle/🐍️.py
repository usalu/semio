"""Independent Python implementation of the floor lookahead: reads {policy, cases} from stdin and prints the bytes counted as already spent per case."""
import json
import sys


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


def main():
    data = json.load(sys.stdin)
    print(json.dumps([lookahead(data["policy"], case) for case in data["cases"]]))


if __name__ == "__main__":
    main()
