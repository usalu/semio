"""🧰️ Bench of batch b02 (pigeon, red-fox, red-squirrel): serialises the hand-typed loft sections of a per-asset sheet (`🧰️<slug>.py`) and replaces the text of ONE
`"<scale>": {...}` object of `asset.representations` in the asset file. Nothing here derives a form: every number is typed in the sheet beside this file, in the
frame of the bone the part hangs on (u along the bone, v its normal, w lateral, metres). The file is read right before it is written and only the lines of that one
object change.

Usage in a sheet: `d = Drawing("🐕️animals/pigeon", 500)`, `d.part(...)` per mass, `d.write(pens, decisions)`.
"""
import json
import math
import os

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
RANGE = {200: (150, 350), 500: (350, 1000)}
VIEWS = ("elevation", "front", "plan")


def text(en, de):
    return {"en": en, "de": de}


def unit(q):
    n = math.sqrt(sum(v * v for v in q))
    return [round(v / n, 5) for v in q]


def mirrored(q):
    """The section frame of the part on the other side of the centre plane (w negated)."""
    return (-q[0], -q[1], q[2], q[3])


class Drawing:
    def __init__(self, slug, scale):
        self.slug, self.scale = slug, int(scale)
        self.views = {view: [] for view in VIEWS}

    def part(self, id, bone, tone, region, rows, z, q=None, e=2, filled=True, pen=None, material=None, far=False):
        """One mass as a loft: rows of (u, v, w, rx, ry[, q]); `q` is the frame of every section that states none; `z` the paint order (elevation, front, plan); `far` mirrors a part typed for the near side."""
        sections = []
        for row in rows:
            u, v, w, rx, ry = row[:5]
            rot = row[5] if len(row) > 5 else q
            if far:
                w, rot = -w, (None if rot is None else mirrored(rot))
            section = {"at": [u, v, w], "rx": rx, "ry": ry}
            if e != 2:
                section["exponent"] = e
            if rot is not None:
                section["rotation"] = unit(rot)
            sections.append(section)
        for view, order in zip(VIEWS, z):
            shape = {"id": id, "bone": bone, "role": "body", "z": order, "filled": filled, "tone": tone}
            if isinstance(region, (list, tuple)):
                shape["regions"] = list(region)
            else:
                shape["region"] = region
            if material:
                shape["material"] = material
            if pen is not None:
                shape["penMm"] = pen
            shape["kind"] = "loft"
            shape["sections"] = sections
            self.views[view].append(shape)

    def serialise(self, pens, decisions):
        j = lambda value: json.dumps(value, ensure_ascii=False)
        lo, hi = RANGE[self.scale]
        lines = ['      "%d": {' % self.scale, '        "status": "authored",', '        "denominator": %d,' % self.scale, '        "validRange": {"minDenominator": %d, "maxDenominator": %d},' % (lo, hi), '        "pens": %s,' % j(pens), '        "hatches": [],', '        "geometry": {']
        for i, view in enumerate(VIEWS):
            shapes = sorted(self.views[view], key=lambda s: s["z"])
            lines.append('          "%s": [' % view)
            lines += ["            " + j(shape) + ("," if n < len(shapes) - 1 else "") for n, shape in enumerate(shapes)]
            lines.append("          ]" + ("," if i < 2 else ""))
        lines += ["        },", '        "decisions": {']
        keys = list(decisions)
        lines += ['          "%s": %s%s' % (key, j(decisions[key]), "," if n < len(keys) - 1 else "") for n, key in enumerate(keys)]
        lines += ["        }", "      }"]
        return lines

    def write(self, pens, decisions):
        path = os.path.join(CATALOG, self.slug, "🔣️.json")
        new = self.serialise(pens, decisions)
        with open(path, encoding="utf8") as file:
            lines = file.read().split("\n")
        start = lines.index('    "representations": {')
        first = next(i for i in range(start, len(lines)) if lines[i] == '      "%d": {' % self.scale)
        last = next(i for i in range(first, len(lines)) if lines[i] in ("      }", "      },"))
        new[-1] = lines[last]
        lines[first:last + 1] = new
        json.loads("\n".join(lines))
        with open(path, "w", encoding="utf8") as file:
            file.write("\n".join(lines))
        print(self.slug, "1:%d" % self.scale, {view: len(shapes) for view, shapes in self.views.items()}, "lines", first + 1, "to", first + len(new))


def _number(value):
    return ("%.5f" % value).rstrip("0").rstrip(".") if abs(value) >= 5e-6 else "0"


def thicken(slug, scale, table):
    """🦴️ Thickens named solids of `volumes[scale]` to the smallest feature the scale can carry (the validator `volumes-feature` asks it once the scale is drawn).

    `table` maps (list, id) to (millimetres, stretch): both section widths of a loft grow by one factor each until the widest section measures the given
    millimetres (the taper stays), `stretch` multiplies the distances of the section centres from their middle (1 keeps the path); an ellipsoid gets the
    radius as its least radius. Only the number lines of those solids are rewritten; a solid that is already thick enough stays as it is."""
    path = os.path.join(CATALOG, slug, "🔣️.json")
    lines = open(path, encoding="utf8").read().split("\n")
    asset = json.loads("\n".join(lines))["asset"]
    start = lines.index('    "volumes": {')
    start = lines.index('      "%d": {' % scale, start)
    changed = []
    for (name, ident), (mm, stretch) in table.items():
        first = lines.index('        "%s": [' % name, start)
        at = lines.index('            "id": "%s",' % ident, first)
        solid = next(s for s in asset["volumes"][str(scale)][name] if s.get("id") == ident)
        target = mm / 2000
        if solid["kind"] == "ellipsoid":
            row = lines.index('            "radii": [', at)
            radii = [max(r, target) for r in solid["radii"]]
            if radii != solid["radii"]:
                for i, r in enumerate(radii):
                    lines[row + 1 + i] = "              " + _number(r) + ("," if i < 2 else "")
                changed.append(ident)
            continue
        sections = solid["sections"]
        fx = max(1, target / max(s["rx"] for s in sections))
        fy = max(1, target / max(s["ry"] for s in sections))
        middle = [sum(s["at"][i] for s in sections) / len(sections) for i in range(3)]
        if fx == 1 and fy == 1 and stretch == 1:
            continue
        row = at
        for s in sections:
            row = lines.index('                "at": [', row)
            for i in range(3):
                lines[row + 1 + i] = "                  " + _number(middle[i] + (s["at"][i] - middle[i]) * stretch) + ("," if i < 2 else "")
            assert lines[row + 5].startswith('                "rx": ') and lines[row + 6].startswith('                "ry": '), lines[row + 5]
            lines[row + 5] = '                "rx": %s,' % _number(s["rx"] * fx)
            lines[row + 6] = '                "ry": %s,' % _number(s["ry"] * fy)
            row += 7
        changed.append(ident)
    out = "\n".join(lines)
    json.loads(out)
    open(path, "w", encoding="utf8").write(out)
    print(slug, "1:%d thickened" % scale, len(changed), "solids")
