# /// script
# requires-python = ">=3.12"
# dependencies = ["ezdxf==1.4.5"]
# ///
"""🔮️ Reads DXF drawings with ezdxf, audits them and prints what they hold, one summary per file."""

import json
import sys

import ezdxf

VERTEX_LIMIT = 12


def near(value):
    return round(value, 2) + 0.0


def outline(points):
    """📐️ Every vertex of a short outline, else its bounding box and area."""
    if len(points) <= VERTEX_LIMIT:
        return [[near(x), near(y)] for x, y in points]
    xs, ys = [x for x, _ in points], [y for _, y in points]
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1])) / 2
    return {"box": [near(min(xs)), near(min(ys)), near(max(xs)), near(max(ys))], "area": round(abs(area))}


def paint(entity):
    dxf = entity.dxf
    found = {"type": entity.dxftype(), "layer": dxf.layer}
    found |= {"color": "#%06x" % dxf.true_color} if dxf.hasattr("true_color") else {"aci": dxf.color}
    if dxf.hasattr("transparency"):
        found["opacity"] = near(1 - ezdxf.colors.transparency2float(dxf.transparency))
    return found


def entity(item):
    found = paint(item)
    if found["type"] == "HATCH":
        found["solid"] = item.dxf.solid_fill == 1
        found["loops"] = [{"hole": not path.path_type_flags & 1, "points": outline([(v[0], v[1]) for v in path.vertices])} for path in item.paths]
        return found
    found |= {"linetype": item.dxf.linetype, "lineweight": item.dxf.lineweight, "closed": item.closed}
    found["points"] = outline([(x, y) for x, y in item.get_points("xy")])
    return found


def summary(path):
    document = ezdxf.readfile(path)
    audit = document.audit()
    used = {item.dxf.layer for item in document.modelspace()}
    return {
        "audit": [problem.message for problem in audit.errors + audit.fixes],
        "version": document.dxfversion,
        "units": document.units,
        "sheet": [near(value) for value in document.header["$LIMMAX"][:2]],
        "layers": {layer.dxf.name: {"off": layer.is_off(), "linetype": layer.dxf.linetype} for layer in document.layers if layer.dxf.name in used},
        "linetypes": {line.dxf.name: [near(tag.value) for tag in line.pattern_tags.tags if tag.code == 49] for line in document.linetypes if line.dxf.name.startswith("DASHED")},
        "entities": [entity(item) for item in document.modelspace()],
    }


if __name__ == "__main__":
    if sys.argv[1] == "--polyline-flags":
        drawing = ezdxf.readfile(sys.argv[2])
        audit = drawing.audit()
        json.dump({"flags": [line.dxf.flags for line in drawing.modelspace().query("LWPOLYLINE")], "audit": len(audit.errors) + len(audit.fixes)}, sys.stdout)
    elif sys.argv[1] == "--clip-error":
        import math
        drawing = ezdxf.readfile(sys.argv[2])
        hatch = next(iter(drawing.modelspace().query("HATCH")))
        points = list(hatch.paths[0].vertices)
        center, radius = 4000, 4000
        error = max(radius - math.hypot((a[0] + b[0]) / 2 - center, (a[1] + b[1]) / 2 - center) for a, b in zip(points, points[1:] + points[:1]))
        json.dump({"error": error, "audit": len(drawing.audit().errors)}, sys.stdout)
    else:
        json.dump([summary(path) for path in sys.argv[1:]], sys.stdout, ensure_ascii=False, indent=1)
