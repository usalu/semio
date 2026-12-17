"""🧮️ Independent ordering oracle for the EN 1990 matrix row protocol."""
import json
import sys


def expected(case):
    rows = []
    for family in case["families"]:
        count = family["count"]
        if count:
            rows.append("matrix." + family["id"])
            rows.extend("matrix.{}.{}".format(family["id"], index) for index in range(count))
    if not rows:
        rows.append("matrix.empty")
    for action in case["actions"]:
        rows.append("matrix.factors." + action["id"])
        for kind in action["kinds"]:
            base = "matrix.factor.{}.{}".format(action["id"], kind)
            rows.append(base)
            if case["editing"]:
                rows.append(base + (".remove" if kind in action["overrides"] else ".override"))
    return rows


def main():
    cases = json.load(sys.stdin)
    json.dump([expected(case) for case in cases], sys.stdout, ensure_ascii=False)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
