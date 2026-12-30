#!/usr/bin/env python3
"""📏 Read-only label audit for the single-family house staffage assets (floor-plan room titles at 1:50 and 1:100)."""

import json
import re
import sys
from pathlib import Path

from shapely import affinity, make_valid
from shapely.geometry import Point, Polygon, box

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[7]
HOUSES = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog" / "🏠️houses"
OUT = TICKET / "audit-labels.md"
SCALES = ("50", "100")
MIN_PAPER_MM = 1.8
ALLOWED_EQUAL = {"wc", "pool", "loggia", "office", "sauna", "studio", "lounge", "gym", "carport", "garage"}
AREA_RE = re.compile(r"(\d+(?:[.,]\d+)?)\s*m²")


def polygon(points):
    return make_valid(Polygon(points))


def text_box(shape, scale):
    size_m = shape["sizeMm"] * scale / 1000
    chars = len(shape["text"]["en"])
    width = 0.5 * size_m * chars
    x, y = shape["x"], shape["y"]
    x0 = {"start": x, "end": x - width}.get(shape.get("anchor"), x - width / 2)
    rect = box(x0, y - size_m / 2, x0 + width, y + size_m / 2)
    rot = shape.get("rotationDeg")
    return affinity.rotate(rect, rot, origin=(x, y)) if rot else rect, size_m


def area_value(text):
    m = AREA_RE.search(text)
    return (float(m.group(1).replace(",", ".")), len(re.split(r"[.,]", m.group(1))[1]) if re.search(r"[.,]", m.group(1)) else 0) if m else None


def floor_plan(asset, storey_id, scale):
    for d in asset["representations"][scale]["drawings"]:
        if d["kind"] == "floor-plan" and d.get("storey") == storey_id:
            return d
    return None


def match_title(texts, room):
    names = [t for t in texts if t["text"].get("en") == room["title"]["en"] or t["text"].get("de") == room["title"]["de"]]
    inside = [t for t in names if polygon(room["outline"]).contains(Point(t["x"], t["y"]))]
    return (inside or names or [None])[0]


def match_area(texts, room, title):
    cands = []
    for t in texts:
        val = area_value(t["text"].get("en", ""))
        if val is not None and abs(val[0] - room["areaM2"]) <= 0.5 * 10 ** -val[1] + 1e-9:
            cands.append(t)
    if not cands or title is None:
        return cands[0] if cands else None
    return min(cands, key=lambda t: (t["x"] - title["x"]) ** 2 + (t["y"] - title["y"]) ** 2)


def audit_house(path):
    asset = json.loads(path.read_text(encoding="utf-8"))["asset"]
    rows, storey_rows = [], []
    for storey in asset["building"]["storeys"]:
        layout = storey["layout"]
        fixtures = [(f["id"], polygon(f["outline"])) for f in layout.get("fixtures", []) if f.get("outline")]
        for room in layout["rooms"]:
            room_poly = polygon(room["outline"])
            rows_by_scale = {}
            for scale in SCALES:
                d = floor_plan(asset, storey["id"], scale)
                texts = [g for g in d["geometry"] if g.get("kind") == "text"] if d else []
                title = match_title(texts, room)
                area = match_area(texts, room, title)
                row = {"house": path.parent.name, "storey": storey["id"], "scale": f"1:{scale}", "room": room["id"],
                       "title_en": room["title"]["en"], "title_de": room["title"]["de"], "areaM2": room["areaM2"]}
                row["title_found"] = title is not None
                row["area_found"] = area is not None
                row["area_text"] = area["text"]["en"] if area else "-"
                if title is None:
                    row.update(anchor_in=False, box_in=False, overlaps="-", paper_mm=None, model_m=None, chars=0)
                else:
                    bx, size_m = text_box(title, int(scale))
                    row["anchor_in"] = room_poly.contains(Point(title["x"], title["y"]))
                    row["box_in"] = room_poly.contains(bx)
                    hits = [fid for fid, fp in fixtures if bx.intersection(fp).area > 1e-9]
                    row["overlaps"] = ",".join(hits) if hits else "none"
                    row["paper_mm"] = title["sizeMm"]
                    row["model_m"] = round(size_m, 4)
                    row["chars"] = len(title["text"]["en"])
                    row["title_text_de"] = title["text"].get("de")
                rows_by_scale[scale] = row
                rows.append(row)
            a, b = rows_by_scale["50"], rows_by_scale["100"]
            storey_rows.append({"house": path.parent.name, "storey": storey["id"], "room": room["id"],
                                "same_title_50_100": a["title_found"] and b["title_found"],
                                "same_area_50_100": a["area_text"] == b["area_text"] and a["area_text"] != "-"})
    return rows, storey_rows


def lang_check(room):
    en, de = room["title"].get("en", "").strip(), room["title"].get("de", "").strip()
    if not en or not de:
        return "missing"
    if en == de:
        return "equal-allowed" if en.lower() in ALLOWED_EQUAL else "equal-NOT-allowed"
    return "ok"


def main():
    all_rows, all_storey, lang_rows = [], [], []
    for path in sorted(HOUSES.glob("*/🔣️.json")):
        rows, srows = audit_house(path)
        all_rows += rows
        all_storey += srows
        asset = json.loads(path.read_text(encoding="utf-8"))["asset"]
        for s in asset["building"]["storeys"]:
            for r in s["layout"]["rooms"]:
                lang_rows.append({"house": path.parent.name, "storey": s["id"], "room": r["id"],
                                  "en": r["title"].get("en"), "de": r["title"].get("de"), "check": lang_check(r)})

    lines = ["# 📏 Label audit: single-family houses", "",
             "Scales 1:50 and 1:100. Paper size = `sizeMm` (identical at both scales, so already paper mm). "
             "Model size in m = `sizeMm` x scale / 1000. Text box: width = 0.5 x size x characters, height = size, "
             "anchored by `anchor` (start/middle/end) at (x, y), vertically centred on y, rotated by `rotationDeg` about the anchor.", "",
             "Data notes: text shapes carry no size in metres (only `sizeMm`); no `dimension` shapes exist in any floor-plan geometry "
             "(only path, poly, text), so dimension keys could not be printed. Room titles are matched to layout rooms by EN or DE text on the storey's floor plan.", ""]

    lines += ["## Summary per house and scale", "",
              "| house | scale | rooms | title missing | anchor outside room | box outside room | box overlaps fixture | paper < 1.8 mm |",
              "|---|---|---|---|---|---|---|---|"]
    for house in sorted({r["house"] for r in all_rows}):
        for scale in SCALES:
            rs = [r for r in all_rows if r["house"] == house and r["scale"] == f"1:{scale}"]
            lines.append(f"| {house} | 1:{scale} | {len(rs)} | {sum(not r['title_found'] for r in rs)} | "
                         f"{sum(r['title_found'] and not r['anchor_in'] for r in rs)} | "
                         f"{sum(r['title_found'] and not r['box_in'] for r in rs)} | "
                         f"{sum(r['overlaps'] not in ('none', '-') for r in rs)} | "
                         f"{sum(r['title_found'] and r['paper_mm'] < MIN_PAPER_MM for r in rs)} |")

    lines += ["", "## Room titles and areas at 1:50 and 1:100", "",
              "| house | storey | room | title 1:50 | title 1:100 | area text 1:50 | area text 1:100 | same title | same area |",
              "|---|---|---|---|---|---|---|---|---|"]
    for s in all_storey:
        r50 = next(r for r in all_rows if r["house"] == s["house"] and r["storey"] == s["storey"]
                   and r["room"] == s["room"] and r["scale"] == "1:50")
        r100 = next(r for r in all_rows if r["house"] == s["house"] and r["storey"] == s["storey"]
                    and r["room"] == s["room"] and r["scale"] == "1:100")
        lines.append(f"| {s['house']} | {s['storey']} | {s['room']} | {r50['title_en'] if r50['title_found'] else 'MISSING'} | "
                     f"{r100['title_en'] if r100['title_found'] else 'MISSING'} | {r50['area_text']} | {r100['area_text']} | "
                     f"{'yes' if s['same_title_50_100'] else 'no'} | {'yes' if s['same_area_50_100'] else 'no'} |")

    lines += ["", "## Room title text details", "",
              "| house | storey | scale | room | title EN | anchor in room | box in room | overlapping fixtures | paper mm | model m | chars |",
              "|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in all_rows:
        if not r["title_found"]:
            lines.append(f"| {r['house']} | {r['storey']} | {r['scale']} | {r['room']} | {r['title_en']} | MISSING | - | - | - | - | - |")
            continue
        lines.append(f"| {r['house']} | {r['storey']} | {r['scale']} | {r['room']} | {r['title_en']} | "
                     f"{'yes' if r['anchor_in'] else 'NO'} | {'yes' if r['box_in'] else 'NO'} | {r['overlaps']} | "
                     f"{r['paper_mm']} | {r['model_m']} | {r['chars']} |")

    lines += ["", "## English and German titles", "",
              "| house | storey | room | EN | DE | check |", "|---|---|---|---|---|---|"]
    for r in lang_rows:
        lines.append(f"| {r['house']} | {r['storey']} | {r['room']} | {r['en']} | {r['de']} | {r['check']} |")
    lines.append("")
    OUT.write_text("\n".join(lines), encoding="utf-8")

    counts = {}
    for h in sorted({r["house"] for r in all_rows}):
        counts[h] = {
            "rooms": sum(r["scale"] == "1:50" for r in all_rows if r["house"] == h),
            "missing": sum(not r["title_found"] for r in all_rows if r["house"] == h),
            "anchor_out": sum(r["title_found"] and not r["anchor_in"] for r in all_rows if r["house"] == h),
            "box_out": sum(r["title_found"] and not r["box_in"] for r in all_rows if r["house"] == h),
            "overlap": sum(r["overlaps"] not in ("none", "-") for r in all_rows if r["house"] == h),
            "small": sum(r["title_found"] and r["paper_mm"] < MIN_PAPER_MM for r in all_rows if r["house"] == h),
        }
    json.dump(counts, sys.stdout, indent=1, ensure_ascii=False)
    print()
    print("lang:", {k: sum(r["check"] == k for r in lang_rows) for k in ("ok", "missing", "equal-allowed", "equal-NOT-allowed")})
    print("written:", OUT)


if __name__ == "__main__":
    main()
