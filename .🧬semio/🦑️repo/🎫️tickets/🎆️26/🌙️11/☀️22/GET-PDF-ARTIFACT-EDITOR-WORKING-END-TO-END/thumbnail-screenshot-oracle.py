"""🖼️ Independently checks the fixed captured thumbnail screenshots against the PDF raster."""
import json
from pathlib import Path
import sys
import pymupdf

reference = json.loads(Path(sys.argv[1]).read_text())["pages"]
for argument in sys.argv[2:]:
    pix = pymupdf.Pixmap(argument)
    assert (pix.width, pix.height, pix.n) == (1600, 1000, 3)
    actual = []
    for number, top in enumerate((106, 226, 346)):
        marks = []
        colors = {"red": 0, "blue": 0, "other": 0}
        for y in range(2, 94):
            for x in range(9, 94):
                index = ((top + y) * pix.width + x) * 3
                r, g, b = pix.samples[index:index + 3]
                if min(r, g, b) < 200:
                    marks.append((x, y))
                    if r > 180 and g < 80 and b < 80: colors["red"] += 1
                    elif b > 180 and r < 80 and g < 80: colors["blue"] += 1
                    else: colors["other"] += 1
        count = len(marks)
        bounds = [min(x for x, y in marks) / 96, min(y for x, y in marks) / 96, (max(x for x, y in marks) + 1) / 96, (max(y for x, y in marks) + 1) / 96] if marks else None
        color = max(colors, key=colors.get) if count else None
        occupancy = count / (96 * 96)
        expected = reference[number]
        assert color == expected["color"], (argument, number, color, colors)
        assert (bounds is None and expected["bounds"] is None) or all(abs(a - b) <= .04 for a, b in zip(bounds, expected["bounds"])), (argument, number, bounds, expected)
        assert abs(occupancy - expected["occupancy"]) <= .025, (argument, number, occupancy, expected)
        if count:
            left, right = min(x for x, y in marks), max(x for x, y in marks)
            upper, lower = min(y for x, y in marks), max(y for x, y in marks)
            for y in range(upper, lower + 1):
                for x in range(left, right + 1):
                    index = ((top + y) * pix.width + x) * 3
                    r, g, b = pix.samples[index:index + 3]
                    saturated = (r > 180 and g < 80 and b < 80) if color == "red" else (b > 180 and r < 80 and g < 80)
                    if left < x < right and upper < y < lower:
                        assert saturated, (argument, number, x, y, (r, g, b))
                    elif min(r, g, b) < 200 and not saturated:
                        assert x in (left, right) or y in (upper, lower)
        actual.append({"color": color, "bounds": bounds, "occupancy": occupancy, "colors": colors, "interiorSaturated": bool(count)})
    print(json.dumps({"file": Path(argument).name, "regions": actual}))
