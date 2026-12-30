"""🔬 Independently verify original cardinal trims using Python exact decimals."""
from decimal import Decimal
from pathlib import Path
import hashlib
import json
import re
import sys

for file, expected, pairs in [
    (sys.argv[1], "bd5fed8a346eb49bbafc82465a6d3c9c05589f1e28e1bbe53e405d210dc58d5a", [(68,74),(71,74),(83,87),(84,87),(84,90),(83,90)]),
    (sys.argv[2], "7f86d28f7664357c9f9b5dc2bf3c2aa0dfb5d4f00e7d364263ff0a4374289c56", [(73,79),(76,79),(88,92),(89,92),(89,95),(88,95)]),
]:
    data = Path(file).read_bytes()
    assert hashlib.sha256(data).hexdigest() == expected
    text = data.decode("utf-8-sig")
    def record(number, name):
        match = re.search(r"(?im)^#" + str(number) + r"\s*=\s*" + name + r"\s*\(([^;]*)\)\s*;", text)
        assert match
        return match.group(1).strip()
    def point(number):
        value = record(number, "IFCCARTESIANPOINT")
        match = re.fullmatch(r"\(\s*([^,]+),\s*([^,]+)\s*\)", value)
        assert match
        return tuple(Decimal(item.strip()) for item in match.groups())
    def cardinal(number, circle):
        match = re.fullmatch(r"#(\d+)\s*,\s*([^,]+)", record(circle, "IFCCIRCLE"))
        assert match
        axis, radius = int(match.group(1)), Decimal(match.group(2).strip())
        match = re.fullmatch(r"#(\d+)\s*,\s*\$", record(axis, "IFCAXIS2PLACEMENT2D"))
        assert match
        center, p = point(int(match.group(1))), point(number)
        return (abs(p[0]-center[0]) == radius and p[1] == center[1]) or (abs(p[1]-center[1]) == radius and p[0] == center[0])
    assert all(cardinal(p, c) for p, c in pairs)
    if pairs[0][0] == 68:
        text = text.replace("#68=IFCCARTESIANPOINT((4.,0.));", "#68=IFCCARTESIANPOINT((4.0000000000000001,0.));")
        assert not cardinal(*pairs[0])
    print(json.dumps({"sha256": expected, "pairs": len(pairs), "all_cardinal": True, "same_rounded_distinct_refused": pairs[0][0] == 68}))
