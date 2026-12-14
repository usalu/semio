"""🧮️ Independently compute the ordered matrix row identities."""
import json
import sys


def main():
    case = json.load(sys.stdin)
    rows = []
    for family in case["families"]:
        if family["count"]:
            rows.append("matrix." + family["id"])
            rows.extend("matrix.{}.{}".format(family["id"], index) for index in range(family["count"]))
    if not rows:
        rows.append("matrix.empty")
    for action in case["actions"]:
        rows.append("matrix.factors." + action["id"])
        for kind in action["kinds"]:
            base = "matrix.factor.{}.{}".format(action["id"], kind)
            rows.append(base)
            if case["editing"]:
                rows.append(base + (".remove" if kind in action["overrides"] else ".override"))
    json.dump(rows, sys.stdout)


if __name__ == "__main__":
    main()
