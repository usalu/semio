"""🧫️ Writes the region offset oracle fixture from closed-form areas; other areas are filled from the offset twin script."""
import json, math, pathlib, sys

def box(x0, y0, x1, y1): return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
def region(outer, *holes): return {"outer": outer, "holes": list(holes)}
def miter(limit=4): return {"kind": "miter", "limit": limit}
def round_(tolerance=1e-4): return {"kind": "round", "tolerance": tolerance}
def case(name, regions, distance, join, count, holes, area, tolerance, inside, outside):
    return {"name": name, "regions": regions, "distance": distance, "join": join, "expected": {"regions": count, "holes": holes, "area": area, "tolerance": tolerance}, "inside": inside, "outside": outside}
def refusal(name, distance, join, code, en, de):
    return {"name": name, "regions": [region(box(0, 0, 4, 4))], "distance": distance, "join": join, "refusal": {"code": code, "en": en, "de": de}}

bowtie = [region([[0, 0], [4, 4], [4, 0], [0, 4]])]
pair = [region(box(0, 0, 4, 4)), region(box(2, 0, 6, 4))]
spike = [region([[0, 0], [10, 0], [0, 2]])]
inradius = 4 / (2 + 2 * math.sqrt(2))
computed = json.loads(sys.argv[2]) if len(sys.argv) > 2 else {}
cases = [
    case("overlapping regions shrink as one area", pair, -1, miter(), 1, 0, 8, 1e-9, [[2, 2], [3.9, 2]], [[0.5, 2], [5.5, 2]]),
    case("overlapping regions grow as one area", pair, 1, miter(), 1, 0, 48, 1e-9, [[-0.5, -0.5], [6.5, 4.5]], [[-1.5, 2]]),
    case("regions sharing an edge shrink as one area", [region(box(0, 0, 4, 4)), region(box(4, 0, 8, 4))], -1, miter(), 1, 0, 12, 1e-9, [[4, 2]], [[0.5, 2], [4, 0.5]]),
    case("self crossing ring shrinks every lobe", bowtie, -0.25, miter(), 2, 0, 8 * (1 - 0.25 / inradius) ** 2, 1e-6, [[0.7, 2], [3.3, 2]], [[0.1, 2], [2, 2]]),
    case("self crossing ring grows every lobe", bowtie, 0.5, round_(), 1, 0, computed.get("self crossing ring grows every lobe", 0), 1e-2, [[-0.4, 2], [4.4, 2], [2, 2]], [[-0.6, 2], [4.6, 2]]),
    case("ring with a hole grows round", [region(box(0, 0, 10, 10), box(4, 4, 6, 6))], 0.5, round_(), 1, 1, 100 + 20 + math.pi / 4 - 1, 1e-2, [[-0.4, 5], [4.2, 5]], [[5, 5], [-0.4, -0.4]]),
    case("concave corner shrinks round", [region([[0, 0], [6, 0], [6, 2], [2, 2], [2, 6], [0, 6]])], -0.5, round_(), 1, 0, computed.get("concave corner shrinks round", 0), 1e-2, [[1, 1], [5, 1], [1, 5]], [[1.7, 1.7], [0.3, 3]]),
    case("corner beyond the miter limit is bevelled", spike, 0.5, miter(2), 1, 0, computed.get("corner beyond the miter limit is bevelled", 0), 1e-6, [[5, -0.4]], [[12, -0.4]]),
    case("corner within the miter limit stays sharp", spike, 0.5, miter(20), 1, 0, computed.get("corner within the miter limit stays sharp", 0), 1e-6, [[5, -0.4], [12, -0.4]], [[16, -0.4]]),
    case("wide round corners keep their tolerance", [region(box(0, 0, 2000, 2000))], 1000, round_(), 1, 0, 4000000 + 8000000 + math.pi * 1000000, 1, [[-999, 1000]], [[-800, -800]]),
    refusal("round tolerance too fine is refused", 1000000, round_(1e-9), "offset.round-tolerance-too-fine", "The tolerance is too fine for this distance; increase the tolerance or reduce the distance", "Die Toleranz ist für diesen Abstand zu fein; die Toleranz erhöhen oder den Abstand verringern"),
    refusal("round tolerance of zero is refused", 1, round_(0), "offset.round-tolerance-not-positive", "The tolerance of round corners must be greater than zero", "Die Toleranz runder Ecken muss größer als null sein"),
    refusal("miter limit below one is refused", 1, miter(0.5), "offset.miter-limit-below-one", "The miter limit must be at least 1", "Die Gehrungsgrenze muss mindestens 1 sein"),
]
pathlib.Path(sys.argv[1]).write_text(json.dumps({"cases": cases}, ensure_ascii=False, indent=1) + "\n")
