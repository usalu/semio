"""🔮️ Independent oracle of the DXF sheet export (standard library only; ezdxf is used in addition when it is installed): it clips the fixture paths by dense sampling, checks the paper placement and audits DXF files by reading their group codes."""

import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
STEPS = 20000


def segment(a, b, bulge):
    """📐️ Dense points of one segment; an arc is built from its sagitta and three-point circle."""
    ax, ay, bx, by = a[0], a[1], b[0], b[1]
    if not bulge:
        return [(ax + (bx - ax) * i / STEPS, ay + (by - ay) * i / STEPS) for i in range(STEPS + 1)]
    mx, my, dx, dy = (ax + bx) / 2, (ay + by) / 2, bx - ax, by - ay
    px, py = mx + dy * bulge / 2, my - dx * bulge / 2
    d = 2 * (ax * (by - py) + bx * (py - ay) + px * (ay - by))
    sq = lambda x, y: x * x + y * y
    cx = (sq(ax, ay) * (by - py) + sq(bx, by) * (py - ay) + sq(px, py) * (ay - by)) / d
    cy = (sq(ax, ay) * (px - bx) + sq(bx, by) * (ax - px) + sq(px, py) * (bx - ax)) / d
    radius, start, sweep = math.hypot(ax - cx, ay - cy), math.atan2(ay - cy, ax - cx), 4 * math.atan(bulge)
    return [(cx + radius * math.cos(start + sweep * i / STEPS), cy + radius * math.sin(start + sweep * i / STEPS)) for i in range(STEPS + 1)]


def path(vertices, closed):
    count = len(vertices) if closed else len(vertices) - 1
    return [segment(vertices[i], vertices[(i + 1) % len(vertices)], vertices[i][2]) for i in range(count)]


def length(points):
    return sum(math.dist(p, q) for p, q in zip(points, points[1:]))


def clip(vertices, closed, window):
    """✂️ The runs of samples inside the window."""
    eps = 1e-9
    inside = lambda p: window["min_x"] - eps <= p[0] <= window["max_x"] + eps and window["min_y"] - eps <= p[1] <= window["max_y"] + eps
    runs, run, outside = [], [], False
    for part in path(vertices, closed):
        for p in part:
            if inside(p):
                run.append(p)
            else:
                outside = True
                if run:
                    runs.append(run)
                    run = []
    if run:
        runs.append(run)
    if closed and outside and len(runs) > 1 and math.dist(runs[-1][-1], runs[0][0]) < 1e-6:
        runs[0] = runs.pop() + runs[0]
    return runs, closed and not outside


def check_fixture():
    doc = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))
    for case in doc["cases"]:
        runs, whole = clip(case["vertices"], case["closed"], doc["window"])
        assert len(runs) == len(case["pieces"]) or whole and len(case["pieces"]) == 1, (case["name"], len(runs))
        expected = sorted(case["pieces"], key=lambda piece: piece["vertices"][0][:2])
        runs.sort(key=lambda run: (round(run[0][0], 3), round(run[0][1], 3)))
        for piece, run in zip(expected, runs):
            assert piece["closed"] == whole, case["name"]
            drawn = sum(length(part) for part in path(piece["vertices"], piece["closed"]))
            assert abs(drawn - length(run)) < 2e-2, (case["name"], drawn, length(run))
            if not whole:
                assert math.dist(run[0], piece["vertices"][0][:2]) < 2e-3 and math.dist(run[-1], piece["vertices"][-1][:2]) < 2e-3, (case["name"], run[0], run[-1])
    place = doc["placement"]
    for point in place["points"]:
        x = place["window"]["x"] + (point["view"][0] - place["map"]["min_x"]) * place["map"]["mm"]
        y = place["sheet_height"] - (place["window"]["y"] + (place["map"]["max_y"] - point["view"][1]) * place["map"]["mm"])
        assert [x, y] == point["dxf"], point
    return len(doc["cases"])


def audit(text):
    """🔍️ The structural audit of an R12 DXF text: paired group codes, sections, declared layers and line types, closed polyline records."""
    lines = text.split("\n")
    if lines and not lines[-1]:
        lines.pop()
    assert len(lines) % 2 == 0, "group codes and values come in pairs"
    pairs = [(int(code), value.rstrip("\r")) for code, value in zip(lines[::2], lines[1::2])]
    assert pairs[-1] == (0, "EOF")
    records, section = [], None
    for code, value in pairs[:-1]:
        if code == 0:
            records.append((section, value, []))
        elif code == 2 and records and records[-1][1] == "SECTION" and not records[-1][2]:
            section = value
            records[-1][2].append((code, value))
        else:
            records[-1][2].append((code, value))
        if code == 0 and value == "ENDSEC":
            section = None
    names = lambda kind: {dict(codes)[2] for _, name, codes in records if name == kind and 2 in dict(codes)}
    layers, linetypes, open_polyline, entities = names("LAYER"), names("LTYPE"), False, 0
    for where, name, codes in records:
        values = dict(codes)
        if name == "LAYER":
            assert values[6] in linetypes, values
        if where != "ENTITIES" or name == "ENDSEC":
            continue
        entities += 1
        if name in ("LINE", "TEXT", "POLYLINE"):
            assert values[8] in layers, (name, values[8])
        assert values.get(6, "CONTINUOUS") in linetypes
        if name == "POLYLINE":
            assert not open_polyline
            open_polyline = True
        elif name == "SEQEND":
            assert open_polyline
            open_polyline = False
        elif name == "VERTEX":
            assert open_polyline
        if name == "TEXT" and values.get(72, "0").strip() != "0":
            assert 11 in values and 21 in values, "an aligned text needs its alignment point"
    assert not open_polyline and entities > 0
    return entities


if __name__ == "__main__":
    print(f"fixture: {check_fixture()} cases agree")
    files = [pathlib.Path(arg) for arg in sys.argv[1:]] or sorted((HERE.parent / "🏠️room").glob("*.dxf"))
    for file in files:
        print(f"{file.name}: {audit(file.read_text(encoding='utf-8', errors='replace'))} entity records")
        try:
            import ezdxf
        except ImportError:
            continue
        report = ezdxf.readfile(file).audit()
        assert not report.errors, report.errors
    if not files:
        print("no DXF file to audit yet (bless the room export first)")
