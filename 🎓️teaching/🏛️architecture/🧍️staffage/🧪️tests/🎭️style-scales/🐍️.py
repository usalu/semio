"""🎭️ Oracle of the styles at every scale, independent of the TypeScript code: which scale of a rendition draws a requested denominator, and the paper width of the ink hull per scale (the style outline of the scale, or the width of the figure itself).

Input: the path of the fixture `🧫️fixtures/🎭️style-scales/🔣️.json`. Output: JSON {"picks": [denominator | null], "outlines": [mm], "figures": [mm]} in the order of the fixture.
The pick is the rule of the archive: a requested preset takes its own drawn scale; any other request takes, among the drawn scales whose valid range holds it, the one with the smallest |ln(preset / requested)|.
"""
import json
import math
import sys


def pick(ranges, drawn, requested):
    if str(requested) in drawn:
        return requested
    inside = [int(k) for k in drawn if ranges[k][0] <= requested <= ranges[k][1]]
    return min(inside, key=lambda k: abs(math.log(k / requested))) if inside else None


def outline(case):
    return case.get("figureMm", case.get("scales", {}).get(str(case["denominator"]), case["widthMm"]))


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        data = json.load(handle)
    json.dump({"picks": [pick(data["ranges"], case["drawn"], case["requested"]) for case in data["picks"]], "outlines": [outline(case) for case in data["outlines"]], "figures": [outline(case) for case in data["figures"]]}, sys.stdout)


if __name__ == "__main__":
    main()
