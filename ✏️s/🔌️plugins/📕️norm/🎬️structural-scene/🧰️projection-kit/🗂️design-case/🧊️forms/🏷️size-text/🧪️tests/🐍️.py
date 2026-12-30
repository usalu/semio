"""🏷️ The size text of design cases, judged against the case table with Python's own decimal rounding.

`python3 -I 🐍️.py`
"""
import json, math, os
from decimal import Decimal, ROUND_HALF_EVEN

CASES = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))


def fixed(value, digits):
    """🔢️ `value` with `digits` decimals."""
    return str(Decimal(value).quantize(Decimal(1).scaleb(-digits), rounding=ROUND_HALF_EVEN))


def number(value, least):
    """✍️ An entered value with every digit, a computed one with three significant digits."""
    if abs(value) >= 1e6:
        mantissa, exponent = f"{value:.2e}".split("e")
        return f"{mantissa}e{int(exponent)}"
    magnitude = math.floor(math.log10(abs(value))) if value else 0
    for digits in range(least, max(7 - magnitude, 0) + 1):
        if abs(float(fixed(value, digits)) - value) <= abs(value) * 1e-9:
            return fixed(value, digits)
    return fixed(value, min(max(2 - magnitude, least), 9))


def beside(value, least, entered):
    """🧮️ A computed value beside an entered one, with more decimals while the two read alike."""
    shown = number(value, least)
    if shown != entered:
        return shown
    return next((fixed(value, digits) for digits in range(least, 9) if fixed(value, digits) != entered), fixed(value, 9))


def text(case):
    """📏️ The stated and the drawn size of one case."""
    metres = case["unit"] == "m" or any(abs(x) >= 1e3 for x in case["entered"] + case["drawn"])
    scale, least, times, unit = (1, 2, " x ", " m") if metres else (1e3, 0, " × ", " mm")
    stated = [number(e * scale, least) for e in case["entered"]]
    drawn = [beside(d * scale, least, s) if abs(e - d) > 1e-9 else s for e, d, s in zip(case["entered"], case["drawn"], stated)]
    return times.join(stated) + unit, times.join(drawn) + unit


for case in CASES:
    size, shown = text(case)
    assert size == case["size"], (case, size)
    assert case["shown"] is None or shown == case["shown"], (case, shown)
print(f"{len(CASES)} size texts agree")
