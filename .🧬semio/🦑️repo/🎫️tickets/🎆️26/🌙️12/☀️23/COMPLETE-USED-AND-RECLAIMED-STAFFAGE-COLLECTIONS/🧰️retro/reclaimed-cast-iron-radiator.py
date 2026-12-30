"""♨️ Retro: reclaimed fifteen-section cast-iron radiator strapped upright on a Euro pallet with its sill board, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-cast-iron-radiator.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-cast-iron-radiator", "🧱️components/reclaimed-cast-iron-radiator"
PAL, RAD, SILL, STRAP = "pallet", "radiator", "sill", "strap"
IRON, BRASS, PIPE, WOOD, WEB, STEEL = "cast-iron", "brass", "pipe-steel", "softwood", "polyester", "ratchet-steel"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed cast-iron radiator: fifteen teal sections with cut shoulders and waisted columns on two mustard hub strings, the replaced tenth section in burnt orange, brown-black splayed feet, a mustard brass valve with a fat orange handwheel, cream pipe stubs, a cream lashing strap of six hinged bands and a cream sill board on a mustard and orange pallet.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Gussheizkörpers gezeichnet: fünfzehn petrolfarbene Glieder mit gebrochenen Schultern und taillierten Säulen auf zwei senfgelben Nabensträngen, das ersetzte zehnte Glied in Orange, braunschwarze gespreizte Füsse, ein senfgelbes Messingventil mit dickem orangem Handrad, cremefarbene Rohrstutzen, ein cremefarbener Zurrgurt aus sechs gelenkigen Bändern und ein cremefarbenes Fensterbrett auf einer senfgelb-orangen Palette."}


def order(near, ahead, top):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - near, ahead, top)


def col(f, id, bone, levels, ink, material, zc=0.0, **kw):
    """🗼️ A standing part through hand-set level sections (height, centre ahead, half depth, half width, squareness)."""
    f.stack(id, bone, levels, ink, material, order(zc - max(s[3] for s in levels), max(s[1] + s[2] for s in levels), max(s[0] for s in levels)), zc=zc, **kw)


def bar(f, id, bone, stations, ink, material, zc=0.0, **kw):
    """🥖️ A lying part through hand-set upright sections (ahead, centre height, half height, half width, squareness)."""
    f.run(id, bone, stations, ink, material, order(zc - max(s[3] for s in stations), max(s[0] for s in stations), max(s[1] + s[2] for s in stations)), zc=zc, **kw)


def plank(f, id, bone, outline, z0, z1, ink, material, **kw):
    """🪵️ A plate with a hand-set side outline (ahead, up) between two lateral positions."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(min(z0, z1), max(p[0] for p in outline), max(p[1] for p in outline)), **kw)


def band(f, id, p0, p1, xa, ya, rx, ry, ink=CR, bone=None):
    """🎗️ One flat band of the strap on its own bone, from hinge line to hinge line; edge-on in the front view it goes without a key line, which would frame the radiator in black."""
    sections = [f.section(bone or id, p, rx, ry, 10, xa, ya) for p in (p0, p1)]
    reach = max(rx, ry)
    depth = order(min(p0[2], p1[2]) - .004, max(p0[0], p1[0]) + reach, max(p0[1], p1[1]) + .002)
    f._loft(id, bone or id, sections, ink, WEB, depth, "detail", ("elevation", "plan"), True, {"slender": True})
    f._loft(id, bone or id, sections, ink, WEB, depth, "body", ("front",), False, {})


def loop(f, half, t, x=.39, near=-.091, far=.091, top=1.044, bottom=.12):
    """➰️ The six bands of the lashing strap: near run, two halves over the top, far run, two halves under the deck."""
    band(f, "strap-near", (x, bottom - t, near), (x, top + t, near), Z, X, t, half, bone=STRAP)
    band(f, "strap-top-a", (x, top, near), (x, top, 0), X, Y, half, t)
    band(f, "strap-top-b", (x, top, 0), (x, top, far), X, Y, half, t)
    band(f, "strap-far", (x, top + t, far), (x, bottom - t, far), X, Z, half, t)
    band(f, "strap-bottom-b", (x, bottom, far), (x, bottom, 0), Y, X, t, half)
    band(f, "strap-bottom-a", (x, bottom, near), (x, bottom, 0), X, Y, half, t)


def shade(f, id, levels, zc=0.0):
    """🌑️ The brown-black flank of a section, 3D only: it stands a hair proud into the slits, so the unlit sections part from each other."""
    f.stack(id, RAD, levels, BB, IRON, 0, zc=zc, views=())


def mark(f, id, centre, radii, view="elevation"):
    """🩹️ A chip or rust bead, drawn only in the view that faces it."""
    near = {"elevation": 2.12, "front": centre[0] + radii[0], "plan": centre[1] + radii[1]}[view]
    f.orb(id, RAD, centre, radii, OR, IRON, near, role="detail", views=(view,))


def stub(f, id, x, y0, y1, r_out, r_in):
    """🕳️ A cut pipe end left in a union: a hollow tube, open at its cut."""
    col(f, id, RAD, [(y0, x, r_out, r_out, 2), (y1, x, r_out, r_out, 2)], CR, PIPE, role="detail", d3=False)
    a, b = y0 - .144, y1 - .144
    f.solid(id, "revolve", RAD, CR, PIPE, "body", {"profile": kit.pts([(a, r_in), (a, r_out), (b, r_out), (b, r_in), (a, r_in)]), "axis": [0, 1, 0], "origin": [kit.r5(x - .15), 0, 0]})


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        plank(f, f"bottom-board-{i}", PAL, [(0, .005), (.005, 0), (1.195, 0), (1.2, .005), (1.2, .022), (0, .022)], a, b, OR, WOOD)
        for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
            plank(f, f"block-{j}{i}", PAL, [(x0, .022), (x1, .022), (x1, .1), (x0, .1)], a, b, MU, WOOD)
    for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
        plank(f, f"cross-board-{j}", PAL, [(x0, .1), (x1, .1), (x1, .122), (x0, .122)], -.4, .4, OR, WOOD)
    for i, (a, b) in enumerate([(-.4, -.255), (-.214, -.114), (-.0725, .0725), (.114, .214), (.255, .4)]):
        plank(f, f"deck-board-{i}", PAL, [(0, .122), (1.2, .122), (1.2, .139), (1.195, .144), (.005, .144), (0, .139)], a, b, OR if i % 2 else MU, WOOD)
    bar(f, "sill-board", SILL, [(0, .159, .015, .119, 5), (.012, .159, .015, .125, 8), (1.188, .159, .015, .125, 8), (1.2, .159, .015, .119, 5)], CR, WOOD, zc=.255, role="detail")
    bar(f, "hub-top", RAD, [(.15, 1.0, .03, .03, 2), (1.05, 1.0, .03, .03, 2)], MU, IRON)
    bar(f, "hub-bottom", RAD, [(.15, .3, .03, .03, 2), (1.05, .3, .03, .03, 2)], MU, IRON)
    for i in range(15):
        xc = .18 + .06 * i
        new = i == 9
        ink, n, cut = (OR, 12, .082) if new else (TE, 6, .06)
        col(f, f"header-top-{i}", RAD, [(.954, xc, .021, .07 if not new else .086, n), (.972, xc, .021, .088, n), (1.022, xc, .021, .088, n), (1.042, xc, .019 if not new else .021, cut, n)], ink, IRON)
        col(f, f"header-bottom-{i}", RAD, [(.254, xc, .019 if not new else .021, cut, n), (.274, xc, .021, .088, n), (.326, xc, .021, .088, n), (.344, xc, .021, .07 if not new else .086, n)], ink, IRON)
        for k, zc in enumerate((-.066, 0, .066)):
            col(f, f"column-{i}-{k}", RAD, [(.335, xc, .02, .024, 3), (.5, xc, .019, .021, 3), (.65, xc, .018, .019, 3), (.8, xc, .019, .021, 3), (.965, xc, .02, .024, 3)] if not new else [(.335, xc, .02, .023, 8), (.965, xc, .02, .023, 8)], ink, IRON, zc=zc)
        xd, d = (xc + .003, .02) if i == 0 else (xc - .003, .02) if i == 14 else (xc, .023)
        shade(f, f"shade-top-{i}", [(.958, xd, d, .064, 8), (.974, xd, d, .083, 8), (1.018, xd, d, .083, 8), (1.036, xd, d, .058, 8)])
        shade(f, f"shade-bottom-{i}", [(.26, xd, d, .058, 8), (.278, xd, d, .083, 8), (.324, xd, d, .083, 8), (.34, xd, d, .064, 8)])
        for k, zc in enumerate((-.066, 0, .066)):
            shade(f, f"shade-column-{i}-{k}", [(.335, xd, d - .001, .02, 6), (.65, xd, d - .003, .015, 6), (.965, xd, d - .001, .02, 6)], zc)
    for name, xc, zc in [("rear-right", .18, -.066), ("rear-left", .18, .066), ("front-right", 1.02, -.066), ("front-left", 1.02, .066)]:
        col(f, f"leg-{name}", RAD, [(.144, xc, .0195, .021, 3), (.158, xc, .019, .0205, 3), (.2, xc, .012, .013, 3), (.236, xc, .017, .018, 3), (.262, xc, .019, .0205, 3)], BB, IRON, zc=zc)
    mark(f, "leg-rust-0", (.183, .166, -.084), (.01, .017, .006))
    mark(f, "leg-rust-1", (1.017, .167, -.084), (.01, .018, .006))
    mark(f, "leg-rust-2", (1.036, .167, .066), (.006, .018, .01), "front")
    for i, (x, y) in enumerate([(.3, 1.002), (.54, .298), (.9, .992)]):
        mark(f, f"paint-chip-{i}", (x, y, -.0865), (.013, .018, .004))
    bar(f, "plug-top", RAD, [(.126, 1.0, .018, .018, 6), (.134, 1.0, .018, .018, 6), (.136, 1.0, .028, .028, 2), (.15, 1.0, .028, .028, 2)], OR, IRON)
    bar(f, "plug-bottom", RAD, [(1.05, .3, .028, .028, 2), (1.064, .3, .028, .028, 2), (1.066, .3, .018, .018, 6), (1.074, .3, .018, .018, 6)], OR, IRON)
    bar(f, "valve-bushing", RAD, [(1.05, 1.0, .03, .03, 2), (1.062, 1.0, .03, .03, 2)], BB, IRON)
    bar(f, "valve-body", RAD, [(1.062, 1.0, .017, .017, 2), (1.076, 1.0, .023, .023, 2), (1.098, 1.0, .023, .023, 2), (1.112, 1.0, .015, .015, 2), (1.134, 1.0, .013, .013, 2)], MU, BRASS)
    bar(f, "valve-wheel", RAD, [(1.133, 1.0, .034, .034, 2), (1.137, 1.0, .04, .04, 2), (1.143, 1.0, .04, .04, 2), (1.147, 1.0, .034, .034, 2)], OR, BRASS)
    col(f, "valve-tail", RAD, [(.926, 1.087, .019, .019, 6), (.944, 1.087, .019, .019, 6), (.947, 1.087, .013, .013, 2), (.984, 1.087, .015, .015, 2)], MU, BRASS)
    stub(f, "valve-stub", 1.087, .864, .926, .0135, .0095)
    bar(f, "return-bushing", RAD, [(.138, .3, .03, .03, 2), (.15, .3, .03, .03, 2)], BB, IRON)
    bar(f, "return-body", RAD, [(.098, .3, .013, .013, 2), (.104, .3, .019, .019, 2), (.126, .3, .019, .019, 2), (.138, .3, .015, .015, 2)], MU, BRASS)
    col(f, "return-tail", RAD, [(.231, .114, .019, .019, 6), (.249, .114, .019, .019, 6), (.252, .114, .013, .013, 2), (.29, .114, .015, .015, 2)], MU, BRASS)
    stub(f, "return-stub", .114, .174, .231, .0135, .0095)
    loop(f, .025, .002)
    col(f, "ratchet", STRAP, [(.565, .39, .024, .008, 8), (.59, .39, .03, .014, 8), (.66, .39, .03, .014, 8), (.675, .39, .026, .01, 8)], OR, STEEL, zc=-.107)
    col(f, "ratchet-lever", STRAP, [(.6, .39, .021, .005, 8), (.672, .39, .017, .005, 8)], MU, STEEL, zc=-.124)
    band(f, "strap-tail", (.3825, .565, -.095), (.3825, .4, -.095), X, Z, .0125, .002, bone=STRAP)
    f.write(
        decisions(
            ("Fifteen narrow teal sections with cut shoulders and open slits, strung on two mustard hub lines, the tenth one a square burnt-orange stranger; brown-black splayed feet let the body float over a mustard and orange pallet, with a fat orange handwheel at the top of one end and a cream sill board beside it.", "Fünfzehn schmale petrolfarbene Glieder mit gebrochenen Schultern und offenen Schlitzen, aufgereiht auf zwei senfgelben Nabenlinien, das zehnte ein kantiger oranger Fremdling; braunschwarze gespreizte Füsse lassen den Körper über einer senfgelb-orangen Palette schweben, mit dickem orangem Handrad oben an einem Ende und einem cremefarbenen Fensterbrett daneben."),
            ("Envelope 1.2 x 0.8 x 1.046 m kept; sections narrowed from 46 to 42 mm at 60 mm pitch, so the slits are 18 mm; columns waisted from 48 to 38 mm; feet kept inside the section above them, 42 mm waisted to 26 mm; handwheel exaggerated from 64 to 80 mm; strap 50 mm wide and 4 mm thick instead of 2 mm.", "Hülle 1,2 x 0,8 x 1,046 m gehalten; Glieder von 46 auf 42 mm verschmälert im Raster 60 mm, die Schlitze also 18 mm; Säulen von 48 auf 38 mm tailliert; Füsse innerhalb des Glieds darüber gehalten, 42 mm auf 26 mm tailliert; Handrad von 64 auf 80 mm überzeichnet; Gurt 50 mm breit und 4 mm statt 2 mm dick."),
            ("Each header is one wedge-shouldered block, each column one waisted bar; the hub strings are plain mustard bars; valve tail and nut are one turned piece, so are union tail and nut; six paint chips became three orange beads of 26 x 36 mm, the rust runs three beads on the feet; each is drawn only in the view that faces it.", "Jeder Sammler ist ein Block mit Keilschultern, jede Säule ein taillierter Stab; die Nabenstränge sind glatte senfgelbe Stäbe; Ventilanschluss und Mutter sind ein Drehteil, ebenso Anschluss und Mutter der Verschraubung; aus sechs Farbabplatzern wurden drei orange Perlen von 26 x 36 mm, aus den Rostläufern drei Perlen an den Füssen; jede ist nur in der Ansicht gezeichnet, der sie zugewandt ist."),
            ("Relief ornament, nipples, gaskets, hexagons, the squares of the plugs, nails and the end-grain hatch are not drawn.", "Reliefornament, Nippel, Dichtungen, Sechskante, die Vierkante der Stopfen, Nägel und die Hirnholzschraffur sind nicht gezeichnet.")),
        decisions(
            ("A see-through body: 30 headers, 45 columns and two hub bars as separate solids, the slits between sections and the slots between columns stay open; the two pipe stubs are hollow tubes.", "Ein durchsichtiger Körper: 30 Sammler, 45 Säulen und zwei Nabenstäbe als eigene Körper, die Schlitze zwischen den Gliedern und zwischen den Säulen bleiben offen; die zwei Rohrstutzen sind hohle Rohre."),
            ("Same numbers as the drawing, plus a brown-black flank 2 mm proud on the slit side of every header and column; the strap is six bands on six bones that meet at the hinge lines, so it folds by itself when released.", "Gleiche Zahlen wie in der Zeichnung, dazu eine braunschwarze Flanke, 2 mm vorstehend, an der Schlitzseite jedes Sammlers und jeder Säule; der Gurt besteht aus sechs Bändern an sechs Knochen, die sich an den Gelenklinien treffen, und faltet sich gelöst von selbst."),
            ("Unlit spot colours: the dark flanks take the place of shading, so that section parts from section and column from column; round parts are lofts with round sections, the replaced section has square columns and unbroken shoulders.", "Unbeleuchtete Schmuckfarben: die dunklen Flanken ersetzen die Schattierung, damit sich Glied von Glied und Säule von Säule trennt; runde Teile sind Lofts mit runden Schnitten, das ersetzte Glied hat kantige Säulen und ungebrochene Schultern."),
            ("No relief, no threads, no nails.", "Kein Relief, keine Gewinde, keine Nägel.")),
        NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        plank(f, f"bottom-board-{i}", PAL, [(0, 0), (1.2, 0), (1.2, .03), (0, .03)], a, b, OR, WOOD)
        for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
            plank(f, f"block-{j}{i}", PAL, [(x0, .03), (x1, .03), (x1, .1), (x0, .1)], a, b, MU, WOOD)
    for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
        plank(f, f"cross-board-{j}", PAL, [(x0, .1), (x1, .1), (x1, .122), (x0, .122)], -.4, .4, OR, WOOD)
    for i, (a, b) in enumerate([(-.4, -.2), (-.1, .1), (.2, .4)]):
        plank(f, f"deck-plank-{i}", PAL, [(0, .122), (1.2, .122), (1.2, .144), (0, .144)], a, b, MU, WOOD)
    bar(f, "sill-board", SILL, [(0, .159, .015, .125, 10), (1.2, .159, .015, .125, 10)], CR, WOOD, zc=.255, role="detail")
    bar(f, "hub-top", RAD, [(.15, .999, .03, .03, 4), (1.05, .999, .03, .03, 4)], MU, IRON)
    bar(f, "hub-bottom", RAD, [(.15, .299, .03, .03, 4), (1.05, .299, .03, .03, 4)], MU, IRON)
    for i in range(15):
        xc = .18 + .06 * i
        new = i == 9
        col(f, f"section-{i}", RAD, [(.254, xc, .019, .09, 14), (1.042, xc, .019, .09, 14)] if new else [(.254, xc, .019, .058, 6), (.29, xc, .019, .09, 6), (1.006, xc, .019, .09, 6), (1.042, xc, .019, .058, 6)], OR if new else TE, IRON)
        xd, d = (xc + .004, .0175) if i == 0 else (xc - .004, .0175) if i == 14 else (xc, .0215)
        shade(f, f"shade-{i}", [(.262, xd, d, .052, 10), (.296, xd, d, .083, 10), (1.0, xd, d, .083, 10), (1.034, xd, d, .052, 10)])
    for name, xc, zc in [("rear-right", .18, -.064), ("rear-left", .18, .064), ("front-right", 1.02, -.064), ("front-left", 1.02, .064)]:
        col(f, f"leg-{name}", RAD, [(.144, xc, .018, .021, 3), (.2, xc, .015, .015, 3), (.26, xc, .018, .021, 3)], BB, IRON, zc=zc)
    mark(f, "leg-rust-0", (.183, .172, -.077), (.015, .026, .015))
    mark(f, "leg-rust-1", (1.017, .172, -.077), (.015, .026, .015))
    for i, (x, y) in enumerate([(.3, .96), (.9, .42)]):
        mark(f, f"paint-chip-{i}", (x, y, -.078), (.018, .028, .015))
    bar(f, "plug-top", RAD, [(.12, .999, .024, .024, 2), (.15, .999, .028, .028, 2)], OR, IRON)
    bar(f, "plug-bottom", RAD, [(1.05, .299, .028, .028, 2), (1.08, .299, .024, .024, 2)], OR, IRON)
    bar(f, "valve-body", RAD, [(1.05, .999, .028, .028, 2), (1.075, .999, .024, .024, 2), (1.122, .999, .016, .016, 2)], MU, BRASS)
    bar(f, "valve-wheel", RAD, [(1.117, .999, .038, .038, 2), (1.147, .999, .038, .038, 2)], OR, BRASS)
    col(f, "valve-tail", RAD, [(.926, 1.088, .019, .019, 4), (.975, 1.088, .016, .016, 2)], MU, BRASS)
    col(f, "valve-stub", RAD, [(.864, 1.088, .015, .015, 2), (.926, 1.088, .015, .015, 2)], CR, PIPE, role="detail")
    bar(f, "return-body", RAD, [(.098, .299, .017, .017, 2), (.12, .299, .024, .024, 2), (.15, .299, .028, .028, 2)], MU, BRASS)
    col(f, "return-tail", RAD, [(.231, .115, .019, .019, 4), (.276, .115, .016, .016, 2)], MU, BRASS)
    col(f, "return-stub", RAD, [(.174, .115, .015, .015, 2), (.231, .115, .015, .015, 2)], CR, PIPE, role="detail")
    loop(f, .025, .003, near=-.092, far=.092, top=1.045, bottom=.119)
    col(f, "ratchet", STRAP, [(.56, .39, .028, .012, 8), (.6, .39, .032, .016, 8), (.68, .39, .032, .016, 8)], OR, STEEL, zc=-.111)
    f.write(
        decisions(
            ("Fifteen teal slabs with cut corners and open slits on two mustard hub bars, one square burnt-orange slab among them, on black feet over the pallet; the orange handwheel and the cream sill board are the small signals.", "Fünfzehn petrolfarbene Platten mit gebrochenen Ecken und offenen Schlitzen auf zwei senfgelben Nabenstäben, darunter eine kantige orange Platte, auf schwarzen Füssen über der Palette; das orange Handrad und das cremefarbene Fensterbrett sind die kleinen Signale."),
            ("Sections narrowed from 46 to 38 mm at 60 mm pitch, so the slits are 22 mm; feet 42 mm with a waist of 30 mm; handwheel thickened from 12 to 30 mm and widened to 76 mm; pipe stubs widened from 27 to 30 mm; strap 6 mm thick; bottom boards thickened from 22 to 30 mm inside the pallet height.", "Glieder von 46 auf 38 mm verschmälert im Raster 60 mm, die Schlitze also 22 mm; Füsse 42 mm mit 30 mm Taille; Handrad von 12 auf 30 mm verdickt und auf 76 mm verbreitert; Rohrstutzen von 27 auf 30 mm verbreitert; Gurt 6 mm dick; Bodenbretter innerhalb der Palettenhöhe von 22 auf 30 mm verdickt."),
            ("Headers and columns of a section are one slab, the slots between the columns close; valve body, bonnet and bushing are one piece, so is the union; five deck boards are three planks; chips counted down from three to two and enlarged to 36 x 56 mm, rust beads from three to two at 30 x 52 mm.", "Sammler und Säulen eines Glieds sind eine Platte, die Schlitze zwischen den Säulen schliessen sich; Ventilkörper, Oberteil und Reduzierstück sind ein Stück, ebenso die Verschraubung; fünf Deckbretter sind drei Planken; Abplatzer von drei auf zwei reduziert und auf 36 x 56 mm vergrössert, Rostperlen von drei auf zwei mit 30 x 52 mm."),
            ("Ratchet lever, strap tail, the bore of the stubs, the rounded nose of the sill board and all chamfers of the timber are left out.", "Ratschenhebel, Gurtende, die Bohrung der Stutzen, die runde Nase des Fensterbretts und alle Fasen am Holz entfallen.")),
        decisions(
            ("Fifteen separate slabs: the slits between the sections stay open in the body and show the mustard hub bars.", "Fünfzehn einzelne Platten: die Schlitze zwischen den Gliedern bleiben im Körper offen und zeigen die senfgelben Nabenstäbe."),
            ("Same numbers as the drawing, plus a brown-black flank 2.5 mm proud on the slit sides of every slab in place of shading; strap of six bands on six bones, 6 mm thick.", "Gleiche Zahlen wie in der Zeichnung, dazu eine braunschwarze Flanke, 2,5 mm vorstehend, an den Schlitzseiten jeder Platte anstelle einer Schattierung; Gurt aus sechs Bändern an sechs Knochen, 6 mm dick."),
            ("Boxy lofts for sections and hubs, round lofts for valve, union, plugs and stubs; the stubs are solid.", "Kantige Lofts für Glieder und Naben, runde Lofts für Ventil, Verschraubung, Stopfen und Stutzen; die Stutzen sind massiv."),
            ("No columns, no lever, no strap tail.", "Keine Säulen, kein Hebel, kein Gurtende.")),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
            plank(f, f"foot-{j}{i}", PAL, [(x0, 0), (x1, 0), (x1, .1), (x0, .1)], a, b, MU, WOOD)
    for j, (x0, x1) in enumerate([(.006, .145), (.5275, .6725), (1.055, 1.194)]):
        plank(f, f"cross-beam-{j}", PAL, [(x0, .1), (x1, .1), (x1, .132), (x0, .132)], -.394, .394, OR, WOOD)
    for i, (a, b) in enumerate([(-.4, -.22), (-.1, .1), (.22, .4)]):
        plank(f, f"deck-plank-{i}", PAL, [(0, .1), (1.2, .1), (1.2, .144), (0, .144)], a, b, MU, WOOD)
    plank(f, "sill-board", SILL, [(0, .144), (1.2, .144), (1.2, .194), (0, .194)], .15, .4, CR, WOOD, role="detail")
    col(f, "radiator-block-a", RAD, [(.254, .42, .27, .09, 14), (.99, .42, .27, .09, 14), (1.044, .42, .27, .05, 14)], TE, IRON)
    col(f, "radiator-replaced", RAD, [(.254, .7175, .0275, .09, 14), (1.044, .7175, .0275, .09, 14)], OR, IRON)
    col(f, "radiator-block-c", RAD, [(.254, .8975, .1525, .09, 14), (.99, .8975, .1525, .09, 14), (1.044, .8975, .1525, .05, 14)], TE, IRON)
    col(f, "leg-block-rear", RAD, [(.144, .189, .0365, .086, 10), (.254, .1875, .028, .074, 10)], BB, IRON)
    col(f, "leg-block-front", RAD, [(.144, 1.011, .0365, .086, 10), (.254, 1.0125, .028, .074, 10)], BB, IRON)
    bar(f, "valve-lump", RAD, [(1.05, .999, .03, .03, 2), (1.09, .999, .035, .035, 2), (1.147, .999, .035, .035, 2)], OR, BRASS)
    bar(f, "return-lump", RAD, [(.085, .299, .035, .035, 2), (.125, .299, .035, .035, 2), (.15, .299, .03, .03, 2)], OR, BRASS)
    mark(f, "paint-chip", (.27, .8, -.07), (.034, .046, .025))
    loop(f, .035, .004, near=-.093, far=.093, top=1.048, bottom=.118)
    f.write(
        decisions(
            ("One teal block with a wedge crown and one burnt-orange band where the replaced section stands, on two black leg blocks with the notch between them, two orange lumps for valve and union, a cream strap, a cream sill board, on a pallet of three mustard planks over orange beams.", "Ein petrolfarbener Block mit Keilkrone und einem orangen Band an der Stelle des ersetzten Glieds, auf zwei schwarzen Fussblöcken mit der Kerbe dazwischen, zwei orange Knollen für Ventil und Verschraubung, ein cremefarbener Gurt, ein cremefarbenes Fensterbrett, auf einer Palette aus drei senfgelben Planken über orangen Balken."),
            ("Replaced section widened from 46 to 55 mm; leg blocks 73 mm long and 172 mm deep, tapered upwards to 56 mm; lumps 70 mm; strap widened from 50 to 70 mm and thickened from 2 to 8 mm, lying outside the block all round (top at 1.052 m); sill board thickened from 30 to 50 mm and laid flush with the pallet edge.", "Ersetztes Glied von 46 auf 55 mm verbreitert; Fussblöcke 73 mm lang und 172 mm tief, nach oben auf 56 mm verjüngt; Knollen 70 mm; Gurt von 50 auf 70 mm verbreitert und von 2 auf 8 mm verdickt, ringsum aussen am Block (Oberkante 1,052 m); Fensterbrett von 30 auf 50 mm verdickt und bündig an die Palettenkante gelegt."),
            ("Fourteen sections merged into two teal blocks; each pair of feet is one block; valve with handwheel and union with their stubs are lumps; deck and cross boards are one 44 mm layer of three planks with three beams let in 12 mm below their top, on nine feet; one paint chip kept, enlarged to 68 x 92 mm.", "Vierzehn Glieder zu zwei petrolfarbenen Blöcken verschmolzen; jedes Fusspaar ist ein Block; Ventil mit Handrad und Verschraubung mit ihren Stutzen sind Knollen; Deck- und Querbretter sind eine 44-mm-Lage aus drei Planken mit drei 12 mm unter ihrer Oberkante eingelassenen Balken auf neun Füssen; ein Farbabplatzer bleibt, auf 68 x 92 mm vergrössert."),
            ("Slits, hub strings, plugs, ratchet, rust and bottom boards are not drawn.", "Schlitze, Nabenstränge, Stopfen, Ratsche, Rost und Bodenbretter sind nicht gezeichnet.")),
        decisions(
            ("A block on two legs with an open notch, the replaced section as its own orange solid, the strap as six bands on their bones.", "Ein Block auf zwei Beinen mit offener Kerbe, das ersetzte Glied als eigener oranger Körper, der Gurt als sechs Bänder an ihren Knochen."),
            ("Same numbers as the drawing; nothing reaches below the floor.", "Gleiche Zahlen wie in der Zeichnung; nichts reicht unter den Boden."),
            ("Square lofts with a wedge crown, round lumps, one ellipsoid chip standing 5 mm proud.", "Kantige Lofts mit Keilkrone, runde Knollen, ein Ellipsoid als Abplatzer, 5 mm vorstehend."),
            ("No sections, no fittings beyond the two lumps.", "Keine Glieder, keine Armaturen ausser den zwei Knollen.")),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    plank(f, "pallet-mass", PAL, [(0, 0), (.145, 0), (.145, .1), (.5275, .1), (.5275, 0), (.6725, 0), (.6725, .1), (1.055, .1), (1.055, 0), (1.2, 0), (1.2, .144), (0, .144)], -.4, .4, OR, WOOD)
    plank(f, "radiator-mass", RAD, [(.15, .144), (.35, .144), (.35, .254), (.85, .254), (.85, .144), (1.05, .144), (1.05, .99), (1.0, 1.044), (.2, 1.044), (.15, .99)], -.1, .1, TE, IRON)
    plank(f, "sill-board", SILL, [(0, .144), (1.2, .144), (1.2, .219), (0, .219)], .13, .38, CR, WOOD, role="detail")
    f.write(
        decisions(
            ("Three filled shapes: a teal radiator with the notch between its feet and a wedge crown, a cream sill strip beside it, on a burnt-orange pallet with its fork openings.", "Drei gefüllte Formen: ein petrolfarbener Heizkörper mit der Kerbe zwischen den Füssen und einer Keilkrone, daneben ein cremefarbener Fensterbrettstreifen, auf einer orangen Palette mit ihren Gabelöffnungen."),
            ("Widened as the realistic drawing states: radiator depth from 180 to 200 mm, each leg to 200 mm of length, sill board from 30 to 75 mm; the crown is cut by 50 mm at both ends.", "Verbreitert wie in der realistischen Zeichnung angegeben: Heizkörpertiefe von 180 auf 200 mm, jedes Bein auf 200 mm Länge, Fensterbrett von 30 auf 75 mm; die Krone ist an beiden Enden um 50 mm gebrochen."),
            ("Sections, hubs and feet are one outline; the pallet is one outline.", "Glieder, Naben und Füsse sind ein Umriss; die Palette ist ein Umriss."),
            ("Valve, union, strap, the replaced section and every trace of use are left out: all are under 100 mm.", "Ventil, Verschraubung, Gurt, das ersetzte Glied und alle Gebrauchsspuren entfallen: alle sind kleiner als 100 mm.")),
        decisions(
            ("Three extrusions, each on its own bone: radiator, sill board, pallet.", "Drei Extrusionen, jede an ihrem eigenen Knochen: Heizkörper, Fensterbrett, Palette."),
            ("Same outlines as the drawing.", "Gleiche Umrisse wie in der Zeichnung."),
            ("The notch under the radiator and the fork openings stay open.", "Die Kerbe unter dem Heizkörper und die Gabelöffnungen bleiben offen."),
            ("No strap body at this scale; its bones carry nothing.", "Kein Gurtkörper in diesem Massstab; seine Knochen tragen nichts.")),
    )


s50()
s100()
s200()
s500()
