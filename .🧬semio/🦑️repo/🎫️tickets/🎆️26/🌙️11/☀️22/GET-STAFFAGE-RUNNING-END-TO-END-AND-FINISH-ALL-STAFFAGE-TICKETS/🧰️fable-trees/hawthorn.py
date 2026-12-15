"""🌸 Closes the see-through places of the hawthorn crown at 1:500 by hand (one in the middle of the side elevation and one beside it; the openings of the plan around the top mass stay, because 1:200 and 1:100 have them too and the cross-scale rule holds this scale to them): hawthorn.py hawthorn <source asset json> <target asset json>.
Each mass in `STRETCH` is stretched along one world axis (0 across, 1 up, 2 depth) so that its named reach moves out by the metres given and the opposite reach stays; no mass grows up or beyond the box of the tree. The crown outlines of the limbs these masses belong to are stated as `body` shapes of their masses; flatten.ts of the plant ticket then writes them out as paths again. Only the changed values are rewritten in the text."""
import json
import sys

import geo
from apply import dumps, span
from gaps import gaps, stretch

STRETCH = [("s2-14", 0, "max", 0.55), ("s4-6", 0, "max", 0.25), ("s2-16", 0, "min", 0.12), ("s2-3", 2, "min", 0.3)]
TEXT = {
    "en": "Crown at 1:500, closed by hand in the elevations: the 26 typified masses left one see-through place in the middle of the side elevation and one beside it, places that 1:200 covers, and the outlines of two limbs kept an inner ring. Four masses (s2-14, s4-6, s2-16 and s2-3) are stretched sideways by 0.12 to 0.55 m towards those places, none upwards and none beyond the outline of the tree; what stays open is smaller than the smallest feature of this scale (75 mm). The openings of the plan around the top mass stay: the plan of 1:200 and 1:100 has them too, and this scale agrees with them.",
    "de": "Krone in 1:500, in den Ansichten von Hand geschlossen: die 26 typisierten Massen ließen eine durchsichtige Stelle in der Mitte der Seitenansicht und eine daneben, Stellen, die 1:200 deckt, und die Umrisse zweier Äste behielten einen inneren Ring. Vier Massen (s2-14, s4-6, s2-16 und s2-3) sind seitlich um 0,12 bis 0,55 m zu diesen Stellen hin gestreckt, keine nach oben und keine über den Umriss des Baums hinaus; was offen bleibt, ist kleiner als das kleinste Merkmal dieses Maßstabs (75 mm). Die Öffnungen des Grundrisses um die Wipfelmasse bleiben: der Grundriss von 1:200 und 1:100 hat sie ebenfalls, und dieser Maßstab stimmt mit ihnen überein.",
}


def main(slug, source, target):
    assert slug == "hawthorn"
    text = open(source, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    frames = geo.rest_frames(asset)
    body = asset["volumes"]["500"]["body"]
    edits, limbs = [], set()
    for name, axis, side, by in STRETCH:
        index = next(i for i, s in enumerate(body) if s["id"] == name)
        stretch(body[index], frames[body[index]["bone"]], axis, side, by)
        limbs.add((body[index]["bone"], body[index]["material"]))
    for name in sorted({s[0] for s in STRETCH}):
        index = next(i for i, s in enumerate(body) if s["id"] == name)
        edits.append((["volumes", "500", "body", index, "vertices"], dumps(body[index]["vertices"])))
    for view in ("elevation", "front", "plan"):
        shapes = asset["representations"]["500"]["geometry"][view]
        for bone, material in sorted(limbs):
            index = next(i for i, s in enumerate(shapes) if s["id"].startswith("crown-") and s["bone"] == bone and s.get("material") == material)
            shape = {k: v for k, v in shapes[index].items() if k != "d"}
            assert shapes[index]["kind"] == "path"
            shape["kind"], shape["of"] = "body", [s["id"] for s in body if s["kind"] == "polyhedron" and s["bone"] == bone and s["material"] == material]
            shapes[index] = shape
            edits.append((["representations", "500", "geometry", view, index], dumps(shape)))
    for view in ("elevation", "front", "plan"):
        print(view, "still open:", [(round(a, 4), round(x, 2), round(y, 2)) for a, x, y, _ in gaps(asset, "500", view, 0.02)])
        for bone in sorted({s["bone"] for s in body if s["kind"] == "polyhedron"}):
            own = {"dimensions": asset["dimensions"], "rig": asset["rig"], "volumes": {"500": {"body": [s for s in body if s["kind"] == "polyhedron" and s["bone"] == bone]}}}
            rings = [(round(a, 4), round(x, 2), round(y, 2)) for a, x, y, _ in gaps(own, "500", view, 0.02)]
            if rings:
                print(view, "inner ring in the outline of", bone, rings)
    a, b = span(text, 0, ["asset", "volumes", "500", "decisions"])
    assert text[b - 1] == "]"
    pieces = [(b - 1, b - 1, "," + dumps(TEXT))]
    for path, new in edits:
        a, b = span(text, 0, ["asset", *path])
        pieces.append((a, b, new))
    for a, b, new in sorted(pieces, reverse=True):
        text = text[:a] + new + text[b:]
    asset["volumes"]["500"]["decisions"].append(TEXT)
    assert json.loads(text)["asset"] == asset
    open(target, "w", encoding="utf-8").write(text)
    print(f"hawthorn: {len(pieces)} values written")


if __name__ == "__main__":
    main(*sys.argv[1:])
