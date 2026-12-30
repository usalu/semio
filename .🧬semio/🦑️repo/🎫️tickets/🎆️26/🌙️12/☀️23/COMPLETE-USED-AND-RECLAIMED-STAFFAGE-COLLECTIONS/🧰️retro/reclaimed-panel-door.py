"""🚪️ Retro: reclaimed four-panel door in its own frame, leaning back in an A-shaped timber rack, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-panel-door.md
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

SLUG, FOLDER = "reclaimed-panel-door", "🧱️components/reclaimed-panel-door"
R, FR, JH, JL, LF, LV = "rack", "frame", "jamb-hinge", "jamb-lock", "leaf", "lever"
WOOD, BRASS, STEEL, PLASTER, SAWN = "painted-softwood", "tarnished-brass", "painted-hinge-steel", "lime-plaster", "sawn-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
DEPTH = {FR: 0.0, JH: -.088, JL: -.088, LF: -.1915, LV: -.178}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed panel door: a cream leaf with four mustard panels and cream fields in a teal architrave with a burnt-orange back band on a mustard lining, a burnt-orange brass plate with a brown-black lever, teal flakes of the older coat and a burnt-orange scuff along the foot, cream plaster on the lining backs; the rack as burnt-orange posts tapering upwards on burnt-orange bearers, brown-black struts, mustard rails and stop batten.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Kassettentür gezeichnet: ein cremefarbenes Blatt mit vier senfgelben Füllungen und cremefarbenen Abplattungen in einer petrolfarbenen Bekleidung mit gebranntorangem Rückband auf senfgelbem Futter, ein gebranntoranges Messingschild mit braunschwarzem Drücker, petrolfarbene Abplatzer des älteren Anstrichs und ein gebranntoranger Scheuerstreifen am Fuss, cremefarbener Putz auf den Futterrücken; der Ständer als gebranntorange, nach oben verjüngte Pfosten auf gebranntorangen Lagerhölzern, braunschwarze Streben, senfgelbe Riegel und Anschlagleiste."}


def rank(f, bone, points, e=0.0):
    """🎴️ Paint order of a part of the leaning door set from its bone-frame points (u, v, w): elevation by its depth in the frame (the pull side is seen from -z), front by its largest x, plan by depth and height."""
    rows, o = f.basis(bone)
    world = [[o[i] + sum(rows[k][i] * p[k] for k in range(3)) for i in range(3)] for p in points]
    near = min(p[2] for p in points) + DEPTH[bone]
    return (3 - near + e, 10 + max(p[0] for p in world) + e / 100, 3 - near + .2 * max(p[1] for p in world) + e)


def ext(f, id, bone, profile, w0, w1, ink, material, e=0.0, role="body", **kw):
    """🧱️ A plate with an outline (along, normal) in the frame of its bone, swept through the door from w0 to w1 of that frame."""
    order = rank(f, bone, [(u, v, w) for u, v in profile for w in (w0, w1)], e)
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, order, role, **kw), "kind": "poly", "points": kit.pts(profile, kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": kit.r5(f.basis(bone)[1][2] + w0), "z1": kit.r5(f.basis(bone)[1][2] + w1)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": kit.pts(profile), "plane": "xy", "from": kit.r5(w0), "to": kit.r5(w1)})


def lump(f, id, bone, profile, v0, v1, ink, material, e=0.0, role="body"):
    """🪨️ A plate with an outline (along, depth) on a flank of its bone, standing from v0 to v1 along the bone normal."""
    f.board(id, bone, profile, v0, v1, ink, material, rank(f, bone, [(u, v, w) for u, w in profile for v in (v0, v1)], e), role=role)


def barrel(f, id, bone, stations, v, w, ink, e=.3, n=2):
    """🪈️ A hinge barrel along its bone through (along, radius) at the pin line (v, w)."""
    f.limb(id, bone, [(u, v, r, r, n, w) for u, r in stations], ink, STEEL, rank(f, bone, [(u, v + s * r, w - r) for u, r in stations for s in (-1, 1)], e))


def box(u0, u1, v0, v1, c=0.0):
    """⬛️ A rectangle (along, normal) with its four corners cut by c."""
    v0, v1 = sorted((v0, v1))
    return [(u0, v0 + c), (u0 + c, v0), (u1 - c, v0), (u1, v0 + c), (u1, v1 - c), (u1 - c, v1), (u0 + c, v1), (u0, v1 - c)] if c else [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def dia(u, v, r):
    """🔸️ A lozenge of half size r."""
    return [(u - r, v), (u, v - r), (u + r, v), (u, v + r)]


def post(f, id, x, levels, ink=OR):
    """📐️ A leaning rack post: its front face stays on the 8 degree line the door leans on; levels (height, depth, half width)."""
    sections = [f.section(R, (x, y, -.22 + .14054 * (y - .08) + deep / 2), deep / 2, half, 9, kit.Z, kit.X) for y, deep, half in levels]
    f._loft(id, R, sections, ink, SAWN, (2.0, 10 + x + levels[0][2], .2 * levels[-1][0]), "body", kit.VIEWS, True, {})


def bearer(f, id, x, stations, half, ink=OR):
    """🛷️ A bearer lying across the rack through stations (lateral, underside, top)."""
    sections = [f.section(R, (x, (low + top) / 2, z), half, (top - low) / 2, 8, kit.X, kit.Y) for z, low, top in stations]
    f._loft(id, R, sections, ink, SAWN, (2.5, 10 + x + half, .2 * max(s[2] for s in stations)), "body", kit.VIEWS, True, {})


def strut(f, id, x, stations, ink=BB):
    """📏️ A raking strut behind a post through (height, lateral, half size)."""
    f.path(id, R, [(x, y, z, r) for y, z, r in stations], ink, SAWN, (1.0, 10 + x + stations[0][2], .2 * stations[-1][0]), n=5)


def rail(f, id, y, zc, stations, deep, ink=MU, elevation=1.5):
    """➖️ A level board along the rack through (ahead, half height); `deep` is half its thickness."""
    f.run(id, R, [(x, y, h, deep, 10) for x, h in stations], ink, SAWN, (elevation, 10 + stations[-1][0], .2 * (y + max(h for _, h in stations))), zc=zc)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, x in enumerate([.135, 1.065]):
        bearer(f, f"bearer-{i + 1}", x, [(-.45, .016, .08), (-.4, 0, .08), (.4, 0, .08), (.45, .016, .08)], .05)
        post(f, f"post-{i + 1}", x, [(.08, .081, .03), (1.0, .07, .027), (2.05, .056, .022)])
        strut(f, f"strut-{i + 1}", x, [(.09, .4, .04), (.8, .225, .034), (1.45, .062, .028)])
    rail(f, "stop-batten", .1, -.43, [(.085, .014), (.1, .02), (1.1, .02), (1.115, .014)], .02, elevation=4.5)
    rail(f, "rack-rail-top", 1.9, .129, [(0, .034), (.05, .05), (1.15, .05), (1.2, .034)], .012)
    rail(f, "rack-rail-low", .65, -.047, [(0, .034), (.05, .05), (1.15, .05), (1.2, .034)], .012)
    ext(f, "lining-hinge", JH, box(0, 1.992, -.012, .012), -.07, .07, MU, WOOD)
    ext(f, "lining-lock", JL, box(0, 1.992, -.012, .012), -.07, .07, MU, WOOD)
    ext(f, "lining-head", FR, box(0, .885, 1.992, 2.016), -.158, -.018, MU, WOOD)
    ext(f, "architrave-pull-hinge", JH, box(0, 2.005, .001, .065), -.096, -.07, TE, WOOD)
    ext(f, "back-band-hinge", JH, box(0, 2.069, .065, .081), -.088, -.07, OR, WOOD)
    ext(f, "architrave-pull-lock", JL, box(.1, 2.005, -.065, -.001), -.096, -.07, TE, WOOD)
    ext(f, "back-band-lock", JL, box(.1, 2.069, -.081, -.065), -.088, -.07, OR, WOOD)
    ext(f, "sawn-end", JL, box(.09, .1, -.081, -.001), -.096, -.07, CR, WOOD, role="detail")
    ext(f, "architrave-pull-head", FR, box(-.053, .938, 2.005, 2.069), -.184, -.158, TE, WOOD)
    ext(f, "back-band-head", FR, [(-.069, 2.069), (.954, 2.069), (.954, 2.077), (.946, 2.085), (-.061, 2.085), (-.069, 2.077)], -.176, -.158, OR, WOOD)
    ext(f, "architrave-push-hinge", JH, box(0, 2.0, -.004, .066), .07, .088, TE, WOOD)
    ext(f, "architrave-push-lock", JL, box(0, 2.0, -.066, .004), .07, .088, TE, WOOD)
    ext(f, "architrave-push-head", FR, box(-.054, .939, 2.0, 2.07), -.018, 0, TE, WOOD)
    lump(f, "plaster-hinge-1", JH, [(.4, -.05), (.41, .0), (.468, .05), (.564, .036), (.585, -.036), (.5, -.056)], .012, .03, CR, PLASTER, role="detail")
    lump(f, "plaster-hinge-2", JH, [(1.345, -.012), (1.393, .044), (1.462, .022), (1.475, -.05), (1.4, -.056), (1.356, -.04)], .012, .03, CR, PLASTER, role="detail")
    lump(f, "plaster-lock-1", JL, [(.725, 0), (.779, .052), (.86, .028), (.874, -.052), (.8, -.06), (.738, -.044)], -.03, -.012, CR, PLASTER, role="detail")
    lump(f, "plaster-lock-2", JL, [(1.565, -.012), (1.637, .048), (1.754, .042), (1.774, -.04), (1.68, -.06), (1.578, -.052)], -.03, -.012, CR, PLASTER, role="detail")
    lump(f, "plaster-head", FR, [(.26, -.134), (.2625, -.082), (.3625, -.038), (.5025, -.066), (.4725, -.142), (.37, -.15)], 2.016, 2.034, CR, PLASTER, role="detail")
    for i, u in enumerate([.186, .941, 1.696]):
        barrel(f, f"hinge-knuckle-frame-{i + 1}", JH, [(u, .009), (u + .008, .012), (u + .07, .01)], .0195, -.1035, BB)
        barrel(f, f"hinge-knuckle-leaf-{i + 1}", LF, [(u + .064, .01), (u + .126, .012), (u + .134, .007)], 0, 0, OR)
    ext(f, "stile-hinge", LF, box(0, 2.01, -.1175, -.0075, .006), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "stile-lock", LF, box(0, 2.01, -.8925, -.7825, .006), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-top", LF, box(1.9, 2.01, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-lock", LF, box(.96, 1.12, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-bottom", LF, box(0, .2, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "muntin-lower", LF, box(.2, .96, -.5, -.4), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "muntin-upper", LF, box(1.12, 1.9, -.5, -.4), -.0065, .0335, CR, WOOD, role="detail")
    for row, u0, u1 in [("lower", .2, .96), ("upper", 1.12, 1.9)]:
        for side, v0, v1 in [("hinge", -.4, -.1175), ("lock", -.7825, -.5)]:
            ext(f, f"panel-{row}-{side}", LF, box(u0, u1, v0, v1), .0075, .0195, MU, WOOD)
            ext(f, f"field-{row}-{side}", LF, box(u0 + .045, u1 - .045, v0 + .045, v1 - .045, .02), 0, .0075, CR, WOOD, .1, role="detail")
    ext(f, "plate-pull", LF, box(.894, 1.124, -.8455, -.8035, .008), -.0145, -.0065, OR, BRASS, .5)
    ext(f, "plate-push", LF, box(.894, 1.124, -.8455, -.8035, .008), .0335, .0415, OR, BRASS, .5)
    ext(f, "keyhole", LF, dia(.972, -.8245, .009), -.0165, -.0145, BB, BRASS, .6)
    ext(f, "chip-lock-stile-1", LF, [(1.17, -.884), (1.245, -.876), (1.232, -.85), (1.2, -.858), (1.165, -.862)], -.0105, -.0065, TE, WOOD, .5)
    ext(f, "chip-lock-stile-2", LF, [(.765, -.8), (.84, -.796), (.848, -.79), (.8, -.786), (.772, -.79)], -.0105, -.0065, TE, WOOD, .5)
    ext(f, "chip-lock-rail", LF, [(1.0, -.33), (1.06, -.345), (1.085, -.3), (1.05, -.262), (1.005, -.28)], -.0105, -.0065, OR, WOOD, .5)
    ext(f, "chip-hinge-stile", LF, [(1.46, -.03), (1.54, -.022), (1.555, -.06), (1.5, -.085), (1.47, -.06)], -.0105, -.0065, TE, WOOD, .5)
    ext(f, "chip-top-rail", LF, [(1.925, -.56), (1.985, -.548), (1.992, -.61), (1.95, -.64), (1.93, -.6)], -.0105, -.0065, TE, WOOD, .5)
    ext(f, "scuff-band", LF, [(.012, -.02), (.06, -.02), (.075, -.2), (.055, -.4), (.08, -.6), (.06, -.8), (.066, -.88), (.012, -.88)], -.0105, -.0065, OR, WOOD, .5)
    for i, (u, v) in enumerate([(1.62, -.435), (1.665, -.465)]):
        ext(f, f"hook-screw-hole-{i + 1}", LF, dia(u, v, .007), -.0105, -.0065, BB, WOOD, .5)
    for i, (bone, u, v) in enumerate([(JH, .3, .033), (JH, 1.2, .033), (JL, .62, -.033), (JL, 1.48, -.033)]):
        ext(f, f"nail-hole-{i + 1}", bone, dia(u, v, .007), -.1, -.096, BB, WOOD, .5)
    for side, n0, n1, g0, g1 in [("pull", -.07, -.028, -.088, -.064), ("push", .028, .066, .06, .084)]:
        ext(f, f"lever-neck-{side}", LV, box(-.011, .011, -.011, .011), n0, n1, BB, BRASS, 1)
        ext(f, f"lever-grip-{side}", LV, [(-.013, -.013), (.113, -.007), (.119, 0), (.113, .007), (-.013, .013)], g0, g1, BB, BRASS, 1.1)
    drawn = decisions(
        ("A tall cream four-panel door in a teal architrave with a thin burnt-orange back band, leaning in its rack: mustard panels with cream fields whose corners are cut, a burnt-orange plate with a dark lever, teal flakes and an orange scuff along the foot; mustard rail ends stick out left and right.", "Eine hohe cremefarbene Vierfüllungstür in einer petrolfarbenen Bekleidung mit schmalem gebranntorangem Rückband, im Ständer angelehnt: senfgelbe Füllungen mit cremefarbenen Abplattungen mit geschnittenen Ecken, ein gebranntoranges Schild mit dunklem Drücker, petrolfarbene Abplatzer und ein oranger Scheuerstreifen am Fuss; senfgelbe Riegelenden ragen links und rechts heraus."),
        ("Envelope 1.2 x 0.9 x 2.17 m. Posts taper from 60 x 81 mm at the foot to 44 x 56 mm at the top with the front face on the 8 degree line, struts from 80 to 56 mm, rail ends are cut from 100 to 68 mm, bearer ends lifted 16 mm; hinge barrels are 20 to 24 mm with a bead (true 15 mm); lever grips are wedges of 26 to 14 mm, 24 mm deep (true 18 mm round); fields have 20 mm corner cuts.", "Hüllmass 1,2 x 0,9 x 2,17 m. Die Pfosten verjüngen sich von 60 x 81 mm am Fuss auf 44 x 56 mm oben, die Vorderfläche bleibt auf der 8-Grad-Linie, die Streben von 80 auf 56 mm, die Riegelenden sind von 100 auf 68 mm geschnitten, die Lagerholzenden 16 mm angehoben; die Bandrollen messen 20 bis 24 mm mit einem Wulst (wahr 15 mm); die Drückergriffe sind Keile von 26 auf 14 mm, 24 mm tief (wahr 18 mm rund); die Abplattungen haben 20 mm Eckschnitte."),
        ("The stepped pull-side architrave is a teal board of 64 mm with a burnt-orange back band of 16 mm; every leaf member is one 40 mm block in the lip size (the rebate is not cut); five paint flakes are plates of 60 to 90 mm standing 4 mm proud, four in teal for the older coat and one in burnt orange for bare wood; the scuff is one ragged orange band of 50 to 70 mm; screw and nail holes are dark lozenges of 14 mm; the sawn foot is a cream slice of 10 mm; five plaster remnants are cream plates of 18 mm on the lining backs.", "Die gestufte Falzbekleidung ist ein petrolfarbenes Brett von 64 mm mit einem gebranntorangen Rückband von 16 mm; jeder Fries des Blatts ist ein 40-mm-Block im Überschlagmass (der Falz ist nicht ausgeschnitten); fünf Abplatzer sind Platten von 60 bis 90 mm, die 4 mm vorstehen, vier petrolfarben für den älteren Anstrich und einer gebranntorange für blankes Holz; die Scheuerspur ist ein ausgefranstes oranges Band von 50 bis 70 mm; Schrauben- und Nagellöcher sind dunkle Rauten von 14 mm; der abgesägte Fuss ist eine cremefarbene Scheibe von 10 mm; fünf Putzreste sind cremefarbene Platten von 18 mm auf den Futterrücken."),
        ("Lock forend, latch, strike plate, hinge flaps, the chamfer of the far-side architrave, the fields on the push side, end grain and plaster stipple.", "Schlossstulp, Falle, Schliessblech, Bandlappen, die Fase der Zierbekleidung, die Abplattungen der Gegenseite, Hirnholz- und Putzschraffur."))
    modelled = decisions(
        ("The same cut-out in the round: 67 unlit solids on rack, frame, both jambs, leaf and lever; the leaf swings and the set tips upright with every mark on it.", "Derselbe Scherenschnitt als Körper: 67 unbeleuchtete Volumen an Ständer, Zarge, beiden Seiten, Blatt und Drücker; das Blatt schwingt und das Element richtet sich mit jeder Spur darauf auf."),
        ("Plates extruded through the door in the frame of their bone for lining, architraves, leaf members, panels, fields and plates; posts, bearers and rails are boxy lofts, struts square bars, hinge barrels round lofts on the pin line.", "Im Bezugssystem ihres Knochens durch die Tür extrudierte Platten für Futter, Bekleidungen, Friese, Füllungen, Abplattungen und Schilder; Pfosten, Lagerhölzer und Riegel sind kantige Lofts, Streben Vierkantstäbe, Bandrollen runde Lofts auf der Bandachse."),
        ("Panels are 12 mm sheets set 14 mm back, fields stand 7.5 mm on them; flakes, scuff and holes stand 4 mm proud of the leaf, the keyhole 2 mm proud of the plate.", "Die Füllungen sind 12-mm-Tafeln, 14 mm zurückgesetzt, die Abplattungen stehen 7,5 mm darauf; Abplatzer, Scheuerspur und Löcher stehen 4 mm vor dem Blatt, das Schlüsselloch 2 mm vor dem Schild."),
        ("The rebate of the leaf, lock case, forend, strike plate and hinge flaps have no solid.", "Der Falz des Blatts, Schlosskasten, Stulp, Schliessblech und Bandlappen haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, x in enumerate([.135, 1.065]):
        bearer(f, f"bearer-{i + 1}", x, [(-.45, 0, .08), (.45, 0, .08)], .05)
        post(f, f"post-{i + 1}", x, [(.08, .081, .03), (2.05, .06, .023)])
        strut(f, f"strut-{i + 1}", x, [(.09, .4, .04), (1.45, .062, .03)])
    rail(f, "stop-batten", .1, -.43, [(.085, .02), (1.115, .02)], .02, elevation=4.5)
    rail(f, "rack-rail-top", 1.9, .13, [(0, .05), (1.2, .05)], .015)
    rail(f, "rack-rail-low", .65, -.046, [(0, .05), (1.2, .05)], .015)
    ext(f, "lining-hinge", JH, box(0, 1.992, -.012, .012), -.07, .07, MU, WOOD)
    ext(f, "lining-lock", JL, box(0, 1.992, -.012, .012), -.07, .07, MU, WOOD)
    ext(f, "lining-head", FR, box(0, .885, 1.992, 2.016), -.158, -.018, MU, WOOD)
    ext(f, "architrave-pull-hinge", JH, box(0, 2.005, .001, .081), -.096, -.07, TE, WOOD)
    ext(f, "architrave-pull-lock", JL, box(.12, 2.005, -.081, -.001), -.096, -.07, TE, WOOD)
    ext(f, "sawn-end", JL, box(.09, .12, -.081, -.001), -.096, -.07, CR, WOOD, role="detail")
    ext(f, "architrave-pull-head", FR, box(-.069, .954, 2.005, 2.085), -.184, -.158, TE, WOOD)
    ext(f, "architrave-push-hinge", JH, box(0, 2.0, -.004, .066), .068, .088, TE, WOOD)
    ext(f, "architrave-push-lock", JL, box(0, 2.0, -.066, .004), .068, .088, TE, WOOD)
    ext(f, "architrave-push-head", FR, box(-.054, .939, 2.0, 2.07), -.02, 0, TE, WOOD)
    lump(f, "plaster-hinge", JH, [(.38, -.05), (.44, .046), (.6, .04), (.63, -.04), (.5, -.06)], .012, .042, CR, PLASTER, role="detail")
    lump(f, "plaster-lock", JL, [(1.54, -.05), (1.6, .046), (1.76, .04), (1.8, -.04), (1.66, -.062)], -.042, -.012, CR, PLASTER, role="detail")
    for i, u in enumerate([.186, .941, 1.696]):
        barrel(f, f"hinge-{i + 1}", JH, [(u, .015), (u + .14, .015)], .0195, -.1035, BB, n=4)
    ext(f, "stile-hinge", LF, box(0, 2.01, -.1175, -.0075), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "stile-lock", LF, box(0, 2.01, -.8925, -.7825), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-top", LF, box(1.9, 2.01, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-lock", LF, box(.96, 1.12, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "rail-bottom", LF, box(0, .2, -.7825, -.1175), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "muntin-lower", LF, box(.2, .96, -.5, -.4), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "muntin-upper", LF, box(1.12, 1.9, -.5, -.4), -.0065, .0335, CR, WOOD, role="detail")
    for row, u0, u1 in [("lower", .2, .96), ("upper", 1.12, 1.9)]:
        for side, v0, v1 in [("hinge", -.4, -.1175), ("lock", -.7825, -.5)]:
            ext(f, f"panel-{row}-{side}", LF, box(u0, u1, v0, v1), .004, .024, MU, WOOD)
    ext(f, "plate-pull", LF, box(.88, 1.14, -.851, -.798), -.0165, -.0065, OR, BRASS, .5)
    ext(f, "plate-push", LF, box(.88, 1.14, -.851, -.798), .0335, .0435, OR, BRASS, .5)
    ext(f, "chip-lock-stile", LF, [(1.19, -.886), (1.3, -.878), (1.285, -.838), (1.23, -.862), (1.18, -.866)], -.0125, -.0065, TE, WOOD, .5)
    ext(f, "chip-lock-rail", LF, [(.99, -.34), (1.07, -.355), (1.095, -.295), (1.045, -.25), (.995, -.275)], -.0125, -.0065, OR, WOOD, .5)
    ext(f, "chip-hinge-stile", LF, [(1.45, -.025), (1.55, -.018), (1.565, -.065), (1.5, -.095), (1.46, -.065)], -.0125, -.0065, TE, WOOD, .5)
    ext(f, "scuff-band", LF, [(.012, -.02), (.08, -.02), (.1, -.3), (.075, -.6), (.095, -.88), (.012, -.88)], -.0125, -.0065, OR, WOOD, .5)
    ext(f, "hook-screw-hole", LF, dia(1.62, -.45, .016), -.0125, -.0065, BB, WOOD, .5)
    ext(f, "nail-hole-hinge", JH, dia(1.2, .041, .016), -.102, -.096, BB, WOOD, .5)
    ext(f, "nail-hole-lock", JL, dia(.62, -.041, .016), -.102, -.096, BB, WOOD, .5)
    ext(f, "lever-pull", LV, [(-.015, -.015), (.118, -.009), (.118, .009), (-.015, .015)], -.084, -.03, BB, BRASS, 1)
    ext(f, "lever-push", LV, [(-.015, -.015), (.118, -.009), (.118, .009), (-.015, .015)], .03, .084, BB, BRASS, 1)
    drawn = decisions(
        ("Poster cut: the cream leaf with four plain mustard panels in a teal portal on a mustard lining, an orange plate with a dark wedge for the lever, three dark hinge blocks, three flakes, the orange scuff; straight mustard rails stick out behind burnt-orange posts.", "Plakatschnitt: das cremefarbene Blatt mit vier glatten senfgelben Füllungen in einem petrolfarbenen Portal auf senfgelbem Futter, ein oranges Schild mit dunklem Keil als Drücker, drei dunkle Bandklötze, drei Abplatzer, die orange Scheuerspur; gerade senfgelbe Riegel ragen hinter gebranntorangen Pfosten heraus."),
        ("Envelope 1.2 x 0.9 x 2.17 m. Hinges are 30 mm square barrels of 140 mm (true 15 mm); rails are 30 mm thick (true 24 mm); the plates are 53 x 260 mm (true 42 x 230 mm); each lever is one wedge of 30 to 18 mm reaching 54 mm from the plate (true 18 mm round); posts taper from 60 x 81 to 46 x 60 mm; the push-side architrave is 20 mm thick (true 18 mm).", "Hüllmass 1,2 x 0,9 x 2,17 m. Die Bänder sind 30-mm-Vierkantrollen von 140 mm (wahr 15 mm); die Riegel sind 30 mm stark (wahr 24 mm); die Schilder messen 53 x 260 mm (wahr 42 x 230 mm); jeder Drücker ist ein Keil von 30 auf 18 mm, der 54 mm vom Schild absteht (wahr 18 mm rund); die Pfosten verjüngen sich von 60 x 81 auf 46 x 60 mm; die Zierbekleidung ist 20 mm stark (wahr 18 mm)."),
        ("Against 1:50: the architrave loses its back band and is one teal board per member; panels lose their fields and are 20 mm sheets; both halves of a hinge are one block; neck and grip of a lever are one wedge; flakes counted down from five to three of 80 to 110 mm, screw holes from two to one and nail holes from four to two lozenges of 32 mm, plaster from five to two plates of 220 to 260 mm standing 30 mm proud; the sawn foot grows to a 30 mm cream slice; rails, bearers and batten are plain bars.", "Gegenüber 1:50: die Bekleidung verliert ihr Rückband und ist ein petrolfarbenes Brett je Stab; die Füllungen verlieren ihre Abplattungen und sind 20-mm-Tafeln; beide Hälften eines Bandes sind ein Klotz; Hals und Griff eines Drückers sind ein Keil; Abplatzer von fünf auf drei von 80 bis 110 mm reduziert, Schraubenlöcher von zwei auf eines und Nagellöcher von vier auf zwei Rauten von 32 mm, Putz von fünf auf zwei Platten von 220 bis 260 mm, die 30 mm vorstehen; der abgesägte Fuss wächst auf eine 30-mm-Scheibe; Riegel, Lagerhölzer und Leiste sind glatte Stäbe."),
        ("Keyhole, fields, back band, plaster on the head, the bead of the hinge barrels, all corner cuts.", "Schlüsselloch, Abplattungen, Rückband, Putz am Kopfstück, der Wulst der Bandrollen, alle Eckschnitte."))
    modelled = decisions(
        ("The poster cut in the round: 46 unlit solids.", "Der Plakatschnitt als Körper: 46 unbeleuchtete Volumen."),
        ("Extruded plates in the bone frames for the door set, two-section lofts for posts, bearers and rails, square bars for struts and hinges.", "Extrudierte Platten in den Knochensystemen für das Türelement, Lofts aus zwei Querschnitten für Pfosten, Lagerhölzer und Riegel, Vierkantstäbe für Streben und Bänder."),
        ("Flakes, scuff and holes stand 6 mm proud of their face, the plates 10 mm.", "Abplatzer, Scheuerspur und Löcher stehen 6 mm vor ihrer Fläche, die Schilder 10 mm."),
        ("Keyhole, fields, rebate and the lock have no solid.", "Schlüsselloch, Abplattungen, Falz und Schloss haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    for i, x in enumerate([.135, 1.065]):
        bearer(f, f"bearer-{i + 1}", x, [(-.45, 0, .08), (.45, 0, .08)], .05)
        post(f, f"post-{i + 1}", x, [(.08, .081, .03), (2.05, .07, .026)])
        strut(f, f"strut-{i + 1}", x, [(.09, .4, .04), (1.45, .066, .034)])
    rail(f, "stop-batten", .105, -.425, [(.085, .025), (1.115, .025)], .025, elevation=4.5)
    rail(f, "rack-rail-top", 1.9, .134, [(0, .05), (1.2, .05)], .018)
    rail(f, "rack-rail-low", .65, -.042, [(0, .05), (1.2, .05)], .018)
    ext(f, "jamb-hinge", JH, box(0, 2.005, .001, .081), -.096, .088, TE, WOOD)
    ext(f, "jamb-lock", JL, box(0, 2.005, -.081, -.001), -.096, .088, TE, WOOD)
    ext(f, "head", FR, box(-.069, .954, 2.005, 2.085), -.184, 0, TE, WOOD)
    lump(f, "plaster-lock", JL, [(1.44, -.06), (1.5, .04), (1.72, .05), (1.8, -.03), (1.7, -.07)], -.101, -.051, CR, PLASTER)
    ext(f, "leaf", LF, box(0, 1.997, -.8795, -.0205), -.0065, .0335, CR, WOOD, role="detail")
    ext(f, "panel-lower-hinge", LF, box(.2, .96, -.4, -.125), -.0115, .0385, MU, WOOD, .1)
    ext(f, "panel-lower-lock", LF, box(.2, .96, -.775, -.5), -.0115, .0385, MU, WOOD, .1)
    ext(f, "panel-upper-hinge", LF, box(1.12, 1.9, -.4, -.125), -.0115, .0385, MU, WOOD, .1)
    ext(f, "panel-upper-lock", LF, box(1.12, 1.9, -.775, -.5), -.0115, .0385, MU, WOOD, .1)
    ext(f, "scuff-band", LF, [(.01, -.03), (.09, -.03), (.13, -.45), (.09, -.87), (.01, -.87)], -.0145, -.0065, OR, WOOD, .5)
    ext(f, "chip-lock-stile", LF, [(1.3, -.875), (1.46, -.87), (1.44, -.8), (1.36, -.785), (1.31, -.81)], -.0145, -.0065, TE, WOOD, .5)
    ext(f, "plate-pull", LF, box(.88, 1.16, -.86, -.8), -.0185, -.0065, OR, BRASS, .5)
    ext(f, "lever-pull", LV, box(-.02, .12, -.025, .025), -.085, -.032, BB, BRASS, 1)
    ext(f, "lever-push", LV, box(-.02, .12, -.025, .025), .02, .075, BB, BRASS, 1)
    drawn = decisions(
        ("Three inks on the door: a cream slab with four mustard fields in a teal portal, an orange plate with a dark bar, the orange scuff along the foot and one teal flake, a cream plaster lump on the lock flank; behind it orange posts, dark struts and mustard rail ends.", "Drei Farben an der Tür: eine cremefarbene Platte mit vier senfgelben Feldern in einem petrolfarbenen Portal, ein oranges Schild mit dunklem Stab, die orange Scheuerspur am Fuss und ein petrolfarbener Abplatzer, ein cremefarbener Putzbrocken an der Schlossflanke; dahinter orange Pfosten, dunkle Streben und senfgelbe Riegelenden."),
        ("Envelope 1.2 x 0.9 x 2.17 m. Rails are 36 mm thick (true 24 mm), the stop batten 50 mm (true 40 mm), struts 80 to 68 mm, posts 60 x 81 to 52 x 70 mm; each lever is a 50 mm bar of 140 mm (true 18 mm round); the plate is 60 x 280 mm (true 42 x 230 mm); the panels are 275 mm fields.", "Hüllmass 1,2 x 0,9 x 2,17 m. Die Riegel sind 36 mm stark (wahr 24 mm), die Anschlagleiste 50 mm (wahr 40 mm), die Streben 80 bis 68 mm, die Pfosten 60 x 81 bis 52 x 70 mm; jeder Drücker ist ein 50-mm-Stab von 140 mm (wahr 18 mm rund); das Schild misst 60 x 280 mm (wahr 42 x 230 mm); die Füllungen sind Felder von 275 mm."),
        ("Against 1:100: lining and both architraves of a side are one teal block of 80 x 184 mm, the head likewise; the seven leaf members are one cream slab in the rebate size and the panels four mustard plates through it; flakes counted down from three to one of 160 mm, plaster from two to one lump of 360 mm, 50 mm thick, let into the lock flank and standing 20 mm off it; the scuff grows to 80 to 120 mm.", "Gegenüber 1:100: Futter und beide Bekleidungen einer Seite sind ein petrolfarbener Block von 80 x 184 mm, ebenso das Kopfstück; die sieben Friese sind eine cremefarbene Platte im Falzmass und die Füllungen vier senfgelbe Platten durch sie hindurch; Abplatzer von drei auf einen von 160 mm reduziert, Putz von zwei auf einen Brocken von 360 mm, 50 mm stark, der in die Schlossflanke eingelassen ist und 20 mm absteht; die Scheuerspur wächst auf 80 bis 120 mm."),
        ("Hinges, screw and nail holes, the sawn foot of the architrave, the push-side plate, the mustard lining.", "Bänder, Schrauben- und Nagellöcher, der abgesägte Fuss der Bekleidung, das Schild der Gegenseite, das senfgelbe Futter."))
    modelled = decisions(
        ("The three-ink door in the round: 23 unlit solids, every rack timber kept so the A stays open.", "Die dreifarbige Tür als Körper: 23 unbeleuchtete Volumen, jedes Ständerholz bleibt, damit das A offen bleibt."),
        ("Blocks extruded in the bone frames, two-section lofts for the rack, square bars for the struts.", "In den Knochensystemen extrudierte Blöcke, Lofts aus zwei Querschnitten für den Ständer, Vierkantstäbe für die Streben."),
        ("The panel plates are 50 mm thick and show 5 mm proud on both faces of the 40 mm slab; scuff, flake and plate stand 8 to 12 mm proud of the pull face.", "Die Füllungsplatten sind 50 mm stark und stehen auf beiden Seiten der 40-mm-Platte 5 mm vor; Scheuerspur, Abplatzer und Schild stehen 8 bis 12 mm vor der Bandseite."),
        ("Hinges, holes and the cut foot have no solid.", "Bänder, Löcher und der abgesägte Fuss haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for i, x in enumerate([.135, 1.065]):
        bearer(f, f"bearer-{i + 1}", x, [(-.45, 0, .08), (.45, 0, .08)], .05)
        post(f, f"post-{i + 1}", x, [(.08, .081, .04), (2.05, .081, .04)])
        strut(f, f"strut-{i + 1}", x, [(.1, .4, .042), (1.46, .07, .04)])
    rail(f, "rack-rail-top", 1.9, .162, [(0, .06), (1.2, .06)], .038)
    ext(f, "jamb-hinge", JH, box(0, 1.992, -.012, .081), -.096, .088, TE, WOOD)
    ext(f, "jamb-lock", JL, box(0, 1.992, -.081, .012), -.096, .088, TE, WOOD)
    ext(f, "head", FR, box(-.069, .954, 1.992, 2.085), -.184, 0, TE, WOOD)
    ext(f, "leaf", LF, box(-.006, 1.986, -.8685, -.0315), -.0065, .0685, CR, WOOD, role="detail")
    ext(f, "panel-lower", LF, box(.2, .94, -.77, -.13), -.019, .081, MU, WOOD, .1)
    ext(f, "panel-upper", LF, box(1.14, 1.88, -.77, -.13), -.019, .081, MU, WOOD, .1)
    ext(f, "lever", LV, box(-.03, .09, -.04, .04), -.095, .13, BB, BRASS, 1)
    drawn = decisions(
        ("A sign of a door: a teal portal around a cream leaf with two mustard fields and one dark dot for the lever, on orange posts with dark struts and a mustard rail.", "Ein Zeichen einer Tür: ein petrolfarbenes Portal um ein cremefarbenes Blatt mit zwei senfgelben Feldern und einem dunklen Punkt als Drücker, auf orangen Pfosten mit dunklen Streben und einem senfgelben Riegel."),
        ("Envelope 1.2 x 0.9 x 2.17 m. Portal members are 93 mm wide, the leaf slab 75 mm thick (true 40 mm), posts 80 x 81 mm without taper (true 60 x 80 mm), struts 80 to 84 mm, the rail 120 x 76 mm (true 100 x 24 mm), the lever a bar of 120 x 80 mm through the leaf (true 18 mm round).", "Hüllmass 1,2 x 0,9 x 2,17 m. Die Portalstäbe sind 93 mm breit, die Blattplatte 75 mm stark (wahr 40 mm), die Pfosten 80 x 81 mm ohne Verjüngung (wahr 60 x 80 mm), die Streben 80 bis 84 mm, der Riegel 120 x 76 mm (wahr 100 x 24 mm), der Drücker ein Stab von 120 x 80 mm durch das Blatt (wahr 18 mm rund)."),
        ("Against 1:200: the four panels are two mustard fields of 640 x 740 mm, one above and one below the lock rail; both levers are one bar through the leaf; one rail instead of two.", "Gegenüber 1:200: die vier Füllungen sind zwei senfgelbe Felder von 640 x 740 mm, eines über und eines unter dem Schlossfries; beide Drücker sind ein Stab durch das Blatt; ein Riegel statt zwei."),
        ("Stop batten, low rail, plate, scuff, flake, plaster and every trace of use under 100 mm.", "Anschlagleiste, unterer Riegel, Schild, Scheuerspur, Abplatzer, Putz und jede Gebrauchsspur unter 100 mm."))
    modelled = decisions(
        ("The sign in the round: 14 unlit solids, one figure per moving part.", "Das Zeichen als Körper: 14 unbeleuchtete Volumen, eine Figur je beweglichem Teil."),
        ("Blocks extruded in the bone frames, lofts of two sections for the rack.", "In den Knochensystemen extrudierte Blöcke, Lofts aus zwei Querschnitten für den Ständer."),
        ("The two panel fields are 100 mm plates through the 75 mm leaf, showing 12 mm proud on both faces.", "Die zwei Füllungsfelder sind 100-mm-Platten durch das 75-mm-Blatt und stehen auf beiden Seiten 12 mm vor."),
        ("Everything the drawing omits has no solid either.", "Alles, was die Zeichnung weglässt, hat auch kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
