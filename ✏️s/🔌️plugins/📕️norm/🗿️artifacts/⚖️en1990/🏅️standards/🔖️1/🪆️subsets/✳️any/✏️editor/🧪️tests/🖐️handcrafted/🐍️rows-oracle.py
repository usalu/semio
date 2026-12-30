"""🧮️ Independently compute the ordered row identities of every section of the combination matrix, actions and fatigue windows."""
import json
import sys


def actions(case):
    sections = []
    for kind, letter in (("permanent", "G"), ("variable", "Q"), ("accidental", "A"), ("seismic", "E")):
        rows = []
        for number in range(1, case[kind] + 1):
            base = "actions.{}.{}-{}".format(kind, letter, number)
            rows.append(base + ".value")
            if kind == "variable" and number in case["grouped"]:
                rows.append(base + ".group")
            if kind == "seismic":
                rows.append(base + ".design")
            if case["editing"]:
                rows.append(base + ".remove")
        if case["editing"]:
            rows.append("actions.{}.add".format(kind))
        sections.append({"id": "actions." + kind, "rows": rows})
    return sections


def fatigue(case):
    fields = ["category", "range", "cycles", "share"] + (["remove"] if case["editing"] else [])
    spectrum = lambda owner, count: ["fatigue.bin.{}-{}.{}".format(owner, number, field) for number in range(1, count + 1) for field in fields]
    rows = []
    for index, count in enumerate(case["bins"], 1):
        rows += ["fatigue.member.M{}.damage".format(index)] + spectrum("M{}".format(index), count)
        if case["editing"]:
            rows.append("fatigue.member.M{}.add".format(index))
    if case["orphans"]:
        rows += ["fatigue.without-member"] + spectrum("X", case["orphans"])
    return [{"id": "fatigue.members", "rows": rows}]


def main():
    case = json.load(sys.stdin)
    if case.get("window") in ("actions", "fatigue"):
        json.dump({"actions": actions, "fatigue": fatigue}[case["window"]](case), sys.stdout)
        return
    sections = []
    for family in case["families"]:
        if family["count"]:
            key = "matrix." + family["id"]
            sections.append({"id": key + ".rows", "rows": ["{}.{}".format(key, index) for index in range(family["count"])]})
    if not sections:
        sections.append({"id": "matrix.empty.rows", "rows": ["matrix.empty.row"]})
    factors = []
    for action in case["actions"]:
        for kind in action["kinds"]:
            base = "matrix.factor.{}.{}".format(action["id"], kind)
            factors.append(base)
            if case["editing"] and kind in action["overrides"]:
                factors.append(base + ".remove")
            elif case["editing"] and kind not in case.get("refused", []):
                factors.append(base + ".override")
    if factors:
        sections.append({"id": "matrix.factors.rows", "rows": factors})
    json.dump(sections, sys.stdout)


if __name__ == "__main__":
    main()
