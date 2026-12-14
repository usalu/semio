"""🍒 Binds the typified 1:500 crown of the rowan to the leader, as this scale binds its crown (it has no limbs in the body, so a mass on a foliage bone would hang on a joint whose wood is not there): rowan.py rowan <typified asset json> <target asset json>.
The source is the catalog file after typify.ts of the plant ticket (`--scales 500`): 39 masses typified from the 61 of 1:200, drawn as `body` shapes per limb. Every crown mass and berry corymb is restated in the frame of the leader and every crown outline is bound to the leader; flatten.ts then writes the outlines out as paths. The decision that still describes ten ellipsoids is taken out and the crown decision of typify.ts is written by hand."""
import json
import sys

import geo
from apply import dumps, span

CROWN = {
    "en": "Crown at 1:500: the crown of 1:200 typified, not drawn anew, so that every scale shows the same tree. Its 61 crown masses (49 of foliage and the twelve berry corymbs) stay where they are; 22 times two neighbours on the same limb whose common convex envelope bulges at most 375 mm beyond them (5 smallest features) became that envelope, which leaves 39 masses, each faceted anew at its outline corners in the three views; four masses that then hung free of the rest are drawn out on the side that faces their nearest neighbour, by at most 273 mm, until the two touch; one transpiration outlet whose centre lay outside this crown is set onto the nearest crown mass, 1026 mm away. All 39 masses are bound to the leader, as this scale binds its crown: its body has no limbs, so a mass on a foliage bone would hang on a joint whose wood is not there. The drawing shows the masses as the outline of the body (one shape per limb and foliage region). The ten bounding ellipsoids this scale had before read as stacked ovals beside the lobed crown of 1:200.",
    "de": "Krone in 1:500: die Krone von 1:200 typisiert, nicht neu gezeichnet, damit jeder Maßstab denselben Baum zeigt. Ihre 61 Kronenmassen (49 Laubmassen und die zwölf Beerendolden) bleiben an ihrem Ort; 22-mal wurden zwei Nachbarn am selben Ast, deren gemeinsame konvexe Hülle höchstens 375 mm über sie hinausragt (5 kleinste Merkmale), zu dieser Hülle, es bleiben 39 Massen, jede an ihren Umrissecken in den drei Ansichten neu facettiert; vier Massen, die danach frei hingen, sind auf der Seite ihres nächsten Nachbarn um höchstens 273 mm ausgezogen, bis sich beide berühren; ein Transpirationsauslass, dessen Mitte außerhalb dieser Krone lag, sitzt auf der nächsten Kronenmasse, 1026 mm entfernt. Alle 39 Massen sind an den Leittrieb gebunden, wie dieser Maßstab seine Krone bindet: sein Körper hat keine Äste, eine Masse an einem Laubknochen hinge also an einem Gelenk, dessen Holz fehlt. Die Zeichnung zeigt die Massen als Umriss des Körpers (eine Form je Ast und Laubregion). Die zehn Hüllellipsoide, die dieser Maßstab zuvor hatte, wirkten neben der gelappten Krone von 1:200 wie gestapelte Ovale.",
}


def main(slug, source, target):
    assert slug == "rowan"
    text = open(source, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    frames = geo.rest_frames(asset)
    home = frames["leader"]
    volume = asset["volumes"]["500"]
    edits = []
    leaves = berries = 0
    for index, solid in enumerate(volume["body"]):
        if solid["kind"] != "polyhedron":
            continue
        assert "transform" not in solid and solid["bone"].startswith("fol-")
        leaves += solid["material"] == "rowan-leaf-sun"
        berries += solid["material"] == "rowan-berry"
        frame = frames[solid["bone"]]
        solid["vertices"] = [[round(c, 5) for c in geo.to_local(home, geo.to_world(frame, p))] for p in solid["vertices"]]
        solid["bone"] = "leader"
        edits.append((["volumes", "500", "body", index, "vertices"], dumps(solid["vertices"])))
        edits.append((["volumes", "500", "body", index, "bone"], '"leader"'))
    assert (leaves, berries) == (27, 12), (leaves, berries)
    for view in ("elevation", "front", "plan"):
        for index, shape in enumerate(asset["representations"]["500"]["geometry"][view]):
            if shape["kind"] == "body":
                assert shape["bone"].startswith("fol-")
                shape["bone"] = "leader"
                edits.append((["representations", "500", "geometry", view, index, "bone"], '"leader"'))
    decisions = volume["decisions"]
    assert decisions[-2]["en"].startswith("Crown volume at 1:500: the ten") and decisions[-1]["en"].startswith("Crown at 1:500: the crown of 1:200 typified"), [d["en"][:30] for d in decisions]
    del decisions[-2]
    decisions[-1] = CROWN
    edits.append((["volumes", "500", "decisions"], dumps(decisions)))
    pieces = [(*span(text, 0, ["asset", *path]), new) for path, new in edits]
    for a, b, new in sorted(pieces, reverse=True):
        text = text[:a] + new + text[b:]
    assert json.loads(text)["asset"] == asset
    open(target, "w", encoding="utf-8").write(text)
    print(f"rowan: {len(pieces)} values written, {leaves} leaf masses and {berries} corymbs bound to the leader")


if __name__ == "__main__":
    main(*sys.argv[1:])
