from pathlib import Path
import hashlib
import json
import re
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "space-point-index.vectors.json").read_text())
coordinate = re.compile(r"([-+]?)(\d*)(?:\.(\d*))?(?:[Ee]([-+]?\d+))?\Z")
point = re.compile(r"^#(\d+)=IFCCARTESIANPOINT\(\(([^()]*)\)\);$", re.MULTILINE)

def key_of(tokens):
    result = []
    for token in tokens:
        match = coordinate.fullmatch(token)
        assert match and (match[2] or match[3])
        digits = match[2] + (match[3] or "")
        if len(digits) > 18:
            return None
        result.append((int(digits), len(digits), match[1] == "-", len(match[3] or ""), int(match[4]) if match[4] else None))
    result += [(0, 0, False, 0, None)] * (3 - len(tokens))
    return len(tokens), tuple(result)

for case in vectors["cases"]:
    a = key_of(case["a"])
    b = key_of(case["b"])
    assert [a is not None, b is not None, a == b] == case["expected"], case

for cap in json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]:
    p = ticket / cap["path"]
    source = p.read_bytes()
    assert hashlib.sha256(source).hexdigest() == cap["sha256"]
    m = ifcopenshell.open(str(p))
    curve = m[vectors["curve"]]
    points = curve.Points
    assert len(points) == vectors["references"]
    exact = {}
    refs = {}
    for raw_id, args in point.findall(source.decode("utf8")):
        row = int(raw_id)
        if row >= curve.id():
            break
        tokens = [x.strip() for x in args.split(",")]
        key = key_of(tokens)
        if key is not None:
            exact.setdefault(key, row)
            refs[row] = key
    for used in points:
        assert exact[refs[used.id()]] == used.id()
    assert points[0].id() == points[-1].id()
    print(cap["path"], len(points), "references preserve the earliest exact point ID across", len(exact), "short keys")
