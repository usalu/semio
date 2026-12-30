"""🌀 Retro: ten used swirl diffusers in a mesh box, cream faces with brown-black starbursts behind a teal lattice, one orange and one mustard plenum box on top, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-swirl-diffuser-crate.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG = "used-swirl-diffuser-crate"
FOLDER = next(kit.CATALOG.glob("*/" + SLUG)).relative_to(kit.CATALOG).as_posix()
CT, ME, ST, D1, DC, HR, HF, CG = "crate", "mesh", "stack", "diffuser-1", "duct-collar", "hangers-rear", "hangers-front", "ceiling-grid"
ZINC, WHITE, BLADE, WOOD, FLEX = "galvanised-steel", "powder-coated-steel", "black-polystyrene", "softwood", "aluminium-flex"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used swirl diffusers in their mesh box: a teal lattice between brown-black rim and base on splayed burnt-orange feet, cream faces with brown-black starbursts of tapered blades, plenum boxes in alternating burnt orange and mustard, a brown-black torn duct end over the edge.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Drallauslässe in ihrer Gitterbox gezeichnet: ein petrolfarbenes Gitter zwischen braunschwarzem Rand und Grundrahmen auf gespreizten gebranntorangen Füssen, cremefarbene Frontplatten mit braunschwarzen Strahlensternen aus konischen Lamellen, Anschlusskästen abwechselnd in Gebranntorange und Senfgelb, ein braunschwarzes, gerissenes Rohrende über der Kante."}


def quad(a0, b0, a1, b1):
    """▭ A rectangle between two hand-set corners."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def loops(rings):
    """🧵 An outline and its openings as one path."""
    return " ".join("M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in ring) + " Z" for ring in rings)


def sheet(f, id, bone, plane, outline, a, b, ink, material, holes=(), key=(), pen=None, views=kit.VIEWS, role="body"):
    """🧩 A plate in world rest metres with openings: `xy` outline (ahead, up) swept across, `yz` outline (left, up) swept ahead, `zx` outline (ahead, left) swept up; `key` names the views with a key line."""
    ox, oy, _ = f.rest[bone]["o"]
    p, q = [s[0] for s in outline], [s[1] for s in outline]
    p0, p1, q0, q1 = min(p), max(p), min(q), max(q)
    (x0, x1), (y0, y1), (z0, z1) = {"xy": ((p0, p1), (q0, q1), (a, b)), "yz": ((a, b), (q0, q1), (p0, p1)), "zx": ((p0, p1), (a, b), (q0, q1))}[plane]
    rank = {"elevation": 2 - z0, "front": x1, "plan": y1}
    face = {"xy": "elevation", "yz": "front", "zx": "plan"}[plane]
    side = {"elevation": quad(x0, y0, x1, y1), "front": quad(z0, y0, z1, y1), "plan": quad(x0, z0, x1, z1)}
    for view in views:
        rings = [outline, *holes] if view == face else [side[view]]
        if view == "elevation":
            rings = [[(u - ox, v - oy) for u, v in ring] for ring in rings]
        geometry = {"kind": "path", "d": loops(rings)} if len(rings) > 1 else {"kind": "poly", "points": pts(rings[0], kit.r4), "closed": True}
        f.shape((view,), {**f.base(id, bone, ink, round(rank[view], 4), "detail" if view in key else role, pen=pen), **geometry})
    local = {"xy": lambda u, v: (u - ox, v - oy), "yz": lambda u, v: (v - oy, u), "zx": lambda u, v: (v, u - ox)}[plane]
    shift = {"xy": 0, "yz": ox, "zx": oy}[plane]
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts([local(*s) for s in outline]), "plane": plane, "from": kit.r5(a - shift), "to": kit.r5(b - shift), **({"holes": [pts([local(*s) for s in h]) for h in holes]} if holes else {})})


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦 A square part between hand-set faces."""
    sheet(f, id, bone, "xy", quad(x0, y0, x1, y1), z0, z1, ink, material, **kw)


def lattice(f, id, plane, p0, p1, q0, q1, a, b, uprights, levels, wire):
    """🕸 One mesh wall as a single sheet: the openings between hand-set wire axes, its hem tucked under the frame."""
    h = wire / 2
    cuts = lambda lo, hi, axes: list(zip([lo + h] + [c + h for c in axes], [c - h for c in axes] + [hi - h]))
    sheet(f, id, ME, plane, quad(p0, q0, p1, q1), a, b, TE, ZINC, holes=[quad(u0, v0, u1, v1) for u0, u1 in cuts(p0, p1, uprights) for v0, v1 in cuts(q0, q1, levels)])


def pipe(f, id, bone, axis, cx, c, r, bore, a, b, ink, material, n):
    """🥫 A round part: axis `y` stands at (cx, left c), axis `z` lies across the box at (cx, height c); hollow when `bore` is set."""
    ox, oy, _ = f.rest[bone]["o"]
    ring = arc(cx, c, r, r, n=n)
    hole = [arc(cx, c, bore, bore, n=n)] if bore else []
    (y0, y1), (z0, z1) = ((a, b), (c - r, c + r)) if axis == "y" else ((c - r, c + r), (a, b))
    face = "plan" if axis == "y" else "elevation"
    for view, rank, flat in (("elevation", 2 - z0, quad(cx - r, y0, cx + r, y1)), ("front", cx + r, quad(z0, y0, z1, y1)), ("plan", y1, quad(cx - r, z0, cx + r, z1))):
        rings = [ring, *hole] if view == face else [flat]
        if view == "elevation":
            rings = [[(u - ox, v - oy) for u, v in points] for points in rings]
        f.shape((view,), {**f.base(id, bone, ink, round(rank, 4)), **({"kind": "path", "d": loops(rings)} if len(rings) > 1 else {"kind": "poly", "points": pts(rings[0], kit.r4), "closed": True})})
    profile = [(a, bore), (a, r), (b, r), (b, bore), (a, bore)] if bore else [(a, 0), (a, r), (b, r), (b, 0)]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": pts(profile), "axis": [0, 1, 0], "origin": [kit.r5(cx - ox), kit.r5(-oy), kit.r5(c)]} if axis == "y" else {"profile": pts(profile), "axis": [0, 0, 1], "origin": [kit.r5(cx - ox), kit.r5(c - oy), 0]})


def star(cx, c, hub, tip, w0, w1, teeth, start=0, gap=None):
    """🌟 The starburst of a face: blades widening from the hub to the tip, the blade number `gap` broken out."""
    out = []
    for k in range(teeth):
        a, d0, d1 = math.radians(start + 360 * k / teeth), w0 / 2 / hub, w1 / 2 / tip
        for r, t in ((hub, a - d0), (tip, a - d1), (tip, a + d1), (hub, a + d0)):
            if k != gap or r == hub:
                out.append((cx + r * math.cos(t), c + r * math.sin(t)))
    return out


def smudge(f, id, cx, c, a0, a1, r0, r1, z0, z1):
    """🌫 One dust crescent beyond the blade tips of a near face, thickest in its middle."""
    sheet(f, id, ST, "xy", arc(cx, c, r1, r1, a0, a1, 8) + arc(cx, c, r0, r0 - .006, a1, a0, 8), z0, z1, MU, WHITE, role="texture", views=("elevation",))


def film(f, id, bone, outline, wipes, top, material=ZINC):
    """🧹 The dust lying on a plenum top with the wipe marks left open."""
    sheet(f, id, bone, "zx", outline, top, top + .001, CR, material, holes=wipes, role="texture", views=("plan",))


def feet(f, outline, depth):
    """🦶 Four splayed feet from one hand-set outline of the rear foot."""
    for row, s in (("rear", 1), ("front", -1)):
        for side, z0, z1 in (("right", -.4175, depth - .4175), ("left", .4175 - depth, .4175)):
            sheet(f, f"foot-{row}-{side}", CT, "xy", [(s * x, y) for x, y in outline], z0, z1, OR, ZINC)


def posts(f, outline, depth):
    """🏛 Four corner posts, thinner towards the rim, from one hand-set outline of the rear post."""
    for row, s in (("rear", 1), ("front", -1)):
        for side, z0, z1 in (("right", -.4175, depth - .4175), ("left", .4175 - depth, .4175)):
            sheet(f, f"post-{row}-{side}", CT, "xy", [(s * x, y) for x, y in outline], z0, z1, TE, ZINC)


def rods(f, y0, y1, rear, front, ink=BB):
    """🪝 Four hanger rods folded along the lid, each pair on its own hinge."""
    for name, bone, x0, x1, (a, b) in (("rear", HR, .07, .53, rear), ("front", HF, .07, .53, front)):
        for side, z0, z1 in (("right", -b, -a), ("left", a, b)):
            f.slab(f"hanger-{name}-{side}", bone, quad(x0, y0, x1, y1), z0, z1, ink, ZINC, (round(2 - z0, 4), x1, y1))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    feet(f, [(-.6, 0), (-.496, 0), (-.46, .1), (-.62, .1)], .1)
    sheet(f, "base-frame", CT, "zx", quad(-.62, -.4175, .62, .4175), .1, .15, BB, ZINC, holes=[quad(-.58, -.3775, .58, .3775)])
    for i, (z0, z1) in enumerate([(-.4, -.244), (-.239, -.083), (-.078, .078), (.083, .239), (.244, .4)], 1):
        box(f, f"floor-board-{i}", CT, -.6, .6, .15, .17, z0, z1, MU if i % 2 else OR, WOOD)
    posts(f, [(-.62, .15), (-.576, .15), (-.59, .93), (-.62, .93)], .04)
    sheet(f, "top-rim", CT, "zx", quad(-.62, -.4175, .62, .4175), .93, .97, BB, ZINC, holes=[quad(-.594, -.3915, .594, .3915)])
    box(f, "mid-rail", CT, -.58, .58, .55, .58, -.4165, -.4055, MU, ZINC)
    sheet(f, "flap-frame", CT, "xy", quad(-.57, .58, .57, .93), -.4175, -.4085, OR, ZINC, holes=[[(-.545, .615), (-.535, .605), (.535, .605), (.545, .615), (.545, .895), (.535, .905), (-.535, .905), (-.545, .895)]])
    sheet(f, "sign-plate", CT, "xy", [(-.13, .2), (-.12, .19), (.12, .19), (.13, .2), (.13, .33), (.12, .34), (-.12, .34), (-.13, .33)], -.4145, -.4085, MU, ZINC)
    sheet(f, "label-ghost", CT, "xy", [(-.09, .228), (.074, .224), (.092, .246), (.092, .302), (-.09, .306)], -.4165, -.4145, CR, ZINC)
    ax = [-.45, -.35, -.25, -.15, -.05, .05, .15, .25, .35, .45]
    lattice(f, "mesh-near-low", "xy", -.585, .585, .145, .555, -.408, -.402, [-.55, *ax, .55], [.2175, .3175, .4175, .5175], .009)
    lattice(f, "mesh-near-flap", "xy", -.55, .55, .6, .91, -.408, -.402, ax, [.7075, .8075], .009)
    lattice(f, "mesh-far", "xy", -.585, .585, .145, .935, .402, .408, [-.55, *ax, .55], [.2175, .3175, .4175, .5175, .6175, .7175, .8175], .009)
    for tag, a, b in [("rear", -.608, -.602), ("front", .602, .608)]:
        lattice(f, f"mesh-{tag}", "yz", -.385, .385, .145, .935, a, b, [-.3, -.2, -.1, 0, .1, .2, .3], [.2175, .3175, .4175, .5175, .6175, .7175, .8175], .009)
    for unit, x, side, ink, fit in [("u1", -.3, -1, OR, MU), ("u2", .3, -1, OR, MU), ("u7", -.3, 1, MU, OR), ("u8", .3, 1, MU, OR)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"{unit}-face", ST, x - .2975, x + .2975, .17, .765, *at(.3665, .3545), CR, WHITE, key=("elevation",))
        box(f, f"{unit}-plenum", ST, x - .2835, x + .2835, .184, .751, *at(.3545, .2285), ink, ZINC)
        pipe(f, f"{unit}-spigot", ST, "z", x, .4675, .099, 0, *at(.2285, .1835), fit, ZINC, 28)
        sheet(f, f"{unit}-swirl", ST, "xy", star(x, .4675, .07, .205, .008, .028, 24, gap=15 if unit == "u1" else None), *at(.3695, .3665), BB, BLADE)
        pipe(f, f"{unit}-hub", ST, "z", x, .4675, .052, 0, *at(.3715, .3695), CR, WHITE, 24)
        pipe(f, f"{unit}-screw-cap", ST, "z", x, .4675, .022, 0, *at(.3735, .3715), MU, WHITE, 16)
    for unit, x, side, ink, fit in [("u3", -.3, -1, MU, OR), ("u4", .3, -1, MU, OR), ("u5", -.3, 1, OR, MU), ("u6", .3, 1, OR, MU)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"{unit}-face", ST, x - .2975, x + .2975, .17, .765, *at(.0005, .0125), CR, WHITE)
        box(f, f"{unit}-plenum", ST, x - .2835, x + .2835, .184, .751, *at(.0125, .1385), ink, ZINC)
        pipe(f, f"{unit}-spigot", ST, "z", x, .4675, .099, 0, *at(.1385, .1835), fit, ZINC, 28)
    for unit, bone, x, ink, fit in [("u9", ST, -.3, OR, MU), ("d1", D1, .3, MU, OR)]:
        box(f, f"{unit}-face", bone, x - .2975, x + .2975, .766, .778, -.2975, .2975, CR, WHITE)
        sheet(f, f"{unit}-plenum", bone, "zx", quad(x - .2835, -.2835, x + .2835, .2835), .778, .896, ink, ZINC, holes=[quad(x - .2755, -.2755, x + .2755, .2755)])
        sheet(f, f"{unit}-lid", bone, "zx", quad(x - .2835, -.2835, x + .2835, .2835), .896, .904, ink, ZINC, holes=[arc(x, 0, .09, .09, n=28)])
        pipe(f, f"{unit}-spigot", bone, "y", x, 0, .099, .087, .9, .949, fit, ZINC, 28)
        for row, a in (("rear", x - .22), ("front", x + .22)):
            for side, z0, z1 in (("right", -.2835, -.2755), ("left", .2755, .2835)):
                box(f, f"{unit}-lug-{row}-{side}", bone, a - .02, a + .02, .904, .934, z0, z1, TE, ZINC)
    sheet(f, "d1-swirl", D1, "zx", star(.3, 0, .07, .205, .008, .028, 24), .763, .766, BB, BLADE)
    pipe(f, "d1-hub", D1, "y", .3, 0, .052, 0, .761, .763, CR, WHITE, 24)
    pipe(f, "d1-screw-cap", D1, "y", .3, 0, .022, 0, .759, .761, MU, WHITE, 16)
    pipe(f, "u9-duct-remnant", ST, "y", -.3, 0, .109, .099, .918, .967, BB, FLEX, 28)
    for tag, x0, x1, end in [("a", -.42, -.35, .84), ("b", -.342, -.262, .812), ("c", -.254, -.18, .852)]:
        sheet(f, f"u9-duct-tail-{tag}", ST, "yz", [(-.092, .904), (-.092, .928), (-.262, .932), (-.302, .92), (-.328, .892), (-.346, end), (-.322, end), (-.306, .886), (-.286, .904)], x0, x1, BB, FLEX)
    for i, z in enumerate((-.15, -.2, -.25), 1):
        box(f, f"u9-duct-rib-{i}", ST, -.42, -.18, .926, .937, z - .006, z + .006, MU, FLEX)
    for i, (cx, a0, a1, r1) in enumerate([(-.3, 22, 78, .25), (-.3, 112, 164, .243), (-.3, 286, 338, .247), (.3, 38, 98, .246), (.3, 150, 214, .251), (.3, 248, 302, .242)], 1):
        smudge(f, f"{'u1' if cx < 0 else 'u2'}-dust-{i}", cx, .4675, a0, a1, .215, r1, -.3675, -.3665)
    film(f, "u9-dust", ST, [(-.552, -.07), (-.45, -.082), *arc(-.3, 0, .104, .104, 232, -52, 18), (-.15, -.082), (-.05, -.066), (-.036, .02), (-.052, .11), (-.04, .19), (-.07, .246), (-.17, .236), (-.26, .252), (-.36, .238), (-.45, .25), (-.535, .232), (-.558, .15), (-.546, .06), (-.562, -.01)], [[(-.53, .115), (-.5, .095), (-.36, .185), (-.39, .205)]], .904)
    for i, (x, z) in enumerate([(-.52, -.14), (-.49, -.2), (-.455, -.15), (-.12, -.15), (-.07, -.21), (-.1, -.235)], 1):
        film(f, f"u9-dust-dot-{i}", ST, arc(x, z, .012, .012, n=10), [], .904)
    film(f, "d1-dust", D1, [(.045, -.21), (.12, -.232), (.23, -.22), (.33, -.238), (.45, -.224), (.548, -.2), (.56, -.09), (.546, .03), (.562, .14), (.54, .226), (.43, .236), (.31, .222), (.2, .24), (.09, .228), (.04, .17), (.054, .05), (.038, -.08)], [arc(.3, 0, .104, .104, n=28), [(.08, -.16), (.11, -.185), (.2, -.1), (.17, -.075)], [(.4, .12), (.43, .1), (.52, .17), (.49, .19)]], .904)
    sheet(f, "d1-dust-fringe", D1, "yz", [(-.25, .896), (.25, .896), (.25, .87), (.2, .852), (.15, .874), (.09, .846), (.03, .868), (-.04, .85), (-.1, .876), (-.17, .856), (-.22, .878), (-.25, .864)], .5835, .5845, CR, ZINC, role="texture", views=("front",))
    sheet(f, "ceiling-grid", CG, "zx", quad(-.5995, -.315, .5995, .315), .765, .804, TE, WHITE, holes=[quad(-.5755, -.2865, -.012, .2865), quad(.012, -.2865, .5755, .2865)])
    pipe(f, "duct-collar", DC, "y", .3, 0, .109, .1, .78, .884, BB, FLEX, 28)
    rods(f, .915, .928, (.26, .273), (.245, .258))
    f.write(decisions(
        ("Two cream faces with brown-black starbursts behind an open teal lattice, held between a brown-black rim and base on splayed burnt-orange feet; above them one burnt-orange and one mustard plenum box, from the end four box profiles in alternating inks.", "Zwei cremefarbene Frontplatten mit braunschwarzen Strahlensternen hinter einem offenen petrolfarbenen Gitter, gefasst von braunschwarzem Rand und Grundrahmen auf gespreizten gebranntorangen Füssen; darüber ein gebranntoranger und ein senfgelber Anschlusskasten, von der Stirn vier Kastenprofile in wechselnden Farben."),
        ("Envelope 1.24 x 0.835 x 0.97 m as the asset. Feet narrow from 160 to 104 mm, posts from 44 to 30 mm, blades widen from 8 mm at the hub to 28 mm at the tip; face plates are drawn 12 mm, box walls 8 mm, hanger rods 13 mm thick.", "Hüllmass 1,24 x 0,835 x 0,97 m wie das Asset. Füsse verjüngen sich von 160 auf 104 mm, Pfosten von 44 auf 30 mm, Lamellen verbreitern sich von 8 mm an der Nabe auf 28 mm an der Spitze; Frontplatten sind 12 mm, Kastenwände 8 mm, Abhängestangen 13 mm dick gezeichnet."),
        ("The 50 mm mesh is a lattice of 9 mm bars at 100 mm, set so that every screw cap sits in an open cell; 24 blades and their ring are one starburst, the broken blade is a clear gap at the lower left; the torn duct end is three strips with three mustard ribs; the ceiling grid is one two-field frame. Dust is a cut shape: three mustard crescents beyond the blade tips of each near face, a cream film on both plenum tops with finger wipes left open and six loose dots beside the left spigot, and a cream scalloped fringe down the end of the right box.", "Das 50-mm-Gitter ist ein Raster aus 9-mm-Stäben im Abstand von 100 mm, so gesetzt, dass jede Schraubkappe in einer offenen Masche sitzt; 24 Lamellen und ihr Ring sind ein Strahlenstern, die ausgebrochene Lamelle ist eine klare Lücke unten links; das gerissene Rohrende besteht aus drei Streifen mit drei senfgelben Rippen; das Deckenraster ist ein Rahmen mit zwei Feldern. Staub ist ein Scherenschnitt: drei senfgelbe Sicheln jenseits der Lamellenspitzen jeder vorderen Frontplatte, ein cremefarbener Film auf beiden Kastendeckeln mit offen gelassenen Wischspuren und sechs losen Punkten neben dem linken Stutzen sowie ein cremefarbener Bogensaum an der Stirn des rechten Kastens."),
        ("Lugs of the standing diffusers, dust arcs round the caps, dust on the far faces and on the mesh box, rust strokes, rivets, flap latches and the blades of faces that no pose uncovers.", "Laschen der stehenden Auslässe, Staubbögen um die Kappen, Staub auf den hinteren Frontplatten und an der Gitterbox, Roststriche, Niete, Klappenriegel und die Lamellen der Frontplatten, die keine Pose freilegt.")),
        decisions(
        ("The cut-out in the round: every ink mass of the drawing is one unlit solid.", "Der Scherenschnitt als Körper: jede Farbfläche der Zeichnung ist ein unbeleuchtetes Volumen."),
        ("Same sizes and thickenings as the drawing; starburst, hub and cap stand 3, 5 and 7 mm proud of the face, every dust shape 1 mm proud of its sheet.", "Gleiche Masse und Verdickungen wie die Zeichnung; Strahlenstern, Nabe und Kappe stehen 3, 5 und 7 mm vor der Platte, jede Staubform 1 mm vor ihrem Blech."),
        ("Both upper boxes are hollow: walls, a lid with a round opening and an open spigot. The standing boxes are closed prisms, because their spigots abut. Each mesh wall is one sheet with openings.", "Beide oberen Kästen sind hohl: Wände, ein Deckel mit runder Öffnung und ein offener Stutzen. Die stehenden Kästen sind geschlossene Prismen, weil ihre Stutzen aneinanderstossen. Jede Gitterwand ist eine Platte mit Öffnungen."),
        ("Everything the drawing omits, and the hollow of the posts.", "Alles, was die Zeichnung weglässt, und der Hohlraum der Pfosten.")), NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    feet(f, [(-.6, 0), (-.5, 0), (-.46, .1), (-.62, .1)], .1)
    sheet(f, "base-frame", CT, "zx", quad(-.62, -.4175, .62, .4175), .1, .15, BB, ZINC, holes=[quad(-.575, -.3725, .575, .3725)])
    box(f, "floor-deck", CT, -.6, .6, .15, .17, -.4, .4, MU, WOOD)
    posts(f, [(-.62, .15), (-.572, .15), (-.586, .93), (-.62, .93)], .042)
    sheet(f, "top-rim", CT, "zx", quad(-.62, -.4175, .62, .4175), .93, .97, BB, ZINC, holes=[quad(-.59, -.3875, .59, .3875)])
    sheet(f, "flap-frame", CT, "xy", quad(-.572, .555, .572, .93), -.4175, -.4035, OR, ZINC, holes=[quad(-.54, .6, .54, .9)])
    box(f, "sign-plate", CT, -.13, .13, .19, .33, -.4165, -.4035, MU, ZINC)
    lattice(f, "mesh-near", "xy", -.59, .59, .145, .935, -.403, -.389, [-.45, -.15, .15, .45], [.3175, .7525], .018)
    lattice(f, "mesh-far", "xy", -.59, .59, .145, .935, .398, .412, [-.45, -.15, .15, .45], [.3175, .6175, .7825], .018)
    for tag, a, b in [("rear", -.614, -.6), ("front", .6, .614)]:
        lattice(f, f"mesh-{tag}", "yz", -.39, .39, .145, .935, a, b, [-.2, 0, .2], [.3175, .6175, .7825], .018)
    for unit, x, side, ink in [("u1", -.3, -1, OR), ("u2", .3, -1, OR), ("u7", -.3, 1, MU), ("u8", .3, 1, MU)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"{unit}-face", ST, x - .2975, x + .2975, .17, .765, *at(.3665, .3465), CR, WHITE, key=("elevation",))
        box(f, f"{unit}-plenum", ST, x - .2835, x + .2835, .184, .751, *at(.3465, .2285), ink, ZINC)
        sheet(f, f"{unit}-swirl", ST, "xy", star(x, .4675, .085, .212, .02, .06, 12, start=15, gap=7 if unit == "u1" else None), *at(.3715, .3665), BB, BLADE)
        pipe(f, f"{unit}-hub", ST, "z", x, .4675, .05, 0, *at(.3755, .3715), CR, WHITE, 20)
    for unit, x, side, ink in [("u3", -.3, -1, MU), ("u4", .3, -1, MU), ("u5", -.3, 1, OR), ("u6", .3, 1, OR)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"{unit}-face", ST, x - .2975, x + .2975, .17, .765, *at(.0005, .0205), CR, WHITE)
        box(f, f"{unit}-plenum", ST, x - .2835, x + .2835, .184, .751, *at(.0205, .1385), ink, ZINC)
    for tag, x, a, b in [("right-rear", -.3, -.2285, -.1385), ("right-front", .3, -.2285, -.1385), ("left-rear", -.3, .1385, .2285), ("left-front", .3, .1385, .2285)]:
        pipe(f, f"spigot-pair-{tag}", ST, "z", x, .4675, .099, 0, a, b, TE, ZINC, 22)
    for unit, bone, x, ink, fit in [("u9", ST, -.3, OR, MU), ("d1", D1, .3, MU, OR)]:
        box(f, f"{unit}-face", bone, x - .2975, x + .2975, .766, .784, -.2975, .2975, CR, WHITE)
        sheet(f, f"{unit}-plenum", bone, "zx", quad(x - .2835, -.2835, x + .2835, .2835), .784, .89, ink, ZINC, holes=[quad(x - .2685, -.2685, x + .2685, .2685)])
        sheet(f, f"{unit}-lid", bone, "zx", quad(x - .2835, -.2835, x + .2835, .2835), .89, .904, ink, ZINC, holes=[arc(x, 0, .085, .085, n=22)])
        pipe(f, f"{unit}-spigot", bone, "y", x, 0, .1, .08, .9, .949, fit, ZINC, 22)
    sheet(f, "d1-swirl", D1, "zx", star(.3, 0, .085, .212, .02, .06, 12, start=15), .761, .766, BB, BLADE)
    pipe(f, "d1-hub", D1, "y", .3, 0, .05, 0, .757, .761, CR, WHITE, 20)
    pipe(f, "u9-duct-remnant", ST, "y", -.3, 0, .12, .1, .92, .967, BB, FLEX, 22)
    sheet(f, "u9-duct-tail", ST, "yz", [(-.1, .904), (-.1, .934), (-.27, .934), (-.32, .91), (-.35, .82), (-.318, .82), (-.296, .89), (-.284, .904)], -.42, -.18, BB, FLEX)
    smudge(f, "u1-dust", -.3, .4675, 20, 110, .224, .262, -.3685, -.3665)
    smudge(f, "u2-dust", .3, .4675, 190, 280, .224, .262, -.3685, -.3665)
    film(f, "u9-dust", ST, [(-.55, .11), (-.42, .135), (-.3, .128), (-.17, .14), (-.05, .115), (-.045, .225), (-.2, .24), (-.38, .226), (-.55, .24)], [[(-.5, .15), (-.46, .15), (-.38, .21), (-.42, .21)]], .904)
    film(f, "d1-dust", D1, [(.05, -.2), (.2, -.22), (.4, -.205), (.55, -.215), (.555, 0), (.545, .21), (.38, .22), (.2, .205), (.05, .218), (.042, .02)], [arc(.3, 0, .106, .106, n=22), [(.08, -.15), (.13, -.17), (.2, -.09), (.15, -.07)]], .904)
    sheet(f, "ceiling-grid", CG, "zx", quad(-.5995, -.315, .5995, .315), .765, .806, TE, WHITE, holes=[quad(-.5695, -.285, -.015, .285), quad(.015, -.285, .5695, .285)])
    pipe(f, "duct-collar", DC, "y", .3, 0, .12, .101, .786, .884, BB, FLEX, 22)
    rods(f, .905, .925, (.255, .275), (.231, .251))
    f.write(decisions(
        ("The poster of the box: two cream faces with twelve-pointed brown-black starbursts in a wide teal lattice, a burnt-orange flap frame, brown-black rim and base, and the orange and mustard pair of plenum boxes above.", "Das Plakat der Box: zwei cremefarbene Frontplatten mit zwölfstrahligen braunschwarzen Sternen in einem weiten petrolfarbenen Gitter, ein gebranntoranger Klappenrahmen, braunschwarzer Rand und Grundrahmen und darüber das Paar aus orangem und senfgelbem Anschlusskasten."),
        ("Envelope as the asset. Mesh bars 18 mm, hanger rods and face plates 20 and 18 to 20 mm, plenum walls 15 mm, posts 48 to 34 mm; twelve blades widen from 20 to 60 mm.", "Hüllmass wie das Asset. Gitterstäbe 18 mm, Abhängestangen 20 mm, Frontplatten 18 bis 20 mm, Kastenwände 15 mm, Pfosten 48 bis 34 mm; zwölf Lamellen verbreitern sich von 20 auf 60 mm."),
        ("Mesh at about 300 mm lengthwise and 200 mm across, clear of both starbursts' hubs; 24 blades become 12 with the broken one still a gap; five boards become one deck, mid rail and flap one frame, two abutting spigots one teal drum, the torn duct end one flap; the dust is one mustard crescent of 38 mm beyond the tips of each near face and one cream film per plenum top with a single wipe.", "Gitter mit rund 300 mm Teilung längs und 200 mm quer, frei von den Naben beider Sterne; aus 24 Lamellen werden 12, die ausgebrochene bleibt eine Lücke; fünf Bretter werden ein Boden, Mittelriegel und Klappe ein Rahmen, zwei aneinanderstossende Stutzen eine petrolfarbene Trommel, das gerissene Rohrende ein Lappen; der Staub ist eine senfgelbe Sichel von 38 mm jenseits der Spitzen jeder vorderen Frontplatte und ein cremefarbener Film je Kastendeckel mit einer einzigen Wischspur."),
        ("Screw caps, label ghost, duct ribs, suspension lugs, the dust dots and the dust fringe on the box end.", "Schraubkappen, Etikettenspur, Rohrrippen, Abhängelaschen, die Staubpunkte und der Staubsaum an der Kastenstirn.")),
        decisions(
        ("One unlit solid per ink mass of the drawing.", "Ein unbeleuchtetes Volumen je Farbfläche der Zeichnung."),
        ("Same thickenings as the drawing; starburst and hub stand 5 and 9 mm proud, dust crescents 2 mm and dust films 1 mm.", "Gleiche Verdickungen wie die Zeichnung; Strahlenstern und Nabe stehen 5 und 9 mm vor, Staubsicheln 2 mm und Staubfilme 1 mm."),
        ("The two upper boxes stay hollow with a lid opening and an open spigot; the eight standing ones are closed prisms.", "Die beiden oberen Kästen bleiben hohl mit Deckelöffnung und offenem Stutzen; die acht stehenden sind geschlossene Prismen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    feet(f, [(-.61, 0), (-.5, 0), (-.46, .1), (-.62, .1)], .11)
    sheet(f, "base-frame", CT, "zx", quad(-.62, -.4175, .62, .4175), .1, .16, BB, ZINC, holes=[quad(-.57, -.3675, .57, .3675)])
    box(f, "floor-deck", CT, -.57, .57, .11, .17, -.3675, .3675, MU, WOOD)
    posts(f, [(-.62, .16), (-.566, .16), (-.58, .92), (-.62, .92)], .05)
    sheet(f, "top-rim", CT, "zx", quad(-.62, -.4175, .62, .4175), .92, .97, BB, ZINC, holes=[quad(-.584, -.3815, .584, .3815)])
    box(f, "flap-rail", CT, -.572, .572, .71, .765, -.4175, -.3815, OR, ZINC)
    lattice(f, "mesh-near", "xy", -.59, .59, .15, .93, -.4125, -.3825, [0], [], .036)
    lattice(f, "mesh-far", "xy", -.59, .59, .15, .93, .3825, .4125, [0], [.74], .036)
    for tag, a, b in [("rear", -.616, -.6), ("front", .6, .616)]:
        lattice(f, f"mesh-{tag}", "yz", -.39, .39, .15, .93, a, b, [0], [.74], .036)
    for tag, z0, z1, ink in [("1", -.3365, -.1835, OR), ("2", -.1835, -.03, MU), ("3", .03, .1835, OR), ("4", .1835, .3365, MU)]:
        box(f, f"row-{tag}", ST, -.5835, .5835, .184, .751, z0, z1, ink, ZINC)
    box(f, "faces-middle", ST, -.5975, .5975, .17, .765, -.03, .03, CR, WHITE)
    for unit, x0, x1, side in [("u1", -.5975, -.01, -1), ("u2", .01, .5975, -1), ("u7", -.5975, -.01, 1), ("u8", .01, .5975, 1)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"{unit}-face", ST, x0, x1, .17, .765, *at(.3665, .3365), CR, WHITE, key=("elevation",))
        sheet(f, f"{unit}-swirl", ST, "xy", star(-.3 if x0 < 0 else .3, .44, .1, .225, .04, .1, 8, start=22.5), *at(.3745, .3665), BB, BLADE)
    for unit, bone, x, ink, fit in [("u9", ST, -.3, OR, MU), ("d1", D1, .3, MU, OR)]:
        box(f, f"{unit}-face", bone, x - .2975, x + .2975, .766, .796, -.2975, .2975, CR, WHITE)
        sheet(f, f"{unit}-plenum", bone, "zx", quad(x - .2835, -.2835, x + .2835, .2835), .796, .904, ink, ZINC, holes=[arc(x, 0, .08, .08, n=16)])
        pipe(f, f"{unit}-spigot", bone, "y", x, 0, .115, .075, .9, .949, fit, ZINC, 16)
    sheet(f, "d1-swirl", D1, "zx", star(.3, 0, .1, .225, .04, .1, 8, start=22.5), .758, .766, BB, BLADE)
    sheet(f, "u9-duct-tail", ST, "yz", [(-.11, .904), (-.11, .949), (-.29, .949), (-.352, .9), (-.352, .82), (-.3, .82), (-.3, .904)], -.42, -.18, BB, FLEX)
    sheet(f, "ceiling-grid", CG, "zx", quad(-.5995, -.315, .5995, .315), .765, .81, TE, WHITE, holes=[quad(-.5595, -.284, -.018, .284), quad(.018, -.284, .5595, .284)])
    pipe(f, "duct-collar", DC, "y", .3, 0, .14, .116, .798, .884, BB, FLEX, 16)
    rods(f, .904, .94, (.245, .281), (.206, .242))
    f.write(decisions(
        ("The stencil: two cream squares with eight-pointed brown-black stars in a teal frame, the burnt-orange flap rail across them, orange and mustard boxes above, brown-black rim and base.", "Die Schablone: zwei cremefarbene Quadrate mit achtstrahligen braunschwarzen Sternen in einem petrolfarbenen Rahmen, darüber der gebranntorange Klappenriegel, orange und senfgelbe Kästen, braunschwarzer Rand und Grundrahmen."),
        ("Envelope as the asset. Mesh bars, rods and rim are at least 36 mm, posts 54 to 40 mm, the flap rail 55 mm, face plates 30 mm; stars have a radius of 225 mm, spigots 115 mm instead of 99 mm.", "Hüllmass wie das Asset. Gitterstäbe, Stangen und Rand sind mindestens 36 mm, Pfosten 54 bis 40 mm, der Klappenriegel 55 mm, Frontplatten 30 mm stark; Sterne haben 225 mm Radius, Stutzen 115 statt 99 mm."),
        ("The mesh is reduced to one middle bar per wall and one level bar; mid rail, flap frame and near level bar merge into one rail above the stars; every row of standing diffusers is one box; the hub merges into the star.", "Das Gitter ist auf einen Mittelstab je Wand und einen waagrechten Stab reduziert; Mittelriegel, Klappenrahmen und vorderer waagrechter Stab werden ein Riegel über den Sternen; jede Reihe stehender Auslässe ist ein Kasten; die Nabe geht im Stern auf."),
        ("The broken blade, the sign plate, cream hubs, the ring of the duct remnant, the spigots of the standing diffusers and all dust.", "Die ausgebrochene Lamelle, das Schild, cremefarbene Naben, der Ring des Rohrrests, die Stutzen der stehenden Auslässe und aller Staub.")),
        decisions(
        ("The stencil in the round, still an open box: rim, walls with openings, floor and contents.", "Die Schablone als Körper, weiterhin eine offene Box: Rand, Wände mit Öffnungen, Boden und Inhalt."),
        ("Same sizes as the drawing; stars stand 8 mm proud.", "Gleiche Masse wie die Zeichnung; Sterne stehen 8 mm vor."),
        ("Walls and lid of each upper box are one block with a round well down to the face plate, under an open spigot.", "Wände und Deckel jedes oberen Kastens sind ein Block mit rundem Schacht bis zur Frontplatte, unter einem offenen Stutzen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for tag, outline in [("rear", [(-.61, 0), (-.48, 0), (-.46, .1), (-.62, .1)]), ("front", [(.48, 0), (.61, 0), (.62, .1), (.46, .1)])]:
        sheet(f, f"skid-{tag}", CT, "xy", outline, -.4175, .4175, OR, ZINC)
    sheet(f, "box-wall", ME, "zx", quad(-.62, -.4055, .62, .4055), .1, .97, TE, ZINC, holes=[quad(-.57, -.3, .57, .3)])
    for tag, side in [("near", -1), ("far", 1)]:
        at = lambda a, b: sorted((side * a, side * b))
        box(f, f"faces-{tag}", ST, -.54, .54, .2, .74, *at(.4115, .4055), CR, WHITE)
        for spot, x in [("rear", -.27), ("front", .27)]:
            pipe(f, f"swirl-{tag}-{spot}", ST, "z", x, .47, .19, 0, *at(.4175, .4115), BB, BLADE, 12)
    box(f, "stack-block", ST, -.565, .565, .12, .76, -.295, .295, CR, WHITE)
    box(f, "u9-block", ST, -.565, -.02, .766, .904, -.295, .295, OR, ZINC)
    pipe(f, "u9-spigot", ST, "y", -.2925, 0, .12, 0, .904, .949, BB, FLEX, 12)
    box(f, "d1-block", D1, .02, .565, .766, .904, -.295, .295, MU, ZINC)
    pipe(f, "d1-spigot", D1, "y", .2925, 0, .12, 0, .904, .949, BB, FLEX, 12)
    sheet(f, "ceiling-grid", CG, "zx", quad(-.56, -.29, .56, .29), .77, .85, TE, WHITE, holes=[quad(-.48, -.21, -.04, .21), quad(.04, -.21, .48, .21)])
    pipe(f, "duct-collar", DC, "y", .2925, 0, .115, 0, .774, .884, BB, FLEX, 12)
    rods(f, .904, .949, (.24, .29), (.18, .23), ink=MU)
    f.write(decisions(
        ("The pictogram: a teal box on two burnt-orange skids with a cream band and two brown-black discs, from above an orange and a mustard square, each with a dark eye.", "Das Piktogramm: eine petrolfarbene Box auf zwei gebranntorangen Kufen mit cremefarbenem Band und zwei braunschwarzen Scheiben, von oben ein oranges und ein senfgelbes Quadrat mit je einem dunklen Auge."),
        ("Envelope as the asset. Skids 160 mm wide at the top and 130 mm at the floor, discs 380 mm, spigots 240 mm instead of 198 mm in diameter; end walls and hanger rods 50 mm.", "Hüllmass wie das Asset. Kufen oben 160 mm und am Boden 130 mm breit, Scheiben 380 mm, Stutzen 240 statt 198 mm Durchmesser; Stirnwände und Abhängestangen 50 mm."),
        ("Four feet become two skids; posts, mesh, rim, base and flap one teal wall; both faces of a side one cream band, their stars discs; the standing diffusers one cream block that shows when the right one is taken out.", "Vier Füsse werden zwei Kufen; Pfosten, Gitter, Rand, Grundrahmen und Klappe eine petrolfarbene Wand; beide Frontplatten einer Seite ein cremefarbenes Band, ihre Sterne Scheiben; die stehenden Auslässe ein cremefarbener Block, der sichtbar wird, wenn der rechte herausgenommen ist."),
        ("Single blades, the mesh openings, the flap, floor boards, the torn duct end and all dust.", "Einzelne Lamellen, die Gitteröffnungen, die Klappe, Bodenbretter, das gerissene Rohrende und aller Staub.")),
        decisions(
        ("The pictogram in the round: one open teal box around its contents.", "Das Piktogramm als Körper: eine offene petrolfarbene Box um ihren Inhalt."),
        ("Cream band and discs lie 6 and 12 mm in front of the wall within the envelope.", "Cremefarbenes Band und Scheiben liegen 6 und 12 mm vor der Wand innerhalb des Hüllmasses."),
        ("The top right diffuser, the ceiling grid, the duct piece and the rods keep their own bones, so the diffuser still leaves the box and hangs from four mustard rods.", "Der obere rechte Auslass, das Deckenraster, das Rohrstück und die Stangen behalten ihre eigenen Knochen, so verlässt der Auslass weiterhin die Box und hängt an vier senfgelben Stangen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt.")))


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
