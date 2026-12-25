"""🔢️ Oracle of the inspection panel's entries: how numbers are written and read in English and German, and the angles in
degrees about the fixed X, Y and Z axes of a rotation, computed with the standard library's decimal and rotation matrices.

`python3 -I 🐍️oracle.py` checks `🔣️.json`, `--write` rewrites it.
"""
import json
import math
import pathlib
import sys
from decimal import ROUND_HALF_EVEN, Decimal

FIXTURE = pathlib.Path(__file__).with_name("🔣️.json")


def written(value, decimals, unit, locale):
    text = str(Decimal(value).quantize(Decimal(1).scaleb(-decimals), rounding=ROUND_HALF_EVEN))
    if text.startswith("-") and set(text) <= {"-", "0", "."}:
        text = text[1:]
    if locale == "de":
        text = text.replace(".", ",")
    return text if not unit else f"{text}{unit}" if unit == "°" else f"{text} {unit}"


def turn(axis, degrees):
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return {0: [[1, 0, 0], [0, c, -s], [0, s, c]], 1: [[c, 0, s], [0, 1, 0], [-s, 0, c]], 2: [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis]


def times(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def quaternion(angles):
    """The quaternion of X then Y then Z about the fixed axes, read off its rotation matrix."""
    m = times(turn(2, angles[2]), times(turn(1, angles[1]), turn(0, angles[0])))
    w = math.sqrt(max(0.0, 1 + m[0][0] + m[1][1] + m[2][2])) / 2
    return [(m[2][1] - m[1][2]) / (4 * w), (m[0][2] - m[2][0]) / (4 * w), (m[1][0] - m[0][1]) / (4 * w), w]


def fixture():
    numbers = [(1.25, 3, "m"), (1.2344999999999999, 3, "m"), (-0.0000001, 3, "m"), (1234.5678, 3, "m³"), (2.0, 3, "m²"), (45.0, 2, "°"), (-90.5, 2, "°"), (1.0, 3, ""), (6.0, 0, "")]
    return {
        "written": [{"value": value, "decimals": decimals, "unit": unit, "en": written(value, decimals, unit, "en"), "de": written(value, decimals, unit, "de")} for value, decimals, unit in numbers],
        "read": [{"text": text, "number": number} for text, number in [("2", 2), (" 1.250 m ", 1.25), ("1,250 m", 1.25), ("-90,5°", -90.5), ("12 m²", 12), ("3 m³", 3), ("", None), ("two", None), ("1,2,3", None), ("inf", None)]],
        "angles": [{"degrees": angles, "quaternion": [round(part, 12) for part in quaternion(angles)]} for angles in [[0, 0, 0], [30, 0, 0], [0, 45, 0], [0, 0, 90], [10, 20, 30], [-35, 60, 120]]],
    }


if __name__ == "__main__":
    text = json.dumps(fixture(), ensure_ascii=False, indent=1) + "\n"
    if "--write" in sys.argv:
        FIXTURE.write_text(text, encoding="utf8")
    elif FIXTURE.read_text(encoding="utf8") != text:
        sys.exit("the fixture differs from the oracle: run with --write")
    print(f"entries agree with {FIXTURE.name}")
