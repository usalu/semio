"""❄️ Retro: two used active chilled beams stacked face up on orange bearers, long teal troughs with a mustard coil under dark fin slits, the open front plate standing behind as a cream pegboard in a mustard frame, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-active-chilled-beam.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, VIEWS, arc, blob, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-active-chilled-beam", "🧱️components/used-active-chilled-beam"
PAINT, PERF, GALV, ZINC, FIN, COPPER, CAP, EPDM, TAPE, ALU, WOOD, FOAM = "painted-steel", "perforated-steel", "galvanised-steel", "zinc-plated-steel", "aluminium-fin", "copper", "cap-plastic", "epdm", "aluminium-tape", "aluminium", "softwood", "pe-foam"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
BEAMS = (("a", "beam-a"), ("b", "beam-b"))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used active chilled beam: two long teal troughs with cut back edges face up on orange bearers and cream foam, a mustard coil with dark fin slits between two orange guide sheets, a round mustard spigot with a black mouth, copper stubs in burnt orange, and the hinged front plate as a cream pegboard with black dots and slots in a mustard frame.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten aktiven Kühlbalkens gezeichnet: zwei lange petrolfarbene Tröge mit gebrochenen Rückenkanten, Sichtseite oben, auf orangen Lagerhölzern und cremefarbenem Schaum, ein senfgelbes Register mit dunklen Lamellenschlitzen zwischen zwei orangen Leitblechen, ein runder senfgelber Stutzen mit schwarzer Öffnung, Kupferstutzen in Gebranntorange und die Klappblende als cremefarbene Lochplatte mit schwarzen Punkten und Schlitzen in senfgelbem Rahmen."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def rect(a0, a1, b0, b1):
    """▭️ Four corners of a rectangle."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def rings(outlines):
    """🧵️ One path of several closed outlines."""
    return " ".join("M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in ring) + " Z" for ring in outlines)


def block(f, id, bone, profile, z0, z1, ink, material, role="body", views=VIEWS, lay=(None, None, None), holes=(), **kw):
    """🧱️ A section in the frame of its bone (ahead, up) swept along the beam between two lateral positions; `lay` overrides the paint order per view."""
    ox, oy, _ = f.rest[bone]["o"]
    natural = order(z0, ox + max(p[0] for p in profile), oy + max(p[1] for p in profile))
    z = tuple(n if l is None else l for n, l in zip(natural, lay))
    if not holes:
        f.slab(id, bone, profile, z0, z1, ink, material, z, role=role, world=False, views=views, **kw)
        return
    f.slab(id, bone, profile, z0, z1, ink, material, z, role=role, world=False, views=views, d3=False, **kw)
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts(profile), "plane": "xy", "from": kit.r5(z0), "to": kit.r5(z1), "holes": [pts(h) for h in holes]})


def leaf(f, id, bone, outline, u0, u1, ink, material, role="body"):
    """🍃️ A flat patch on the left flank of a beam: outline (up, along the beam) in the bone frame."""
    f.shape(VIEWS, {**f.base(id, bone, ink, order(min(w for _, w in outline), u1, f.rest[bone]["o"][1] + max(v for v, _ in outline)), role), "kind": "poly", "points": pts(outline, kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": kit.r5(u0), "z1": kit.r5(u1)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts(outline), "plane": "yz", "from": kit.r5(u0), "to": kit.r5(u1)})


def pipe(f, id, bone, cx, cy, r, bore, z0, z1, ink, material, n, near=None, role="body"):
    """🪈️ A round part lying along the beam about (cx, cy) of the bone frame, hollow when `bore` is set."""
    ox, oy, _ = f.rest[bone]["o"]
    z = order(z0 if near is None else near, ox + cx + r, oy + cy + r)
    ring = arc(cx, cy, r, r, n=n)
    base = {**f.base(id, bone, ink, z, role), "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}
    solid = {"kind": "poly", "points": pts(ring, kit.r4), "closed": True}
    f.shape(("elevation",), {**base, **({"kind": "path", "d": rings([ring, list(reversed(arc(cx, cy, bore, bore, n=n)))])} if bore else solid)})
    f.shape(("front", "plan"), {**base, **solid})
    profile = [(z0, bore), (z0, r), (z1, r), (z1, bore), (z0, bore)] if bore else [(z0, 0), (z0, r), (z1, r), (z1, 0)]
    f.solid(id, "revolve", bone, ink, material, role, {"profile": pts(profile), "axis": [0, 0, 1], "origin": [cx, cy, 0]})


def comb(f, id, bone, outline, count, step, v0, v1, ink, material, z, role="texture", views=("front", "plan")):
    """🪮️ Equal level outlines (ahead, along the beam) in a row: one shape of many figures, one repeated solid."""
    figures = [[(u + step[0] * i, w + step[1] * i) for u, w in outline] for i in range(count)]
    f.shape(views, {**f.base(id, bone, ink, z, role), "kind": "path", "d": rings(figures), "solid": {"kind": "extruded", "sweep": "v", "z0": kit.r5(v0), "z1": kit.r5(v1)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts([(w, u) for u, w in outline]), "plane": "zx", "from": kit.r5(v0), "to": kit.r5(v1), "repeat": {"count": count, "translation": [step[0], 0, step[1]]}})


class Plate:
    """🚪️ The front plate of one beam: outlines (across from the hinge, along the beam) and heights from the room face; fixed in the lower beam, on its own hinge bone at the upper one."""

    def __init__(self, f, k):
        self.f, self.k = f, k
        self.bone, self.du, self.dv = ("beam-a", -.27, .105) if k == "a" else ("plate-b", 0, 0)

    def rank(self, i):
        return (3.497, .2 + i * .001, .29 + i * .001) if self.k == "a" else (3.497, -.3 + i * .001, 1.2 + i * .001)

    def pane(self, name, outline, v0, v1, ink, i, role="body", views=VIEWS, holes=(), material=PERF):
        f, shift = self.f, lambda ring: [(u + self.du, w) for u, w in ring]
        v0, v1 = v0 + self.dv, v1 + self.dv
        f.board(f"{self.k}-{name}", self.bone, shift(outline), v0, v1, ink, material, self.rank(i), role=role, views=views, d3=False)
        f.solid(f"{self.k}-{name}", "extrude", self.bone, ink, material, role, {"profile": pts([(w, u) for u, w in shift(outline)]), "plane": "zx", "from": kit.r5(v0), "to": kit.r5(v1), **({"holes": [pts([(w, u) for u, w in shift(h)]) for h in holes]} if holes else {})})

    def row(self, name, outline, count, pitch, v0, v1, ink, i, role="texture"):
        comb(self.f, f"{self.k}-{name}", self.bone, [(u + self.du, w) for u, w in outline], count, (0, pitch), v0 + self.dv, v1 + self.dv, ink, PERF, self.rank(i), role)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for i, z in enumerate((-.9, .9), 1):
        block(f, f"bearer-{i}", "bearers", [(-.35, .008), (-.342, 0), (.342, 0), (.35, .008), (.35, .072), (.342, .08), (-.342, .08), (-.35, .072)], z - .04, z + .04, OR, WOOD)
        block(f, f"foam-{i}", "foam", rect(-.3, .3, 0, .08), z - .05, z + .05, CR, FOAM, role="detail")
    block(f, "bearer-check", "bearers", [(.35, .034), (.35, .046), (.24, .038), (.13, .04), (.23, .03)], -.943, -.94, BB, WOOD, role="texture")
    trough = [(-.286, -.105), (.286, -.105), (.3, -.091), (.3, .105), (.292, .105), (.292, -.088), (.283, -.097), (-.283, -.097), (-.292, -.088), (-.292, .105), (-.3, .105), (-.3, -.091)]
    lid = [(-.283, -.097), (.283, -.097), (.292, -.088), (.292, .096), (-.292, .096), (-.292, -.088)]
    for k, bone in BEAMS:
        oy = f.rest[bone]["o"][1]
        block(f, f"{k}-trough", bone, trough, -1.5, 1.5, TE, PAINT, lay=(None, None, oy - .105))
        block(f, f"{k}-rim-rear", bone, rect(-.3, -.27, .097, .105), -1.5, 1.5, TE, PAINT, lay=(3.4995, .29, None))
        block(f, f"{k}-rim-front", bone, rect(.27, .3, .097, .105), -1.5, 1.5, TE, PAINT, lay=(3.4995, .3001, None))
        block(f, f"{k}-cap-connection", bone, lid, -1.5, -1.488, TE, PAINT, lay=(3.501, None, None), holes=[arc(0, -.0395, .056, .056, n=24)])
        block(f, f"{k}-cap-plain", bone, lid, 1.488, 1.5, TE, PAINT)
        pipe(f, f"{k}-spigot-throat", bone, 0, -.0395, .057, 0, -1.492, -1.486, BB, GALV, 24, near=-1.502, role="texture")
        pipe(f, f"{k}-spigot", bone, 0, -.0395, .0625, .051, -1.56, -1.488, MU, GALV, 28)
        pipe(f, f"{k}-spigot-lining", bone, 0, -.0395, .0525, .044, -1.556, -1.49, BB, GALV, 28, role="texture")
        pipe(f, f"{k}-spigot-seal", bone, 0, -.0395, .0655, .0615, -1.548, -1.536, BB, EPDM, 28, near=-1.547)
        pipe(f, f"{k}-tape-remnant", bone, 0, -.0395, .0645, .0615, -1.526, -1.506, CR, TAPE, 28, near=-1.52)
        for name, x, y in (("rear", -.11, .061), ("front", .11, .078)):
            pipe(f, f"{k}-stub-{name}", bone, x, y, .01, 0, -1.55, -1.39, OR, COPPER, 14)
            pipe(f, f"{k}-stub-cap-{name}", bone, x, y, .0155, 0, -1.565, -1.539, BB, CAP, 14)
        block(f, f"{k}-cap-scratch", bone, [(.145, -.052), (.158, -.056), (.262, -.006), (.25, .001)], -1.5025, -1.5, MU, PAINT, role="texture")
        leaf(f, f"{k}-seam", bone, rect(.077, .086, -1.5, 1.5), .3, .3015, BB, PAINT, role="texture")
        leaf(f, f"{k}-type-plate", bone, rect(-.034, .034, -1.33, -1.19), .3, .302, CR, ALU, role="detail")
        leaf(f, f"{k}-type-plate-bar", bone, rect(.004, .018, -1.312, -1.236), .302, .3035, BB, ALU, role="texture")
        for i, z in enumerate((-1.0, 1.0), 1):
            for side, s in (("rear", -1), ("front", 1)):
                a, b = sorted((s * .279, s * .325))
                block(f, f"{k}-bracket-{side}-{i}", bone, rect(a, b, -.105, -.094), z - .021, z + .021, MU, GALV)
                a, b = sorted((s * .307, s * .319))
                block(f, f"{k}-rod-{side}-{i}", bone, rect(a, b, -.155, -.094), z - .006, z + .006, BB, ZINC)
                a, b = sorted((s * .303, s * .323))
                block(f, f"{k}-nut-{side}-{i}", bone, rect(a, b, -.094, -.083), z - .01, z + .01, BB, ZINC)
    for i, lobe in enumerate([[(.062, -.93), (.03, -.83), (.012, -.7), (.036, -.58), (.028, -.49), (.062, -.4)], [(.062, .21), (.018, .35), (.034, .5), (.026, .61), (.062, .72)]], 1):
        leaf(f, f"a-flank-dust-{i}", "beam-a", lobe, .3, .3015, OR, PAINT, role="texture")
    for i, lobe in enumerate([[(.062, -.79), (.036, -.66), (.026, -.54), (.004, -.41), (.028, -.29), (.062, -.19)], [(.062, .35), (.03, .47), (.012, .6), (.036, .73), (.062, .81)], [(.062, 1.03), (.034, 1.17), (.022, 1.32), (.062, 1.41)]], 1):
        leaf(f, f"b-flank-dust-{i}", "beam-b", lobe, .3, .3015, OR, PAINT, role="texture")

    block(f, "b-floor", "beam-b", rect(-.283, .283, -.097, -.089), -1.488, 1.488, BB, PAINT)
    block(f, "b-plenum", "beam-b", rect(-.11, .11, -.089, .025), -1.488, 1.488, TE, GALV)
    block(f, "b-guide-rear", "beam-b", [(-.15, .046), (-.15, .055), (-.238, .096), (-.238, .087)], -1.476, 1.476, OR, GALV)
    block(f, "b-guide-front", "beam-b", [(.15, .046), (.238, .087), (.238, .096), (.15, .055)], -1.476, 1.476, OR, GALV)
    block(f, "b-fin-pack", "beam-b", rect(-.14, .14, .05, .095), -1.36, 1.36, MU, FIN)
    comb(f, "b-fin-slits", "beam-b", rect(-.124, .124, -1.328, -1.314), 34, (0, .08), .0945, .0965, BB, FIN, (.6, .13, .5715))
    for i, patch in enumerate([[(.018, .36), (.052, .345), (.092, .372), (.086, .47), (.094, .6), (.06, .622), (.03, .6), (.038, .48)], [(-.082, .48), (-.03, .465), (-.004, .5), (-.014, .6), (.004, .69), (-.038, .715), (-.074, .69), (-.064, .58)]], 1):
        f.board(f"b-bent-fins-{i}", "beam-b", blob(patch, 3), .096, .0985, CR, FIN, (.6, .131, .5735), role="detail", views=("front", "plan"))
    block(f, "b-header", "beam-b", rect(-.121, .121, .052, .092), -1.4, -1.38, OR, COPPER)
    comb(f, "b-tube-ends", "beam-b", rect(-.117, -.103, -1.382, -1.358), 5, (.055, 0), .055, .091, OR, COPPER, (3.38, .118, .5661), role="body")
    comb(f, "b-return-bends", "beam-b", [(-.118, 1.358), (-.102, 1.358), (-.102, 1.386), (-.106, 1.393), (-.114, 1.393), (-.118, 1.386)], 5, (.055, 0), .055, .091, OR, COPPER, (.62, .118, .5661), role="body")
    for i, z in enumerate((-1.2, 0, 1.2), 1):
        pipe(f, f"b-hinge-{i}", "beam-b", -.27, .105, .007, 0, z - .03, z + .03, BB, ZINC, 10)

    slots = [rect(.013, .033, a, b) for a, b in ((-1.44, -.52), (-.46, .46), (.52, 1.44))] + [rect(.507, .527, a, b) for a, b in ((-1.44, -.52), (-.46, .46), (.52, 1.44))]
    dust = {"a": [[(.055, -1.4), (.092, -1.26), (.106, -1.1), (.084, -.95), (.098, -.78), (.055, -.6)], [(.055, .56), (.084, .72), (.104, .94), (.112, 1.18), (.055, 1.4)], [(.485, -.43), (.455, -.25), (.434, .02), (.426, .24), (.485, .42)], [(.485, .62), (.436, .8), (.452, 1.02), (.444, 1.2), (.485, 1.35)]],
            "b": [[(.055, -1.42), (.105, -1.28), (.122, -1.08), (.1, -.86), (.11, -.7), (.055, -.55)], [(.055, .54), (.11, .68), (.126, .88), (.098, 1.06), (.055, 1.3)], [(.485, -1.36), (.446, -1.2), (.43, -1.0), (.42, -.8), (.485, -.56)], [(.485, -.43), (.42, -.24), (.436, -.02), (.446, .16), (.485, .35)], [(.485, .56), (.448, .7), (.434, .92), (.416, 1.15), (.44, 1.29), (.485, 1.41)]]}
    for k, _ in BEAMS:
        p = Plate(f, k)
        p.pane("plate-fold", rect(0, .54, -1.497, 1.497), -.018, -.008, MU, 0, views=("elevation",), holes=[rect(.009, .531, -1.488, 1.488)])
        p.pane("plate", rect(0, .54, -1.497, 1.497), -.008, 0, MU, 1, holes=slots)
        p.row("plate-slots-hinge", rect(.013, .033, -1.44, -.52), 3, .98, -.006, -.002, BB, 2, "body")
        p.row("plate-slots-latch", rect(.507, .527, -1.44, -.52), 3, .98, -.006, -.002, BB, 2, "body")
        p.pane("plate-field", rect(.055, .485, -1.455, 1.455), -.0095, .0015, CR, 3, role="detail", views=("front", "plan"))
        for i, lobe in enumerate(dust[k], 1):
            p.pane(f"slot-dust-{i}", lobe, -.011, .0025, OR, 4, role="texture", views=("front", "plan"))
        for i, (u, w, count) in enumerate([(.11, -1.38, 24), (.19, -1.32, 23), (.27, -1.38, 24), (.35, -1.32, 23), (.43, -1.38, 24)], 1):
            p.row(f"plate-dots-{i}", arc(u, w, .013, .013, n=12), count, .12, -.0125, .0035, BB, 5)
    drawn = decisions(
        ("Two long teal troughs lie face up on orange bearers with cream foam between them. From above the mustard coil with its dark slits runs between two orange guide sheets in a black floor; behind it stands the open plate, a cream pegboard with black dots and six black slots in a mustard frame. The end shows the round mustard spigot with its black mouth off centre and two capped orange stubs.", "Zwei lange petrolfarbene Tröge liegen mit der Sichtseite nach oben auf orangen Lagerhölzern, dazwischen cremefarbener Schaum. Von oben läuft das senfgelbe Register mit dunklen Schlitzen zwischen zwei orangen Leitblechen über schwarzem Boden; dahinter steht die offene Blende, eine cremefarbene Lochplatte mit schwarzen Punkten und sechs schwarzen Schlitzen in senfgelbem Rahmen. Die Stirnseite zeigt den runden senfgelben Stutzen mit schwarzer Öffnung unter der Mitte und zwei verschlossene orange Stutzen."),
        ("Beam 3.00 x 0.60 x 0.21 m with 14 mm cut back edges, plate 0.54 x 2.99 m open at 100 degrees. Slots 20 instead of 18 mm wide, copper stubs 20 instead of 15 mm, their caps 31 mm, rods 12 instead of 8 mm.", "Balken 3,00 x 0,60 x 0,21 m mit 14 mm gebrochenen Rückenkanten, Blende 0,54 x 2,99 m, 100 Grad offen. Schlitze 20 statt 18 mm breit, Kupferstutzen 20 statt 15 mm, ihre Kappen 31 mm, Gewindestangen 12 statt 8 mm."),
        ("Five staggered rows of 26 mm dots stand for the 4 mm perforation, 34 slits for 907 fins, one header bar for two. Traces are cut shapes: scalloped orange dust beside the slots and below the seam, two cream patches of bent fins, a cream tape remnant on each spigot, a mustard scratch on each end, cut black rod stubs under every bracket, a split in the front bearer.", "Fünf versetzte Reihen von 26-mm-Punkten stehen für die 4-mm-Lochung, 34 Schlitze für 907 Lamellen, ein Sammlerbalken für zwei. Die Spuren sind Scherenschnitte: gebogte orange Staubränder neben den Schlitzen und unter der Naht, zwei cremefarbene Flecken verbogener Lamellen, ein cremefarbener Klebebandrest auf jedem Stutzen, ein senfgelber Kratzer auf jeder Stirnseite, abgesägte schwarze Stangenstümpfe unter jeder Konsole, ein Riss im vorderen Lagerholz."),
        ("The nozzle rows under the guide sheets, the tubes inside the coil, the tube sheets, rivets, the print of the type plate, the wood grain and everything inside the closed lower beam.", "Die Düsenreihen unter den Leitblechen, die Rohre im Register, die Rohrböden, Niete, der Druck des Typenschilds, die Holzmaserung und alles im Innern des geschlossenen unteren Balkens."))
    modelled = decisions(
        ("The same stack as a hollow body: the upper beam is an open trough with floor, plenum, guide sheets and coil, the spigots are open tubes, and the plate has real slots with a black vane set back in them.", "Derselbe Stapel als hohler Körper: Der obere Balken ist ein offener Trog mit Boden, Luftkasten, Leitblechen und Register, die Stutzen sind offene Rohre, und die Blende hat echte Schlitze mit zurückgesetzter schwarzer Leitlamelle."),
        ("Extruded sections along the beam, walls 8 mm, end caps 12 mm; the plate is an 8 mm sheet with an 18 mm fold; spigot, seal, tape and stubs are turned.", "Extrudierte Querschnitte entlang des Balkens, Wände 8 mm, Endkappen 12 mm; die Blende ist ein 8-mm-Blech mit 18 mm Aufkantung; Stutzen, Dichtung, Klebeband und Kupferenden sind gedreht."),
        ("Field, dust and dots pass through the plate and stand 1.5 to 3.5 mm proud on both faces, so that the open and the closed plate carry the same picture. The lower beam is an empty shell under its fixed plate.", "Feld, Staub und Punkte gehen durch die Blende und stehen auf beiden Seiten 1,5 bis 3,5 mm vor, sodass offene und geschlossene Blende dasselbe Bild tragen. Der untere Balken ist eine leere Hülle unter seiner festen Blende."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, z in enumerate((-.9, .9), 1):
        block(f, f"bearer-{i}", "bearers", rect(-.35, .35, 0, .08), z - .04, z + .04, OR, WOOD)
        block(f, f"foam-{i}", "foam", rect(-.3, .3, 0, .08), z - .05, z + .05, CR, FOAM, role="detail")
    trough = [(-.28, -.105), (.28, -.105), (.3, -.085), (.3, .105), (.28, .105), (.28, -.085), (-.28, -.085), (-.28, .105), (-.3, .105), (-.3, -.085)]
    for k, bone in BEAMS:
        oy = f.rest[bone]["o"][1]
        block(f, f"{k}-trough", bone, trough, -1.5, 1.5, TE, PAINT, lay=(None, None, oy - .105))
        block(f, f"{k}-cap-connection", bone, rect(-.28, .28, -.085, .087), -1.5, -1.48, TE, PAINT, lay=(3.501, None, None), holes=[arc(0, -.0385, .046, .046, n=18)])
        block(f, f"{k}-cap-plain", bone, rect(-.28, .28, -.085, .087), 1.48, 1.5, TE, PAINT)
        pipe(f, f"{k}-spigot-throat", bone, 0, -.0385, .048, 0, -1.484, -1.474, BB, GALV, 18, near=-1.502, role="texture")
        pipe(f, f"{k}-spigot", bone, 0, -.0385, .064, .044, -1.56, -1.482, MU, GALV, 22)
        pipe(f, f"{k}-spigot-lining", bone, 0, -.0385, .046, .032, -1.555, -1.482, BB, GALV, 22, role="texture")
        for name, x, y in (("rear", -.12, .06), ("front", .12, .06)):
            pipe(f, f"{k}-stub-{name}", bone, x, y, .016, 0, -1.565, -1.38, OR, COPPER, 12)
        leaf(f, f"{k}-seam", bone, rect(.066, .084, -1.5, 1.5), .3, .3025, BB, PAINT, role="texture")
        leaf(f, f"{k}-type-plate", bone, rect(-.045, .035, -1.35, -1.17), .3, .303, CR, ALU, role="detail")
        for i, z in enumerate((-1.0, 1.0), 1):
            for side, s in (("rear", -1), ("front", 1)):
                a, b = sorted((s * .27, s * .325))
                block(f, f"{k}-bracket-{side}-{i}", bone, rect(a, b, -.105, -.083), z - .028, z + .028, MU, GALV)
                a, b = sorted((s * .303, s * .323))
                block(f, f"{k}-rod-{side}-{i}", bone, rect(a, b, -.155, -.105), z - .01, z + .01, BB, ZINC)
    leaf(f, "a-flank-dust", "beam-a", [(.066, .18), (.012, .4), (.026, .56), (-.006, .72), (.066, .92)], .3, .3025, OR, PAINT, role="texture")
    leaf(f, "b-flank-dust", "beam-b", [(.066, -.84), (.018, -.68), (-.01, -.46), (.02, -.32), (.066, -.14)], .3, .3025, OR, PAINT, role="texture")

    block(f, "b-floor", "beam-b", rect(-.28, .28, -.085, -.065), -1.48, 1.48, BB, PAINT)
    block(f, "b-guide-rear", "beam-b", [(-.155, .035), (-.155, .055), (-.245, .095), (-.245, .075)], -1.46, 1.46, OR, GALV)
    block(f, "b-guide-front", "beam-b", [(.155, .035), (.245, .075), (.245, .095), (.155, .055)], -1.46, 1.46, OR, GALV)
    block(f, "b-fin-pack", "beam-b", rect(-.145, .145, .036, .084), -1.39, 1.39, MU, FIN)
    comb(f, "b-fin-slits", "beam-b", rect(-.12, .12, -1.313, -1.287), 17, (0, .1625), .083, .087, BB, FIN, (.6, .13, .5715))
    f.board("b-bent-fins", "beam-b", [(-.07, .38), (.02, .33), (.095, .4), (.075, .52), (.09, .66), (.0, .72), (-.085, .64), (-.055, .52)], .086, .0895, CR, FIN, (.6, .131, .5735), role="detail", views=("front", "plan"))

    for k, _ in BEAMS:
        p = Plate(f, k)
        p.pane("plate", rect(0, .54, -1.497, 1.497), -.018, 0, MU, 1, holes=[rect(.014, .04, -1.44, 1.44), rect(.5, .526, -1.44, 1.44)])
        p.pane("plate-slot-hinge", rect(.014, .04, -1.44, 1.44), -.013, -.005, BB, 2, views=("front", "plan"))
        p.pane("plate-slot-latch", rect(.5, .526, -1.44, 1.44), -.013, -.005, BB, 2, views=("front", "plan"))
        p.pane("plate-field", rect(.07, .47, -1.44, 1.44), -.0205, .0025, CR, 3, role="detail", views=("front", "plan"))
        for i, (u, w, count) in enumerate([(.15, -1.33, 15), (.27, -1.235, 14), (.39, -1.33, 15)], 1):
            p.row(f"plate-dots-{i}", arc(u, w, .021, .021, n=10), count, .19, -.0245, .0065, BB, 5)
    Plate(f, "a").pane("slot-dust", [(.07, .5), (.13, .72), (.112, .95), (.136, 1.16), (.07, 1.36)], -.0225, .0045, OR, 4, role="texture", views=("front", "plan"))
    Plate(f, "b").pane("slot-dust-1", [(.07, -1.38), (.134, -1.2), (.148, -.98), (.118, -.78), (.07, -.54)], -.0225, .0045, OR, 4, role="texture", views=("front", "plan"))
    Plate(f, "b").pane("slot-dust-2", [(.47, .3), (.402, .56), (.42, .8), (.39, 1.08), (.47, 1.34)], -.0225, .0045, OR, 4, role="texture", views=("front", "plan"))
    drawn = decisions(
        ("The same stack in fewer cuts: teal troughs, orange bearers, cream foam, a mustard coil with seventeen dark slits, and the open cream pegboard with one long black slot on each side.", "Derselbe Stapel mit weniger Schnitten: petrolfarbene Tröge, orange Lagerhölzer, cremefarbener Schaum, ein senfgelbes Register mit siebzehn dunklen Schlitzen und die offene cremefarbene Lochplatte mit einem langen schwarzen Schlitz an jeder Seite."),
        ("True overall size. Walls 20 mm, back edges cut 20 mm, slots 26 instead of 18 mm, copper stubs 32 instead of 15 mm, rods 20 instead of 8 mm, type plate 180 x 80 instead of 100 x 50 mm.", "Wahre Gesamtgrösse. Wände 20 mm, Rückenkanten 20 mm gebrochen, Schlitze 26 statt 18 mm, Kupferstutzen 32 statt 15 mm, Gewindestangen 20 statt 8 mm, Typenschild 180 x 80 statt 100 x 50 mm."),
        ("Three rows of 42 mm dots stand for the perforation, one long slot for three, one dust lobe on each flank and three on the plates for fourteen, one cream patch for two patches of bent fins; both stubs lie at one height.", "Drei Reihen von 42-mm-Punkten stehen für die Lochung, ein langer Schlitz für drei, je ein Staubbogen auf jeder Flanke und drei auf den Blenden für vierzehn, ein cremefarbener Fleck für zwei Stellen verbogener Lamellen; beide Kupferstutzen liegen auf einer Höhe."),
        ("Seal, tape remnant, stub caps, nuts, hinge barrels, header, return bends, plenum, the scratches on the ends and the split in the bearer.", "Dichtung, Klebebandrest, Kappen der Stutzen, Muttern, Scharnierrollen, Sammler, Rohrbögen, Luftkasten, die Kratzer der Stirnseiten und der Riss im Lagerholz."))
    modelled = decisions(
        ("Open troughs with 20 mm walls, a black floor, sloping guide sheets and the coil hung between them; the spigots are open, the plate slots carry a black vane.", "Offene Tröge mit 20 mm Wänden, schwarzem Boden, schrägen Leitblechen und dem Register dazwischen; die Stutzen sind offen, die Schlitze der Blende tragen eine schwarze Leitlamelle."),
        ("Extruded sections along the beam and turned tubes; the plate is one 18 mm board with two real openings.", "Extrudierte Querschnitte entlang des Balkens und gedrehte Rohre; die Blende ist eine 18-mm-Platte mit zwei echten Öffnungen."),
        ("Field, dust and dots stand 2.5 to 6.5 mm proud on both faces of the plate; seam, dust and type plate 2.5 to 3 mm proud of the flank.", "Feld, Staub und Punkte stehen auf beiden Seiten der Blende 2,5 bis 6,5 mm vor; Naht, Staub und Typenschild 2,5 bis 3 mm vor der Flanke."),
        ("Everything the drawing of this scale omits; the lower beam is an empty shell.", "Alles, was die Zeichnung dieses Massstabs weglässt; der untere Balken ist eine leere Hülle."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, z in enumerate((-.9, .9), 1):
        block(f, f"bearer-{i}", "bearers", rect(-.35, .35, 0, .08), z - .045, z + .045, OR, WOOD)
        block(f, f"foam-{i}", "foam", rect(-.3, .3, 0, .08), z - .055, z + .055, CR, FOAM, role="detail")
    trough = [(-.27, -.105), (.27, -.105), (.3, -.075), (.3, .105), (.262, .105), (.262, -.067), (-.262, -.067), (-.262, .105), (-.3, .105), (-.3, -.075)]
    for k, bone in BEAMS:
        oy = f.rest[bone]["o"][1]
        block(f, f"{k}-trough", bone, trough, -1.5, 1.5, TE, PAINT, lay=(None, None, oy - .105))
        block(f, f"{k}-cap-connection", bone, rect(-.262, .262, -.067, .075), -1.5, -1.462, TE, PAINT, lay=(3.501, None, None))
        block(f, f"{k}-cap-plain", bone, rect(-.262, .262, -.067, .075), 1.462, 1.5, TE, PAINT)
        pipe(f, f"{k}-spigot-throat", bone, 0, -.03, .046, 0, -1.515, -1.495, BB, GALV, 14, role="texture")
        pipe(f, f"{k}-spigot", bone, 0, -.03, .072, .042, -1.56, -1.49, MU, GALV, 16)
        pipe(f, f"{k}-spigot-lining", bone, 0, -.03, .046, .018, -1.55, -1.49, BB, GALV, 16, role="texture")
        for i, z in enumerate((-1.0, 1.0), 1):
            for side, s in (("rear", -1), ("front", 1)):
                a, b = sorted((s * .29, s * .33))
                block(f, f"{k}-hanger-{side}-{i}", bone, rect(a, b, -.135, -.075), z - .03, z + .03, BB, GALV)

    block(f, "b-floor", "beam-b", rect(-.262, .262, -.067, -.03), -1.462, 1.462, BB, PAINT)
    block(f, "b-fin-pack", "beam-b", rect(-.16, .16, -.03, .075), -1.38, 1.38, MU, FIN)
    comb(f, "b-fin-slits", "beam-b", rect(-.115, .115, -1.225, -1.175), 9, (0, .3), .073, .083, BB, FIN, (.6, .17, .5715))

    for k, _ in BEAMS:
        p = Plate(f, k)
        p.pane("plate", rect(0, .54, -1.497, 1.497), -.03, 0, MU, 1)
        p.pane("plate-slot-hinge", rect(.03, .075, -1.43, 1.43), -.033, .002, BB, 2, views=("front", "plan"))
        p.pane("plate-slot-latch", rect(.465, .51, -1.43, 1.43), -.033, .002, BB, 2, views=("front", "plan"))
        p.pane("plate-field", rect(.115, .425, -1.43, 1.43), -.034, .003, CR, 3, role="detail", views=("front", "plan"))
        p.row("plate-dots", arc(.27, -1.2, .045, .045, n=10), 9, .3, -.04, .008, BB, 5)
    drawn = decisions(
        ("Two teal bars on orange bearers with the open plate behind: a cream band with nine black dots between two black slots in a mustard frame. From above nine dark slits cross the mustard coil in its black trough.", "Zwei petrolfarbene Balken auf orangen Lagerhölzern, dahinter die offene Blende: ein cremefarbenes Band mit neun schwarzen Punkten zwischen zwei schwarzen Schlitzen in senfgelbem Rahmen. Von oben queren neun dunkle Schlitze das senfgelbe Register im schwarzen Trog."),
        ("True overall size. Trough walls 38 mm, slots 45 instead of 18 mm, spigot 144 instead of 125 mm wide, coil 320 instead of 280 mm, hanger blocks 40 x 60 x 60 mm, plate 30 mm thick.", "Wahre Gesamtgrösse. Trogwände 38 mm, Schlitze 45 statt 18 mm, Stutzen 144 statt 125 mm breit, Register 320 statt 280 mm, Konsolenblöcke 40 x 60 x 60 mm, Blende 30 mm dick."),
        ("One row of 90 mm dots stands for the whole perforation, one slot for three, one black block for bracket, nut and rod stub.", "Eine Reihe von 90-mm-Punkten steht für die ganze Lochung, ein Schlitz für drei, ein schwarzer Block für Konsole, Mutter und Stangenstumpf."),
        ("Guide sheets, copper stubs, seam, type plate and all surface traces: dust, bent fins, scratches, tape. Of the use only the cut hangers, the stack and the open plate remain.", "Leitbleche, Kupferstutzen, Naht, Typenschild und alle Oberflächenspuren: Staub, verbogene Lamellen, Kratzer, Klebeband. Vom Gebrauch bleiben nur die abgesägten Aufhängungen, der Stapel und die offene Blende."))
    modelled = decisions(
        ("An open upper trough with black floor and raised coil, open spigots, and the plate as a board with the same picture on both faces.", "Ein offener oberer Trog mit schwarzem Boden und erhöhtem Register, offene Stutzen und die Blende als Platte mit demselben Bild auf beiden Seiten."),
        ("Extruded sections along the beam, 38 mm walls and end caps, turned spigots.", "Extrudierte Querschnitte entlang des Balkens, 38 mm starke Wände und Endkappen, gedrehte Stutzen."),
        ("Slots, field and dots are inlays that stand 2 to 10 mm proud of both faces of the plate; the slots are not cut through at this scale.", "Schlitze, Feld und Punkte sind Einlagen, die auf beiden Seiten der Blende 2 bis 10 mm vorstehen; die Schlitze sind in diesem Massstab nicht durchbrochen."),
        ("Everything the drawing of this scale omits; the lower beam is an empty shell.", "Alles, was die Zeichnung dieses Massstabs weglässt; der untere Balken ist eine leere Hülle."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for i, z in enumerate((-.9, .9), 1):
        block(f, f"bearer-{i}", "bearers", rect(-.35, .35, 0, .08), z - .075, z + .075, OR, WOOD)
        block(f, f"foam-{i}", "foam", rect(-.3, .3, 0, .08), z - .075, z + .075, OR, FOAM)
    block(f, "a-beam", "beam-a", rect(-.3, .3, -.105, .105), -1.5, 1.5, TE, PAINT)
    block(f, "b-beam", "beam-b", [(-.3, -.105), (.3, -.105), (.3, .105), (.21, .105), (.21, .01), (-.21, .01), (-.21, .105), (-.3, .105)], -1.5, 1.5, TE, PAINT, lay=(None, None, .3701))
    block(f, "b-end-connection", "beam-b", rect(-.21, .21, .01, .105), -1.5, -1.41, TE, PAINT, lay=(3.501, None, None))
    block(f, "b-end-plain", "beam-b", rect(-.21, .21, .01, .105), 1.41, 1.5, TE, PAINT)
    block(f, "b-coil", "beam-b", rect(-.21, .21, .01, .09), -1.41, 1.41, MU, FIN)
    for k, bone in BEAMS:
        pipe(f, f"{k}-spigot", bone, 0, -.03, .07, 0, -1.575, -1.5, BB, GALV, 10)
    p = Plate(f, "b")
    p.pane("plate", rect(0, .54, -1.497, 1.497), -.075, 0, MU, 1)
    p.pane("plate-field", rect(.12, .42, -1.38, 1.38), -.08, .005, CR, 3, role="detail", views=("front", "plan"))
    drawn = decisions(
        ("Two teal bars on orange blocks, and behind them the open plate as a mustard board with a cream band.", "Zwei petrolfarbene Balken auf orangen Klötzen, dahinter die offene Blende als senfgelbe Tafel mit cremefarbenem Band."),
        ("True overall size; plate 75 instead of 18 mm thick, bearers and foam 150 mm along the beam, spigots 140 mm wide and 75 mm long, as the widening of the asset at this scale states.", "Wahre Gesamtgrösse; Blende 75 statt 18 mm dick, Lagerhölzer und Schaum 150 mm entlang des Balkens, Stutzen 140 mm breit und 75 mm lang, wie die Verbreiterung des Objekts in diesem Massstab angibt."),
        ("One cream band stands for perforated field and slots, one mustard strip for the coil and its guide sheets; the foam takes the ink of the bearers.", "Ein cremefarbenes Band steht für Lochfeld und Schlitze, ein senfgelber Streifen für Register und Leitbleche; der Schaum übernimmt die Farbe der Lagerhölzer."),
        ("The closed plate of the lower beam, slots, dots, hangers, copper stubs and every trace on the surface.", "Die geschlossene Blende des unteren Balkens, Schlitze, Punkte, Aufhängungen, Kupferstutzen und jede Spur auf der Oberfläche."))
    modelled = decisions(
        ("Teal and orange blocks, a sunk mustard coil, two black spigots and the leaning plate.", "Petrolfarbene und orange Klötze, ein versenktes senfgelbes Register, zwei schwarze Stutzen und die schräg stehende Blende."),
        ("Extruded blocks; the upper beam has 90 mm rims and end blocks round the coil, whose face lies 15 mm below them.", "Extrudierte Klötze; der obere Balken hat 90 mm breite Ränder und Endklötze um das Register, dessen Fläche 15 mm darunter liegt."),
        ("The cream band stands 5 mm proud of both faces of the plate.", "Das cremefarbene Band steht auf beiden Seiten der Blende 5 mm vor."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
