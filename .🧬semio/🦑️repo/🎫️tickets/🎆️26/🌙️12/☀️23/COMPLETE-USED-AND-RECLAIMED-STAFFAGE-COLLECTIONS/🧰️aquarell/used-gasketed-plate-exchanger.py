"""♨️ Used gasketed plate heat exchanger on two bearers in aquarell at 1:50, 1:100, 1:200 and 1:500: the chalked blue frame plate as a pale ultramarine wash in pencil with four sienna blanks, the short plate pack left as bare paper with a cool reflection, bars, column and tie bolts as single brush lines across the empty frame. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, blob, stroke, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🧱️components/used-gasketed-plate-exchanger", "yard"
PS, SS, ZP, PR, SP = "painted-steel", "stainless-plates", "zinc-plated-steel", "primed-steel", "spruce-weathered"
INK = {"blue": (PS, "ultramarine-pale", .88), "blue2": (PS, "ultramarine", .68), "rust": (PS, "burnt-sienna", .65), "white": (PS, "paper", .95), "primer": (PR, "burnt-sienna-pale", .88), "primer2": (PR, "burnt-sienna", .68), "steel": (SS, "paper", .95), "cool": (SS, "shadow-blue", .75), "zinc2": (ZP, "neutral-tint", .6), "grey": (SP, "neutral-tint-pale", .85), "warm": (SP, "burnt-sienna-pale", .8), "dark": (SP, "neutral-tint", .65)}
NOTES = text("Used gasketed plate heat exchanger stored on two bearers, painted wet: the chalked blue frame plate is a pale ultramarine wash inside a swaying pencil contour with the full pigment low on the right, the four primed blank flanges are sienna discs, the short stainless pack is bare paper with a shadow-blue reflection, and the carrying bar, guide bar, column and tie bolts are single brush lines across the long empty frame. Rust runs below the upper ports, lime below the lower ones, the type plate and the chalk number stay as touches of the brush.", "Gebrauchter geschraubter Plattenwärmetauscher auf zwei Lagerhölzern, nass gemalt: die ausgekreidete blaue Gestellplatte ist eine helle Ultramarinlavierung in einer schwankenden Bleistiftkontur mit dem vollen Pigment unten rechts, die vier grundierten Blindflansche sind Siena-Scheiben, das kurze Edelstahlpaket ist blankes Papier mit einem schattenblauen Reflex, und Tragstange, Führungsstange, Stütze und Spannschrauben sind einzelne Pinselstriche durch das lange leere Gestell. Rostläufe unter den oberen Anschlüssen, Kalk unter den unteren, das Typenschild und die Kreidenummer bleiben als Tupfer des Pinsels.")
PORTS = (("primary-in", .96, .135), ("primary-out", .24, .135), ("secondary-in", .24, -.135), ("secondary-out", .96, -.135))
BOLTS = tuple((f"{side}{k}", y, z) for side, z in (("l", .22), ("r", -.22)) for k, y in ((1, .3), (2, .6), (3, .9)))


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def lay(p, id, bone, outline, x0, x1):
    """🌘 The second touch of a plate in the model: a thin body cut from the hand-drawn outline (z, y) of the glaze on its face, between the world depths x0 and x1; it replaces the body of the 2D touch."""
    o = p.s.bones[bone]["frame"]["o"]
    p.solids[:] = [solid for solid in p.solids if solid["id"] != id]
    p.add(cut(id, bone, PS, "ultramarine", [(y - o[1], z) for z, y in outline], "yz", x0 - o[0], x1 - o[0], role="texture", tone=.5))


def strokes(s, view, id, bone, rings, ink, z, role="texture"):
    """💧 Several separate touches of one brush load as one wash."""
    s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:])


def pen(p, mm, *ids):
    """✏️ Gives pencil strokes their own pen in paper millimetres (before the outline factor 0.8 of the style) where the pen of their role falls under 0.1 mm on paper."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["id"] in ids: shape["penMm"] = mm


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.1, 0.0), (.2, .008), (.6, 0.0), (1.0, .006), (1.04, -.02), (.5, -.03), (-.08, -.025)])
    s.ground(F_, "ground", ROOT, [(-.34, 0.0), (0.0, .008), (.36, 0.0), (.38, -.02), (0.0, -.03), (-.33, -.025)])
    s.ground(P_, "ground", ROOT, [(.1, -.25), (.5, -.26), (.92, -.25), (.93, .15), (.98, 0.0), (1.0, -.26), (.9, -.32), (.3, -.31)])
    p.cloud("bearer-rear", "bearer-rear", "grey", 1, (.05, 0.0, 0, .05, .24, 6), (.052, .05, .002, .051, .241, 6), (.049, .1, 0, .05, .239, 6))
    p.cloud("bearer-front", "bearer-front", "grey", 1, (.85, 0.0, 0, .05, .24, 6), (.848, .05, -.002, .051, .241, 6), (.851, .1, 0, .05, .239, 6))
    p.dab("bearer-rear-warm", "bearer-rear", "warm", 1.1, (.068, .04, .06), (.034, .03, .15))
    p.dab("bearer-front-warm", "bearer-front", "warm", 1.1, (.866, .04, .06), (.034, .03, .15))
    p.dab("bearer-front-core", "bearer-front", "dark", 1.2, (.875, .03, -.243), (.018, .02, .004))
    s.pencil(E_, "bearer-rear-grain", "bearer-rear", [(.022, .03), (.05, .072), (.078, .04)], 1.3)
    s.pencil(E_, "bearer-front-grain", "bearer-front", [(.82, .05), (.846, .025), (.874, .07)], 1.3)
    p.cloud("column", "frame", "blue2", (2, 2, 6), (.02, .112, 0, .02, .03, 6), (.022, .45, 0, .02, .03, 6), (.019, .8, 0, .0205, .03, 6), (.02, 1.1, 0, .02, .03, 6))
    p.cloud("column-foot", "frame", "blue2", (2, 2, 5.9), (.05, .1, 0, .05, .08, 6), (.05, .116, 0, .049, .08, 6))
    p.dab("column-rust", "frame", "rust", (2.1, 2.1, 6.1), (.034, .17, -.031), (.01, .045, .005))
    p.cloud("carrying-bar", "frame", "blue2", (2, 2, 7), (.441, 1.04, 0, .401, .02, 8), (.443, 1.072, .001, .401, .021, 8), (.441, 1.1, 0, .401, .02, 8))
    p.cloud("guide-bar", "frame", "blue2", (2, 2, 2), (.441, .13, 0, .401, .015, 8), (.44, .151, 0, .401, .016, 8), (.441, .17, 0, .401, .015, 8))
    p.dab("bar-chip", "frame", "white", (2.1, 2.1, 7.1), (.3, 1.074, -.02), (.032, .012, .004))
    p.dab("bar-chip-rust", "frame", "rust", (2.2, 2.2, 7.2), (.312, 1.07, -.022), (.012, .006, .004))
    for name, y, z in BOLTS:
        p.branch(f"tie-bolt-{name}", "frame", "zinc2", (4, 3, 3), (.09, y, z, .012), (.45, y + .003, z, .0125), (.842, y, z, .012))
        p.dab(f"tie-head-{name}", "frame", "zinc2", (7, 7, 5), (.8795, y, z), (.0075, .02, .02))
        p.dab(f"tie-nut-{name}", "pressure-plate", "zinc2", (5.2, 3, 5), (.686, y, z), (.011, .02, .02))
    p.cloud("pressure-plate", "pressure-plate", "blue", (5, 3, 5), (.7095, .17, 0, .0125, .24, 8), (.71, .5, .002, .013, .241, 8), (.709, .8, 0, .0125, .239, 8), (.7095, 1.04, 0, .0125, .24, 8))
    p.dab("pressure-plate-shade", "pressure-plate", "blue2", (5.1, 3.1, 5.1), (.697, .43, -.07), (.01, .21, .13))
    for part, x, h in (("rear", .7415, .0195), ("mid", .7805, .0195), ("front", .821, .021)):
        p.cloud(f"pack-{part}", f"pack-{part}", "steel", (3, 4, 4), (x, .17, 0, h, .16, 8), (x, .2, 0, h, .2, 8), (x + .001, .6, 0, h, .2, 8), (x, 1.01, 0, h, .2, 8), (x, 1.04, 0, h, .16, 8))
        p.cloud(f"pack-{part}-hanger", f"pack-{part}", "steel", (3, 4, 4.1), (x, 1.035, 0, h - .001, .045, 6), (x, 1.075, 0, h - .001, .045, 6))
        p.dab(f"pack-{part}-lower", f"pack-{part}", "cool", (3.1, 4.1, 4.2), (x + .003, .42, -.2), (h - .005, .22, .009))
        for k, dx in enumerate((-.008, .009)):
            s.pencil(E_, f"pack-{part}-edge-{k}", f"pack-{part}", [(x + dx, .21 + .04 * k), (x + dx + .002, .6), (x + dx - .001, 1.0 - .05 * k)], 3.3)
            p.add(stroke(f"pack-{part}-edge-{k}", f"pack-{part}", SS, "graphite", p.local(f"pack-{part}", (x + dx, .21 + .04 * k, -.201)), p.local(f"pack-{part}", (x + dx - .001, 1.0 - .05 * k, -.201)), .003, .003, role="detail", tone=.35))
    p.cloud("frame-plate", "frame", "blue", (6, 6, 6), (.857, .1, 0, .015, .24, 8), (.858, .45, .001, .0155, .241, 8), (.856, .8, 0, .015, .239, 8), (.857, 1.1, 0, .015, .24, 8))
    p.dab("frame-plate-shade", "frame", "blue2", (6.1, 6.1, 6.1), (.872, .4, .12), (.012, .27, .1))
    lay(p, "frame-plate-shade", "frame", [(.02, .13), (.12, .122), (.225, .125), (.228, .45), (.226, .64), (.2, .76), (.172, .52), (.12, .31), (.05, .2)], .871, .878)
    lay(p, "pressure-plate-shade", "pressure-plate", [(.02, .19), (-.1, .186), (-.226, .19), (-.229, .45), (-.226, .66), (-.2, .76), (-.172, .5), (-.11, .3), (-.03, .22)], .691, .698)
    for name, y, z in PORTS:
        p.dab(f"blank-{name}", "frame", "primer", (7, 7, 5), (.881, y, z), (.009, .0925, .0925))
        p.add(blob(f"blank-{name}-shade", "frame", PR, "burnt-sienna", p.local("frame", (.889, y - .03, z + .028)), (.005, .05, .05), role="texture", tone=.5))
    p.add(blob("type-plate", "frame", PS, "paper", p.local("frame", (.873, .7, 0)), (.004, .04, .06), role="texture", tone=.9),
          blob("rust-run-primary-in", "frame", PS, "burnt-sienna", p.local("frame", (.873, .79, .149)), (.004, .075, .01), role="texture", tone=.5),
          blob("rust-run-secondary-out", "frame", PS, "burnt-sienna", p.local("frame", (.873, .8, -.121)), (.004, .065, .009), role="texture", tone=.5),
          blob("paint-chip-edge", "frame", PS, "paper", p.local("frame", (.873, .9, .226)), (.004, .03, .012), role="texture", tone=.9))
    pool(p, {"bearer-rear-warm", "bearer-front-warm", "bearer-front-core", "column", "column-foot", "column-rust", "carrying-bar", "guide-bar", "bar-chip", "bar-chip-rust", "pressure-plate-shade", "frame-plate-shade", "pack-rear-lower", "pack-mid-lower", "pack-front-lower"} | {f"tie-{kind}-{name}" for kind in ("bolt", "head", "nut") for name, _, _ in BOLTS})
    hide(p, E_, *[f"tie-{kind}-l{k}" for kind in ("bolt", "head", "nut") for k in (1, 2, 3)], "blank-primary-in", "blank-primary-out")
    hide(p, P_, "guide-bar", *[f"tie-{kind}-{side}{k}" for kind in ("bolt", "head", "nut") for side in "lr" for k in (1, 2)], "blank-primary-out", "blank-secondary-in")
    hide(p, F_, "bearer-rear", "bearer-rear-warm", "column", "column-foot", "column-rust", "carrying-bar", "guide-bar", "bar-chip", "bar-chip-rust", "pressure-plate", "pressure-plate-shade", "frame-plate", "frame-plate-shade", *[f"tie-{kind}-{name}" for kind in ("bolt", "nut") for name, _, _ in BOLTS], *[f"pack-{part}{tail}" for part in ("rear", "mid", "front") for tail in ("", "-hanger", "-lower")], *[f"blank-{name}" for name, _, _ in PORTS])
    s.wash(F_, "frame-plate", "frame", [(-.24, .1, K), (-.243, .4), (-.239, .75), (-.24, 1.1, K), (-.1, 1.103), (.08, 1.098), (.24, 1.1, K), (.242, .8), (.238, .45), (.24, .1, K), (.1, .097), (-.08, .102)], "ultramarine-pale", .88, 6, holes=[[(-.06, .66, K), (-.061, .74, K), (.06, .742, K), (.061, .661, K)]])
    s.glaze(F_, "frame-plate-shade", "frame", [(.02, .13), (.12, .122), (.225, .125, K), (.228, .45), (.226, .64), (.2, .76), (.172, .52), (.12, .31), (.05, .2)], "ultramarine", .7, 6.1)
    for name, y, z in PORTS:
        w = .002 if z > 0 else -.002
        s.glaze(F_, f"blank-{name}-paper", "frame", ring(z, y, [.093, .09, .094 + w, .091, .0925, .09 - w, .094]), "paper", .95, 6.9)
        s.wash(F_, f"blank-{name}", "frame", ring(z, y, [.093, .09, .094 + w, .091, .0925, .09 - w, .094]), "burnt-sienna-pale", .88, 7)
        s.glaze(F_, f"blank-{name}-shade", "frame", ring(z + .026, y - .028, [.052, .045, .056, .048, .05, .044]), "burnt-sienna", .68, 7.1)
        strokes(s, F_, f"blank-{name}-bolts", "frame", [ring(z + a, y + b, [.013, .012, .014, .012, .013]) for a, b in ((.051, .052), (-.052, .051), (-.051, -.051), (.052, -.052))], "zinc2", 7.2)
    s.pencil(F_, "type-plate-line", "frame", [(-.045, .718), (0.0, .72), (.046, .717)], 8)
    s.pencil(F_, "type-plate-line-2", "frame", [(-.045, .69), (.02, .692)], 8)
    s.glaze(F_, "chalk-number", "frame", [(-.055, .52), (-.022, .605), (0.0, .535), (.03, .603), (.056, .52), (.044, .52), (.03, .578), (.0, .508), (-.022, .58), (-.043, .52)], "paper", .95, 8)
    s.glaze(F_, "rust-run-primary-in", "frame", [(.14, .868), (.156, .866), (.159, .8), (.151, .715), (.143, .78)], "burnt-sienna", .65, 8)
    s.glaze(F_, "rust-run-secondary-out", "frame", [(-.129, .868), (-.114, .866), (-.112, .81), (-.119, .735), (-.127, .79)], "burnt-sienna", .65, 8)
    s.glaze(F_, "lime-run-primary-out", "frame", [(.112, .148), (.128, .147), (.133, .103), (.119, .103)], "paper", .95, 8)
    s.glaze(F_, "lime-run-secondary-in", "frame", [(-.158, .148), (-.143, .147), (-.139, .103), (-.151, .103)], "paper", .95, 8)
    s.glaze(F_, "paint-chip-edge", "frame", ring(.224, .9, [.013, .03, .012, .028, .014]), "paper", .95, 8)
    s.glaze(F_, "paint-chip-rust", "frame", ring(.226, .892, [.007, .012, .006, .011]), "burnt-sienna", .65, 8.1)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.14, 0.0), (.4, .012), (1.04, 0.0), (1.08, -.035), (.45, -.05), (-.12, -.04)])
    s.ground(F_, "ground", ROOT, [(-.38, 0.0), (0.0, .012), (.4, 0.0), (.43, -.035), (0.0, -.05), (-.36, -.04)])
    s.ground(P_, "ground", ROOT, [(.12, -.25), (.55, -.265), (.92, -.25), (.935, .12), (1.0, -.02), (1.02, -.28), (.88, -.35), (.3, -.34)])
    p.cloud("bearer-rear", "bearer-rear", "grey", 1, (.05, 0.0, 0, .05, .24, 5), (.053, .05, .002, .052, .241, 5), (.05, .1, 0, .05, .239, 5))
    p.cloud("bearer-front", "bearer-front", "grey", 1, (.85, 0.0, 0, .05, .24, 5), (.847, .05, -.002, .052, .241, 5), (.85, .1, 0, .05, .239, 5))
    p.dab("bearer-front-warm", "bearer-front", "warm", 1.1, (.868, .04, .07), (.036, .032, .14))
    p.cloud("column", "frame", "blue2", (2, 2, 6), (.02, .1, 0, .034, .05, 5), (.021, .13, 0, .02, .03, 5), (.022, .6, 0, .021, .03, 5), (.02, 1.1, 0, .02, .03, 5))
    p.dab("column-rust", "frame", "rust", (2.1, 2.1, 6.1), (.036, .19, -.03), (.012, .06, .008))
    p.cloud("carrying-bar", "frame", "blue2", (2, 2, 7), (.441, 1.04, 0, .401, .02, 8), (.444, 1.07, .001, .401, .022, 8), (.441, 1.1, 0, .401, .02, 8))
    p.cloud("guide-bar", "frame", "blue2", (2, 2, 2), (.441, .13, 0, .401, .016, 8), (.439, .15, 0, .401, .017, 8), (.441, .17, 0, .401, .016, 8))
    for name, y, z in BOLTS:
        p.branch(f"tie-bolt-{name}", "frame", "zinc2", (4, 3, 3), (.09, y, z, .015), (.47, y + .004, z, .015), (.842, y, z, .015))
        p.dab(f"tie-head-{name}", "frame", "zinc2", (7, 7, 5), (.881, y, z), (.009, .022, .022))
    p.cloud("pressure-plate", "pressure-plate", "blue", (5, 3, 5), (.707, .17, 0, .015, .24, 7), (.708, .6, .002, .0155, .241, 7), (.707, 1.04, 0, .015, .239, 7))
    p.dab("pressure-plate-shade", "pressure-plate", "blue2", (5.1, 3.1, 5.1), (.693, .42, -.08), (.012, .2, .12))
    for part, x, h in (("rear", .7415, .0195), ("mid", .7805, .0195), ("front", .821, .021)):
        p.cloud(f"pack-{part}", f"pack-{part}", "steel", (3, 4, 4), (x, .17, 0, h, .17, 6), (x, .22, 0, h, .2, 6), (x + .001, .6, 0, h, .2, 6), (x, .99, 0, h, .2, 6), (x, 1.04, 0, h, .17, 6))
        p.dab(f"pack-{part}-lower", f"pack-{part}", "cool", (3.1, 4.1, 4.2), (x + .003, .42, -.2), (h - .004, .22, .012))
    s.pencil(E_, "pack-mid-edge", "pack-mid", [(.781, .22), (.783, .6), (.78, 1.0)], 3.3)
    s.pencil(E_, "pack-front-edge", "pack-front", [(.822, .26), (.824, .65), (.821, .96)], 3.3)
    p.add(stroke("pack-mid-edge", "pack-mid", SS, "graphite", p.local("pack-mid", (.781, .22, -.202)), p.local("pack-mid", (.78, 1.0, -.202)), .004, .004, role="detail", tone=.35),
          stroke("pack-front-edge", "pack-front", SS, "graphite", p.local("pack-front", (.822, .26, -.202)), p.local("pack-front", (.821, .96, -.202)), .004, .004, role="detail", tone=.35))
    p.cloud("frame-plate", "frame", "blue", (6, 6, 6), (.857, .1, 0, .015, .24, 7), (.859, .6, .001, .016, .241, 7), (.857, 1.1, 0, .015, .24, 7))
    p.dab("frame-plate-shade", "frame", "blue2", (6.1, 6.1, 6.1), (.872, .4, .12), (.016, .26, .1))
    lay(p, "frame-plate-shade", "frame", [(.03, .135), (.222, .13), (.226, .5), (.2, .74), (.165, .46), (.1, .26)], .872, .882)
    lay(p, "pressure-plate-shade", "pressure-plate", [(.0, .195), (-.224, .19), (-.228, .5), (-.2, .73), (-.16, .45), (-.08, .26)], .682, .693)
    for name, y, z in PORTS:
        p.dab(f"blank-{name}", "frame", "primer", (7, 7, 5), (.882, y, z), (.011, .092, .092))
    p.add(blob("type-plate", "frame", PS, "paper", p.local("frame", (.873, .7, 0)), (.005, .04, .06), role="texture", tone=.9),
          blob("rust-run", "frame", PS, "burnt-sienna", p.local("frame", (.874, .79, .149)), (.006, .08, .015), role="texture", tone=.5))
    pool(p, {"bearer-front-warm", "column", "column-rust", "carrying-bar", "guide-bar", "pressure-plate-shade", "frame-plate-shade", "pack-rear-lower", "pack-mid-lower", "pack-front-lower"} | {f"tie-{kind}-{name}" for kind in ("bolt", "head") for name, _, _ in BOLTS})
    hide(p, E_, *[f"tie-{kind}-l{k}" for kind in ("bolt", "head") for k in (1, 2, 3)], "blank-primary-in", "blank-primary-out")
    hide(p, P_, "guide-bar", *[f"tie-{kind}-{side}{k}" for kind in ("bolt", "head") for side in "lr" for k in (1, 2)], "blank-primary-out", "blank-secondary-in")
    hide(p, F_, "bearer-rear", "column", "column-rust", "carrying-bar", "guide-bar", "pressure-plate", "pressure-plate-shade", "frame-plate", "frame-plate-shade", *[f"tie-bolt-{name}" for name, _, _ in BOLTS], *[f"pack-{part}{tail}" for part in ("rear", "mid", "front") for tail in ("", "-lower")], *[f"blank-{name}" for name, _, _ in PORTS])
    s.wash(F_, "frame-plate", "frame", [(-.24, .1, K), (-.244, .6), (-.24, 1.1, K), (0.0, 1.104), (.24, 1.1, K), (.243, .62), (.24, .1, K), (.02, .096)], "ultramarine-pale", .88, 6, holes=[[(-.06, .66, K), (-.062, .74, K), (.06, .743, K), (.062, .66, K)]])
    s.glaze(F_, "frame-plate-shade", "frame", [(.03, .135), (.222, .13, K), (.226, .5), (.2, .74), (.165, .46), (.1, .26)], "ultramarine", .7, 6.1)
    for name, y, z in PORTS:
        w = .003 if z > 0 else -.003
        s.glaze(F_, f"blank-{name}-paper", "frame", ring(z, y, [.093, .089, .095 + w, .09, .093, .09 - w]), "paper", .95, 6.9)
        s.wash(F_, f"blank-{name}", "frame", ring(z, y, [.093, .089, .095 + w, .09, .093, .09 - w]), "burnt-sienna-pale", .88, 7)
    s.glaze(F_, "blank-shade", "frame", ring(.165, .21, [.05, .042, .056, .046, .05]), "burnt-sienna", .68, 7.1)
    s.glaze(F_, "rust-run", "frame", [(.138, .868), (.16, .866), (.162, .79), (.151, .7), (.141, .78)], "burnt-sienna", .65, 8)
    s.glaze(F_, "lime-run", "frame", [(-.16, .148), (-.138, .147), (-.133, .103), (-.153, .103)], "paper", .95, 8)
    s.pencil(F_, "type-plate-line", "frame", [(-.045, .7), (0.0, .703), (.046, .699)], 8)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.2, 0.0), (.4, .02), (1.1, 0.0), (1.16, -.06), (.45, -.1), (-.16, -.07)])
    s.ground(F_, "ground", ROOT, [(-.42, 0.0), (0.0, .02), (.44, 0.0), (.5, -.06), (.03, -.1), (-.38, -.07)])
    s.ground(P_, "ground", ROOT, [(.15, -.26), (.6, -.27), (.93, -.25), (.95, .1), (1.06, -.05), (1.08, -.3), (.9, -.42), (.3, -.4)])
    p.cloud("bearer-rear", "bearer-rear", "grey", 1, (.05, 0.0, 0, .05, .24, 5), (.054, .05, .003, .053, .241, 5), (.05, .1, 0, .05, .238, 5))
    p.cloud("bearer-front", "bearer-front", "grey", 1, (.85, 0.0, 0, .05, .24, 5), (.846, .05, -.003, .053, .241, 5), (.85, .1, 0, .05, .238, 5))
    p.dab("bearer-front-touch", "bearer-front", "dark", 1.1, (.87, .04, .08), (.035, .035, .13))
    p.cloud("column", "frame", "blue2", (2, 2, 6), (.03, .1, 0, .03, .034, 5), (.033, .6, 0, .031, .034, 5), (.03, 1.1, 0, .03, .034, 5))
    p.cloud("carrying-bar", "frame", "blue2", (2, 2, 7), (.45, 1.04, 0, .392, .03, 6), (.453, 1.07, .001, .392, .032, 6), (.45, 1.1, 0, .392, .03, 6))
    p.cloud("guide-bar", "frame", "blue2", (2, 2, 2), (.45, .12, 0, .392, .03, 6), (.447, .15, 0, .392, .031, 6), (.45, .18, 0, .392, .03, 6))
    for name, y, z in BOLTS:
        p.branch(f"tie-bolt-{name}", "frame", "zinc2", (4, 3, 3), (.09, y, z, .02), (.48, y + .006, z, .02), (.838, y, z, .02))
    p.cloud("pressure-plate", "pressure-plate", "blue", (5, 3, 5), (.697, .17, 0, .025, .24, 6), (.698, .6, .002, .026, .241, 6), (.697, 1.04, 0, .025, .239, 6))
    for part, x, ink in (("rear", .7415, "steel"), ("mid", .7805, "cool"), ("front", .82, "steel")):
        p.cloud(f"pack-{part}", f"pack-{part}", ink, (3, 4, 4), (x, .17, 0, .0195, .18, 5), (x + .001, .6, 0, .0195, .2, 5), (x, 1.04, 0, .0195, .18, 5))
    s.pencil(E_, "pack-edge", "pack-front", [(.801, .2), (.803, .6), (.8, 1.02)], 3.3)
    pen(p, 0.13, "pack-edge")
    p.cloud("frame-plate", "frame", "blue", (6, 6, 6), (.862, .1, 0, .023, .24, 6), (.864, .6, .001, .024, .241, 6), (.862, 1.1, 0, .023, .24, 6))
    p.dab("frame-plate-shade", "frame", "blue2", (6.1, 6.1, 6.1), (.886, .4, .12), (.02, .26, .1))
    lay(p, "frame-plate-shade", "frame", [(.04, .15), (.21, .14), (.214, .5), (.18, .72), (.13, .4)], .885, .9)
    for name, y, z in PORTS:
        p.dab(f"blank-{name}", "frame", "primer2", (7, 7, 5), (.888, y, z), (.015, .078, .078))
    pool(p, {"bearer-front-touch", "column", "carrying-bar", "guide-bar", "pack-rear", "pack-mid", "pack-front", "frame-plate-shade"} | {f"tie-bolt-{name}" for name, _, _ in BOLTS} | {f"blank-{name}" for name, _, _ in PORTS})
    hide(p, E_, "tie-bolt-l1", "tie-bolt-l2", "tie-bolt-l3", "blank-primary-in", "blank-primary-out")
    hide(p, P_, "guide-bar", *[f"tie-bolt-{side}{k}" for side in "lr" for k in (1, 2)], "blank-primary-out", "blank-secondary-in")
    hide(p, F_, "bearer-rear", "column", "carrying-bar", "guide-bar", "pressure-plate", "frame-plate", "frame-plate-shade", "pack-rear", "pack-mid", "pack-front", *[f"tie-bolt-{name}" for name, _, _ in BOLTS], *[f"blank-{name}" for name, _, _ in PORTS])
    s.wash(F_, "frame-plate", "frame", [(-.24, .1, K), (-.246, .6), (-.24, 1.1, K), (0.0, 1.106), (.24, 1.1, K), (.244, .6), (.24, .1, K), (0.0, .094)], "ultramarine-pale", .88, 6, holes=[[(-.07, .65, K), (-.072, .75, K), (.07, .753, K), (.072, .65, K)]])
    s.glaze(F_, "frame-plate-shade", "frame", [(.04, .15), (.21, .14, K), (.214, .5), (.18, .72), (.13, .4)], "ultramarine", .7, 6.1)
    for name, y, z in PORTS:
        w = .004 if z > 0 else -.004
        s.wash(F_, f"blank-{name}", "frame", ring(z, y, [.08, .074, .082 + w, .076, .08, .075 - w]), "burnt-sienna", .68, 7, role="texture")
    s.glaze(F_, "rust-run", "frame", [(.125, .88), (.165, .876), (.168, .78), (.15, .69), (.13, .77)], "burnt-sienna", .65, 8)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.3, 0.0), (.4, .04), (1.2, 0.0), (1.28, -.13), (.45, -.2), (-.24, -.14)])
    s.ground(F_, "ground", ROOT, [(-.5, 0.0), (0.0, .04), (.52, 0.0), (.58, -.13), (.03, -.2), (-.45, -.14)])
    s.ground(P_, "ground", ROOT, [(.2, -.28), (.93, -.27), (.96, .1), (1.2, -.1), (1.15, -.5), (.4, -.5)])
    p.cloud("bearer-rear", "bearer-rear", "grey", 1, (.05, 0.0, 0, .05, .24, 5), (.055, .05, 0, .054, .24, 5), (.05, .1, 0, .05, .238, 5))
    p.cloud("bearer-front", "bearer-front", "grey", 1, (.85, 0.0, 0, .05, .24, 5), (.845, .05, 0, .054, .24, 5), (.85, .1, 0, .05, .238, 5))
    p.cloud("column", "frame", "blue2", (2, 2, 6), (.04, .1, 0, .04, .04, 5), (.044, .6, 0, .042, .04, 5), (.04, 1.1, 0, .04, .04, 5))
    p.cloud("carrying-bar", "frame", "blue2", (2, 2, 7), (.42, 1.02, 0, .35, .04, 5), (.424, 1.06, 0, .35, .042, 5), (.42, 1.1, 0, .35, .04, 5))
    p.cloud("pressure-plate", "pressure-plate", "blue2", (5, 3, 5), (.686, .17, 0, .036, .24, 5), (.688, .6, 0, .037, .24, 5), (.686, 1.02, 0, .036, .238, 5))
    p.cloud("pack-rear", "pack-rear", "cool", (3, 4, 4), (.76, .17, 0, .04, .19, 5), (.761, .6, 0, .04, .2, 5), (.76, 1.02, 0, .04, .19, 5))
    p.cloud("frame-plate", "frame", "blue", (6, 6, 6), (.836, .1, 0, .037, .24, 5), (.838, .6, 0, .038, .24, 5), (.836, 1.1, 0, .037, .24, 5))
    p.dab("drop", "frame", "blue2", (6.1, 6.1, 6.1), (.874, .36, .12), (.03, .22, .09))
    lay(p, "drop", "frame", [(.04, .17), (.2, .16), (.21, .5), (.14, .62)], .873, .9)
    for name, y, z in PORTS:
        p.dab(f"blank-{name}", "frame", "primer2", (7, 7, 5), (.88, y, z * .8), (.022, .075, .09))
    pool(p, {"bearer-rear", "bearer-front", "column", "carrying-bar", "pressure-plate", "pack-rear", "drop"} | {f"blank-{name}" for name, _, _ in PORTS})
    hide(p, E_, "blank-primary-in", "blank-primary-out")
    hide(p, P_, "blank-primary-out", "blank-secondary-in")
    hide(p, F_, "bearer-rear", "column", "carrying-bar", "pressure-plate", "pack-rear", "frame-plate", "drop")
    s.wash(F_, "frame-plate", "frame", [(-.24, .1, K), (-.247, .6), (-.24, 1.1, K), (.24, 1.1, K), (.245, .6), (.24, .1, K)], "ultramarine-pale", .88, 6)
    s.glaze(F_, "drop", "frame", [(.04, .17), (.2, .16), (.21, .5), (.14, .62)], "ultramarine", .7, 6.1)


SHEETS = [
    (50, s50,
     [("The exchanger as it waits on its two bearers, painted wet: the frame plate is a pale ultramarine wash in a swaying pencil line with the full pigment low on the right, the four blank flanges are sienna discs with a darker crescent and four grey bolt dots, the three plate bundles are bare paper in pencil with a shadow-blue lower half, and bars, column and tie bolts are single lines of ultramarine and neutral tint across the empty frame.", "Der Tauscher, wie er auf seinen zwei Lagerhölzern wartet, nass gemalt: die Gestellplatte ist eine helle Ultramarinlavierung in einer schwankenden Bleistiftlinie mit dem vollen Pigment unten rechts, die vier Blindflansche sind Siena-Scheiben mit einer dunkleren Sichel und vier grauen Schraubenpunkten, die drei Plattenbündel sind blankes Papier in Bleistift mit schattenblauer unterer Hälfte, und Stangen, Stütze und Spannschrauben sind einzelne Striche in Ultramarin und Neutraltinte durch das leere Gestell."),
      ("Envelope 0.90 x 0.48 x 1.10 m. Frame plate 30 mm, pressure plate 25 mm, pack 120 mm in three bundles, blanks 185 mm; tie bolts painted 24 mm, the column foot 16 mm thick instead of 12 mm.", "Hülle 0,90 x 0,48 x 1,10 m. Gestellplatte 30 mm, Druckplatte 25 mm, Paket 120 mm in drei Bündeln, Blindflansche 185 mm; Spannschrauben 24 mm gemalt, der Stützenfuss 16 mm dick statt 12 mm."),
      ("Forty plates are three paper bundles with two pencil edges each; the two hanger lugs of a bundle are one lug; column, bars and bolts carry no second wash.", "Vierzig Platten sind drei Papierbündel mit je zwei Bleistiftkanten; die zwei Aufhängenasen eines Bündels sind eine Nase; Stütze, Stangen und Schrauben tragen keine zweite Lavierung."),
      ("Frame feet, type plate rivets, roller track, scale run on the pressure plate, gaskets, bolt threads.", "Gestellfüsse, Nieten des Typenschilds, Rollenspur, Kalklauf an der Druckplatte, Dichtungen, Schraubengewinde.")],
     [("Sixty-one soft bodies: two plates and three paper bundles as thin swaying slabs, blanks as sienna lenses with a darker lens low on each, bars, column and six tie bolts with heads and nuts, two bearers; the second touches of frame plate, pressure plate and bundles are flat ultramarine and shadow-blue lenses lying on the faces.", "Einundsechzig weiche Körper: zwei Platten und drei Papierbündel als dünne schwankende Scheiben, die Blindflansche als Siena-Linsen mit je einer dunkleren Linse unten, Stangen, Stütze und sechs Spannschrauben mit Köpfen und Muttern, zwei Lagerhölzer; die zweiten Lavierungen von Gestellplatte, Druckplatte und Bündeln sind flache Linsen in Ultramarin und Schattenblau, die auf den Flächen liegen."),
      ("As the 1:50 drawing; second-touch bodies stand 4 to 12 mm proud, the plate edges are graphite strokes of 6 mm.", "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 4 bis 12 mm vor, die Plattenkanten sind Graphitstriche von 6 mm."),
      ("The type plate is a paper lens, rust runs and the chip are flat ellipsoids.", "Das Typenschild ist eine Papierlinse, Rostläufe und Abplatzung sind flache Ellipsoide."),
      ("Blank bolts, chalk number, lime runs, bearer grain and the ground wash (paint on the paper).", "Flanschschrauben, Kreidenummer, Kalkläufe, Maserung der Lagerhölzer und die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: frame plate in pencil with one ultramarine touch, four pale sienna discs of which only the lower right keeps a dark crescent, the type plate as a paper window, three paper bundles with a cool foot, bars and bolts as lines; one rust run, one lime run, one rust bloom at the column foot.", "Halbe Grösse, grösserer Pinsel: Gestellplatte in Bleistift mit einem Ultramarintupfer, vier helle Siena-Scheiben, von denen nur die untere rechte eine dunkle Sichel behält, das Typenschild als Papierfenster, drei Papierbündel mit kühlem Fuss, Stangen und Schrauben als Striche; ein Rostlauf, ein Kalklauf, eine Rostblüte am Stützenfuss."),
      ("Envelope 0.90 x 0.48 x 1.10 m. Plates and tie bolts are painted 30 mm, tie heads 44 mm, the guide bar 34 mm.", "Hülle 0,90 x 0,48 x 1,10 m. Platten und Spannschrauben sind 30 mm gemalt, Schraubenköpfe 44 mm, die Führungsstange 34 mm."),
      ("The column foot is a flare of the column; two pencil edges stand for all plates.", "Der Stützenfuss ist ein Ausschwung der Stütze; zwei Bleistiftkanten stehen für alle Platten."),
      ("Hanger lugs, nuts, blank bolts, chalk number, paint chips, the second rust and lime run, the warm touch of the rear bearer.", "Aufhängenasen, Muttern, Flanschschrauben, Kreidenummer, Lackabplatzer, zweiter Rost- und Kalklauf, der warme Tupfer des hinteren Lagerholzes.")],
     [("Thirty-seven soft bodies: plates and bundles as thin slabs, blanks as lenses, bars and bolts as strokes; ultramarine lenses on frame plate and pressure plate, a shadow-blue lens on each bundle.", "Siebenunddreissig weiche Körper: Platten und Bündel als dünne Scheiben, Blindflansche als Linsen, Stangen und Schrauben als Striche; Ultramarin-Linsen auf Gestell- und Druckplatte, eine schattenblaue Linse an jedem Bündel."),
      ("As the 1:100 drawing; second-touch bodies stand 8 to 16 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 8 bis 16 mm vor."),
      ("One rust run as a flat ellipsoid; the type plate a paper lens.", "Ein Rostlauf als flaches Ellipsoid; das Typenschild eine Papierlinse."),
      ("The crescent on the blank, the lime run and the ground wash (paint on the paper).", "Die Sichel auf dem Blindflansch, der Kalklauf und die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the frame plate in pencil with one ultramarine touch and a paper window for the type plate, four full sienna dots, the pack as paper with a shadow-blue middle bundle, the pressure plate pale blue, and column, two bars and three bolts as brush lines; one rust run.", "Eine Lavierung je Masse: die Gestellplatte in Bleistift mit einem Ultramarintupfer und einem Papierfenster für das Typenschild, vier volle Siena-Punkte, das Paket als Papier mit einem schattenblauen mittleren Bündel, die Druckplatte hellblau, und Stütze, zwei Stangen und drei Schrauben als Pinselstriche; ein Rostlauf."),
      ("Envelope 0.90 x 0.48 x 1.10 m. Column, bars and plates are painted 50 to 64 mm wide (0.3 mm on paper), tie bolts 40 mm, blanks 156 mm.", "Hülle 0,90 x 0,48 x 1,10 m. Stütze, Stangen und Platten sind 50 bis 64 mm breit gemalt (0,3 mm auf dem Papier), Spannschrauben 40 mm, Blindflansche 156 mm."),
      ("The bundles carry no line, the middle one is the cool reflection of the pack; one pencil edge.", "Die Bündel tragen keine Linie, das mittlere ist der kühle Reflex des Pakets; eine Bleistiftkante."),
      ("Bolt heads and nuts, column foot, lime runs, chips, chalk number.", "Schraubenköpfe und Muttern, Stützenfuss, Kalkläufe, Abplatzer, Kreidenummer.")],
     [("Twenty-two soft bodies: three slabs of pack between two blue plates, four sienna lenses, an ultramarine lens on the frame plate, column, bars and six bolts as strokes, two bearers with one dark touch.", "Zweiundzwanzig weiche Körper: drei Paketscheiben zwischen zwei blauen Platten, vier Siena-Linsen, eine Ultramarin-Linse auf der Gestellplatte, Stütze, Stangen und sechs Schrauben als Striche, zwei Lagerhölzer mit einem dunklen Tupfer."),
      ("As the 1:200 drawing; the ultramarine lens stands 20 mm proud.", "Wie die Zeichnung 1:200; die Ultramarin-Linse steht 20 mm vor."),
      ("Blanks are flat ellipsoids of 30 mm.", "Die Blindflansche sind flache Ellipsoide von 30 mm."),
      ("Type plate, rust run, pencil edge and ground wash (paint on the paper).", "Typenschild, Rostlauf, Bleistiftkante und Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, two millimetres on the paper: a pale blue plate in pencil with four sienna dots and one ultramarine drop, behind it a cool sliver of pack and a dark blue plate, a blue line back to a blue post, on two grey dabs and a blue dash.", "Das Zeichen des Gegenstands, zwei Millimeter auf dem Papier: eine hellblaue Platte in Bleistift mit vier Siena-Punkten und einem Ultramarintropfen, dahinter ein kühler Streifen Paket und eine dunkelblaue Platte, ein blauer Strich zurück zu einem blauen Pfosten, auf zwei grauen Tupfern und einem blauen Strich."),
      ("Envelope 0.90 x 0.48 x 1.10 m. Plates, pack, bar and column are painted 75 to 84 mm wide, blanks 150 x 180 mm.", "Hülle 0,90 x 0,48 x 1,10 m. Platten, Paket, Stange und Stütze sind 75 bis 84 mm breit gemalt, Blindflansche 150 x 180 mm."),
      ("Only the frame plate carries the pencil; the pack is one cool slab on the rear bundle bone.", "Nur die Gestellplatte trägt den Bleistift; das Paket ist eine kühle Scheibe am Knochen des hinteren Bündels."),
      ("Guide bar, tie bolts, type plate, every trace of use.", "Führungsstange, Spannschrauben, Typenschild, jede Gebrauchsspur.")],
     [("Twelve bodies: frame plate, cool pack slab, dark pressure plate, bar, column, four sienna lenses, one ultramarine lens low on the plate, two bearers.", "Zwölf Körper: Gestellplatte, kühle Paketscheibe, dunkle Druckplatte, Stange, Stütze, vier Siena-Linsen, eine Ultramarin-Linse unten auf der Platte, zwei Lagerhölzer."),
      ("As the 1:500 drawing; the ultramarine lens stands 30 mm proud.", "Wie die Zeichnung 1:500; die Ultramarin-Linse steht 30 mm vor."),
      ("Every body is three sections.", "Jeder Körper besteht aus drei Schnitten."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
