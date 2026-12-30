"""🌬️ Retro: used dry cooler on two bearers, a teal hood on splayed black legs with a cream deck, two lying fan bells full of orange boomerangs and a mustard fin strip, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-dry-cooler.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, blob, matmul, apply, pts, turn, VIEWS, X, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-dry-cooler", "🧱️components/used-dry-cooler"
UN, F1, F2 = "unit", "fan-1", "fan-2"
SHEET, GALV, FINS, COPPER, PRIMER, BOLT, WIRE, MOTOR, WHEEL, POLY, CABLE, SLING, CARD, WOOD = "coated-sheet", "galvanised-steel", "aluminium-fins", "copper-oxidised", "primed-steel", "zinc-plated-steel", "coated-wire", "motor-housing", "aluminium-impeller", "polycarbonate", "pvc-cable", "polyester-sling", "tag-card", "spruce-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FANS = ((1, F1, .655), (2, F2, 1.845))
SIDES = (("r", -1), ("l", 1))
CORNERS = (("rear", "r", -1), ("rear", "l", 1), ("front", "r", -1), ("front", "l", 1))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used dry cooler: a long teal hood that leans in under a cream deck, a mustard fin strip with orange ribs and ragged cream hail patches along its foot, four splayed brown-black wedge legs with daylight between them, two teal fan bells lying open on the deck with five orange boomerang blades each under a dark wire guard, mustard headers with two orange and cream blanked flanges at one end only, orange slings along the deck edges and one mustard and one orange bearer.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Rückkühlers gezeichnet: eine lange petrolfarbene Haube, die sich unter ein cremefarbenes Deck neigt, an ihrem Fuss ein senfgelber Lamellenstreifen mit orangefarbenen Rippen und ausgefransten cremefarbenen Hagelstellen, vier gespreizte braunschwarze Keilbeine mit Luft dazwischen, zwei offen auf dem Deck liegende petrolfarbene Ventilatorglocken mit je fünf orangefarbenen Bumerangschaufeln unter einem dunklen Drahtgitter, senfgelbe Sammler mit zwei orange-cremefarbenen Blindflanschen nur an einem Ende, orangefarbene Schlingen entlang der Deckkanten sowie ein senfgelbes und ein orangefarbenes Kantholz."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def block(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, z=None, **kw):
    """🧱️ A plate between two lateral positions with its two upper edges cut."""
    outline = [(x0, y0), (x1, y0), (x1, y1 - cut), (x1 - cut, y1), (x0 + cut, y1), (x0, y1 - cut)] if cut else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, z or order(z0, x1, y1), **kw)


def tilt(f, id, sections, ink, material, z, role="body"):
    """📐️ A prism through level sections that may lean: (height, centre ahead, centre left, half length, half width, squareness)."""
    f._loft(id, UN, [f.section(UN, (x, y, zc), hz, hx, n, Z, X) for y, x, zc, hx, hz, n in sections], ink, material, z, role, VIEWS, True, {})


def ring(f, id, cx, outer, inner, n, ink, material, z):
    """⭕️ A ring turned about the upright axis at (cx, 0): outer and inner stations (height, radius); open in the plan, a band in both elevations."""
    loop = [(y - .1, r) for y, r in outer + inner]
    f.solid(id, "revolve", UN, ink, material, "body", {"profile": pts(loop + [loop[0]]), "axis": [0, 1, 0], "origin": [cx, 0, 0]})
    band = lambda c: [(c - r, y) for y, r in outer] + [(c + r, y) for y, r in reversed(outer)]
    f.flat("elevation", id, UN, band(cx), ink, z[0], role="body")
    f.flat("front", id, UN, band(0), ink, z[1], role="body")
    big, small = max(r for _, r in outer), min(r for _, r in inner)
    d = lambda points: "M" + " L".join(f"{round(a, 4)} {round(b, 4)}" for a, b in points) + " Z"
    f.shape(("plan",), {**f.base(id, UN, ink, z[2]), "kind": "path", "d": d(arc(cx, 0, big, big, n=n)) + " " + d(list(reversed(arc(cx, 0, small, small, n=n))))})


def boomerang(f, id, bone, cx, y, outline, half, pitch, deg, ink, z):
    """🪃️ One fan blade: a flat boomerang (out along the radius, across) pitched about its radius and turned to its place; drawn in the plan only, the bell hides it elsewhere."""
    rot = matmul(turn("y", deg), turn("x", pitch))
    f.plate(id, bone, "zx", [(t, cx + r) for r, t in outline], y - half, y + half, ink, WHEEL, rotation=rot, pivot=(cx, y, 0))
    turned = [apply(rot, (r, 0, t)) for r, t in outline]
    f.flat("plan", id, bone, [(cx + p[0], p[2]) for p in turned], ink, z, role="body")


def deck(f, tag, side, x0, x1, half, r, n, y0, y1, cut):
    """🕳️ One half of the deck: its inner edge is bitten out by half of both openings, so the two halves leave real holes."""
    edge = [(x0, 0.0)]
    for _, _, c in FANS:
        edge += [(c + r * math.cos(math.radians(180 - 180 * i / n)), r * math.sin(math.radians(180 - 180 * i / n))) for i in range(n + 1)]
    edge += [(x1, 0.0), (x1, half - cut), (x1 - cut, half), (x0 + cut, half), (x0, half - cut)]
    f.board(f"deck-{tag}", UN, [(u, side * w) for u, w in edge], y0 - .1, y1 - .1, CR, SHEET, order(-half if side < 0 else .2, x1, y1), role="detail")


def link(f, reach, spread, wire, stations):
    """🔗️ The master link: a pear of round wire lying in the plane of its bone, lifted across it until the wire rests on the yard."""
    lift = max(wire - .01, 0)
    b = f.rest["sling-link"]
    points = []
    for i in range(stations + 1):
        a = math.radians(180 + 360 * i / stations)
        u, v = reach * (1 + math.cos(a)), spread * math.sin(a) * (1 + .25 * math.cos(a))
        points.append(tuple(b["o"][k] + u * b["u"][k] + v * b["v"][k] + lift * b["w"][k] for k in range(3)) + (wire,))
    f.path("sling-link-ring", "sling-link", points, MU, GALV, (1.63, 2.21, 1.33))


def strap(f, end, side, start, stop, depth, width, n):
    """🎗️ One sling leg along its own bone, a little fuller at its middle, lifted along the up axis of the bone (+ rear, - front) until its underside lies 10 mm under the bone, on deck and yard."""
    up = (1 if end == "rear" else -1) * (depth - .01)
    f.limb(f"sling-{end}-{side}-leg", f"sling-{end}-{side}", [(start, up, depth, width * .75, n), ((start + stop) / 2, up, depth, width, n), (stop, up, depth, width * .75, n)], OR, SLING, (2.6 if side == "r" else 1.62, 2.47 if end == "front" else 2.2, 1.3), slender=True)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    lean = lambda y: .546 - .024 * (y - .82) / .26
    block(f, "bearer-rear-timber", "bearer-rear", .09, .19, 0, .1, -.55, .55, MU, WOOD, cut=.012)
    block(f, "bearer-front-timber", "bearer-front", 2.31, 2.41, 0, .1, -.55, .55, OR, WOOD, cut=.012)
    for end, side, s in CORNERS:
        foot, top, out = (.14, .18, .1) if end == "rear" else (2.36, 2.32, 2.415)
        block(f, f"foot-{end}-{side}", UN, foot - .06, foot + .06, .1, .112, min(s * .45, s * .55), max(s * .45, s * .55), TE, GALV)
        tilt(f, f"leg-{end}-{side}", [(.112, foot, s * .52, .022, .02, 10), (.6, top, s * .505, .05, .04, 10)], BB, GALV, (2.55 if s < 0 else 1.46, out, .6))
        lug = .3 if end == "rear" else 2.2
        f.slab(f"lug-{end}-{side}", UN, [(lug - .045, 1.1), (lug + .045, 1.1), (lug + .022, 1.165), (lug - .022, 1.165)], s * .515 - .007, s * .515 + .007, MU, GALV, (2.57 if s < 0 else 1.6, 2.46 if end == "front" else 2.19, 1.29))
        strap(f, end, side, .044, 1.742 if end == "rear" else 1.641, .01, .015, 4)
        f.board(f"sling-{end}-{side}-shackle", f"sling-{end}-{side}", [(-.014, -.03), (.03, -.03), (.062, -.011), (.062, .011), (.03, .03), (-.014, .03), (-.014, .016), (.024, .016), (.044, .005), (.044, -.005), (.024, -.016), (-.014, -.016)], -.007, .007, BB, GALV, (2.61 if s < 0 else 1.63, 2.48 if end == "front" else 2.21, 1.31))
    for end, x in (("rear", .152), ("front", 2.348)):
        f.path(f"cross-strut-{end}", UN, [(x, .32, -.5, .017), (x, .335, 0, .024), (x, .32, .5, .017)], TE, GALV, order(-.48, x + .02, .34), n=5)
        f.path(f"rust-foot-{end}", UN, [(x - .012 if end == "rear" else x + .012, .115, -.536, .013), (x, .165, -.537, .011), (x - .004, .225, -.538, .004)], OR, GALV, (2.56, x, .23))
    block(f, "coil", UN, .072, 2.428, .6, .82, -.538, .538, MU, FINS)
    for side, s in SIDES:
        for i, x in enumerate((.16, .32, .48, .64, .8, .96, 1.12, 1.38, 1.54, 1.7, 1.86, 2.02, 2.18, 2.34), 1):
            block(f, f"fin-rib-{side}-{i}", UN, x - .009, x + .009, .622, .804, min(s * .53, s * .544), max(s * .53, s * .544), OR, FINS)
        for name, y0, y1 in (("lower", .6, .616), ("upper", .81, .824)):
            block(f, f"coil-rail-{name}-{side}", UN, .066, 2.434, y0, y1, min(s * .53, s * .547), max(s * .53, s * .547), BB, FINS)
        tilt(f, f"side-panel-{side}", [(.82, 1.25, s * .54, 1.178, .006, 14), (1.08, 1.25, s * .516, 1.178, .006, 14)], TE, SHEET, order(-.546 if s < 0 else .51, 2.428, 1.08))
        f.path(f"panel-joint-{side}", UN, [(1.25, .83, s * .543, .006), (1.25, 1.075, s * .5205, .006)], BB, SHEET, (2.57 if s < 0 else 1.4, 2.42, 1.079), n=5)
    f.slab("hail-patch-1", UN, [(.5, .715), (.57, .735), (.6, .775), (.655, .742), (.7, .752), (.755, .79), (.79, .745), (.88, .73), (.82, .7), (.85, .665), (.775, .672), (.74, .635), (.69, .668), (.62, .642), (.6, .688)], -.55, -.535, CR, FINS, (2.58, 2.43, .8), role="detail")
    f.slab("hail-patch-2", UN, [(1.72, .69), (1.765, .722), (1.755, .755), (1.82, .745), (1.85, .78), (1.9, .74), (1.985, .75), (1.95, .712), (1.99, .675), (1.92, .678), (1.9, .64), (1.84, .67), (1.79, .65)], -.55, -.535, CR, FINS, (2.58, 2.43, .8), role="detail")
    f.slab("hail-patch-3", UN, [(.93, .705), (.99, .725), (1.0, .77), (1.07, .74), (1.12, .775), (1.165, .735), (1.25, .725), (1.195, .695), (1.22, .655), (1.13, .67), (1.08, .635), (1.03, .675), (.97, .66)], .535, .55, CR, FINS, (1.4, 2.43, .8), role="detail")
    f.stack("end-plate-rear", UN, [(.6, .066, .006, .55, 14), (.82, .066, .006, .546, 14), (1.08, .066, .006, .522, 14)], TE, SHEET, order(-.5, .072, 1.08))
    f.stack("end-plate-front", UN, [(.6, 2.434, .006, .55, 14), (.82, 2.434, .006, .546, 14), (1.08, 2.434, .006, .522, 14)], TE, SHEET, order(-.5, 2.44, 1.08))
    f.stack("partition", UN, [(.82, 1.25, .006, .53, 14), (1.08, 1.25, .006, .508, 14)], TE, SHEET, order(-.4, 1.256, 1.07))
    f.slab("bend-cover", UN, [(0, .65), (.03, .61), (.06, .6), (.06, .82), (.03, .81), (0, .77)], -.5, .5, CR, SHEET, order(-.5, .06, .82), role="detail")
    deck(f, "r", -1, .05, 2.45, .55, .345, 16, 1.08, 1.1, .03)
    deck(f, "l", 1, .05, 2.45, .55, .345, 16, 1.08, 1.1, .03)
    blade = blob([(.075, -.035), (.13, -.052), (.21, -.035), (.27, .012), (.308, .062), (.3, .128), (.245, .118), (.185, .07), (.12, .045), (.07, .035)], n=4)
    for k, bone, cx in FANS:
        ring(f, f"collar-{k}", cx, [(1.04, .336), (1.1, .336), (1.1, .385), (1.112, .368), (1.14, .352), (1.185, .344)], [(1.185, .322), (1.04, .322)], 36, TE, SHEET, (2.4, cx + .385, 1.2))
        for i, deg in enumerate((180, 252, 324, 36, 108), 1):
            boomerang(f, f"fan-{k}-blade-{i}", bone, cx, 1.095, blade, .006, 22, deg, OR, 1.14 + i / 1000)
        f.stack(f"fan-{k}-hub", bone, [(1.05, cx, .06, .06, 2), (1.07, cx, .09, .09, 2), (1.13, cx, .09, .09, 2), (1.15, cx, .07, .07, 2)], BB, MOTOR, (2.09, cx + .09, 1.15))
        f.stack(f"motor-{k}", UN, [(1.15, cx, .06, .06, 2), (1.165, cx, .08, .08, 2), (1.185, cx, .076, .076, 2), (1.2, cx, .045, .045, 2)], CR, MOTOR, (2.08, cx + .08, 1.25), role="detail")
        for i, r in enumerate((.135, .2, .265), 1):
            ring(f, f"guard-{k}-hoop-{i}", cx, [(1.184, r + .005), (1.194, r + .005)], [(1.194, r - .005), (1.184, r - .005)], 30, BB, WIRE, (2.06, cx + .02, 1.23))
        for i, (c, s) in enumerate(((.24, .24), (.24, -.24)), 1):
            f.path(f"guard-{k}-strut-{i}", UN, [(cx - c, 1.189, -s, .007), (cx + c, 1.189, s, .007)], BB, WIRE, (2.05, cx + .01, 1.24), slender=True)
        f.board(f"dust-arc-{k}a", UN, arc(cx, 0, .45, .45, 30, 82, 8) + arc(cx, 0, .405, .4, 82, 30, 8), .998, 1.004, MU, SHEET, (1.55, 2.451, 1.105))
        f.board(f"dust-arc-{k}b", UN, arc(cx, 0, .45, .45, 205, 252, 8) + arc(cx, 0, .405, .4, 252, 205, 8), .998, 1.004, MU, SHEET, (2.3, 2.451, 1.105))
    for i, (x, y1, r) in enumerate(((.49, .9, .012), (.555, .97, .01), (.87, .945, .012), (2.02, .925, .012), (2.09, .985, .01)), 1):
        f.path(f"dust-run-{i}", UN, [(x, 1.079, -lean(1.08), r), (x, y1 + .02, -lean(y1 + .02), r * .8), (x, y1, -lean(y1), .004)], MU, SHEET, (2.571, 2.42, 1.079))
    for i, (x, y1) in enumerate(((.7, .92), (1.62, .95), (1.7, .88)), 6):
        f.path(f"dust-run-{i}", UN, [(x, 1.079, lean(1.08), .012), (x, y1 + .02, lean(y1 + .02), .009), (x, y1, lean(y1), .004)], MU, SHEET, (1.4, 2.42, 1.079))
    tilt(f, "type-plate", [(.89, 2.22, -.5415, .075, .004, 14), (.985, 2.22, -.5327, .075, .004, 14)], CR, SHEET, (2.575, 2.42, 1.0), role="detail")
    tilt(f, "type-plate-bar", [(.925, 2.2, -.5425, .045, .005, 14), (.94, 2.2, -.5411, .045, .005, 14)], OR, SHEET, (2.576, 2.42, 1.0))
    for i, line in enumerate((((1.49, 1.03), (1.45, .935), (1.55, .935)), ((1.522, .985), (1.515, .875)), ((1.6, 1.02), (1.69, 1.02), (1.63, .88))), 1):
        f.path(f"chalk-{i}", UN, [(x, y, -lean(y), .007) for x, y in line], CR, SHEET, (2.574, 2.42, 1.0))
    for name, y, z in (("inlet", .765, .3), ("outlet", .655, -.3)):
        for i, zc in enumerate((-.38, -.19, 0, .19, .38), 1):
            f.path(f"tubes-{name}-{i}", UN, [(2.438, y, zc, .011), (2.462, y, zc, .011)], OR, COPPER, order(zc - .011, 2.462, y + .01))
        f.path(f"header-{name}", UN, [(2.481, y, -.45, .012), (2.481, y, -.44, .022), (2.481, y, -.415, .028), (2.481, y, .415, .028), (2.481, y, .44, .022), (2.481, y, .45, .012)], MU, COPPER, order(-.45, 2.509, y + .028))
        f.path(f"stub-{name}", UN, [(2.481, y, z, .036), (2.556, y, z, .028)], MU, COPPER, order(z - .03, 2.55, y + .03))
        f.path(f"flange-{name}", UN, [(2.554, y, z, .076), (2.56, y, z, .083), (2.576, y, z, .083)], OR, PRIMER, order(z - .083, 2.576, y + .083))
        f.path(f"blank-{name}", UN, [(2.576, y, z, .064), (2.588, y, z, .06)], CR, PRIMER, order(z - .064, 2.588, y + .064), role="detail")
        for i, (dy, dz) in enumerate(((.044, .044), (.044, -.044), (-.044, -.044), (-.044, .044)), 1):
            f.path(f"flange-{name}-bolt-{i}", UN, [(2.586, y + dy, z + dz, .013), (2.6, y + dy, z + dz, .011)], BB, BOLT, order(z + dz - .013, 2.6, y + dy + .013))
        f.path(f"glycol-run-{name}", UN, [(2.441, y - .055, z + .05, .01), (2.441, y - .1 if name == "inlet" else .622, z + .05, .006)], OR, SHEET, (2.2, 2.4405, .7))
    f.stack("terminal-box", UN, [(.88, 2.488, .048, .094, 12), (1.07, 2.492, .052, .1, 12)], CR, POLY, order(-.1, 2.544, 1.07), role="detail")
    f.path("isolator-knob", UN, [(2.538, .99, 0, .036), (2.553, .985, 0, .03)], OR, POLY, order(-.036, 2.553, 1.02))
    f.path("cable-tail", UN, [(2.49, .882, .05, .009), (2.495, .85, .053, .009), (2.505, .815, .068, .008)], BB, CABLE, (1.96, 2.52, .882))
    f.run("exchange-tag", UN, [(2.508, .667, .036, .036, 5), (2.516, .667, .036, .036, 5)], CR, CARD, order(.386, 2.517, .7), zc=.422, role="detail")
    f.path("exchange-tag-string", UN, [(2.511, .775, .422, .004), (2.513, .695, .422, .004)], BB, CARD, order(.41, 2.518, .776))
    link(f, .05, .05, .009, 14)
    drawn = decisions(
        ("A long table with a hood: a teal casing that leans in under a thin cream deck, below it a mustard fin strip with fourteen orange ribs between two dark rails, four splayed brown-black wedge legs with nothing between them but a teal cross strut, and on the deck two flared teal bells, each open onto five orange boomerang blades under dark hoops with a cream motor cap. Pipework only at the front end: two mustard headers and two orange flanges with cream blanks and four dark bolts.", "Ein langer Tisch mit Haube: ein petrolfarbenes Gehäuse, das sich unter ein dünnes cremefarbenes Deck neigt, darunter ein senfgelber Lamellenstreifen mit vierzehn orangefarbenen Rippen zwischen zwei dunklen Leisten, vier gespreizte braunschwarze Keilbeine, zwischen denen nur eine petrolfarbene Querstrebe steht, und auf dem Deck zwei ausgestellte petrolfarbene Glocken, jede offen auf fünf orangefarbene Bumerangschaufeln unter dunklen Ringen mit cremefarbener Motorkappe. Rohre nur am vorderen Ende: zwei senfgelbe Sammler und zwei orangefarbene Flansche mit cremefarbenen Blinddeckeln und vier dunklen Schrauben."),
        ("Envelope 2.6 x 1.1 x 1.2 m. The hood narrows from 1092 mm to 1044 mm under a deck of 1100 mm; legs swell from 44 x 40 mm at the foot to 100 x 80 mm at the casing and spread by 40 mm; bells flare from 688 mm at the lip to 770 mm at the deck; blades are boomerangs 240 mm long.", "Hüllmass 2,6 x 1,1 x 1,2 m. Die Haube verjüngt sich von 1092 mm auf 1044 mm unter einem Deck von 1100 mm; die Beine wachsen von 44 x 40 mm am Fuss auf 100 x 80 mm am Gehäuse und spreizen sich um 40 mm; die Glocken weiten sich von 688 mm an der Lippe auf 770 mm am Deck; die Schaufeln sind 240 mm lange Bumerange."),
        ("Traces of use are motifs: three ragged cream patches for the hail-combed fins, eight mustard drips under the deck edge, mustard crescents of dust round the bells, orange rust tongues on two legs, a chalked 47, a paper tag on the inlet header, the cut cable. Fins are fourteen ribs of 18 mm per side, nine tube ends per header are five of 22 mm, four hoops are three of 10 mm wire.", "Gebrauchsspuren sind Motive: drei ausgefranste cremefarbene Flecken für die vom Hagel gekämmten Lamellen, acht senfgelbe Tropfnasen unter der Deckkante, senfgelbe Staubsicheln um die Glocken, orangefarbene Rostzungen an zwei Beinen, eine Kreidezahl 47, ein Papieranhänger am Vorlaufsammler, das abgeschnittene Kabel. Die Lamellen sind vierzehn Rippen von 18 mm je Seite, neun Rohrenden je Sammler sind fünf von 22 mm, vier Ringe sind drei aus 10-mm-Draht."),
        ("Single fins, rivets and folds of the sheets, the seam of the deck as an extra line, the label ghost, the text of plate and tag, timber grain, shackle pins.", "Einzelne Lamellen, Nieten und Kantungen der Bleche, die Decknaht als eigene Linie, der Schatten des alten Aufklebers, der Text von Schild und Anhänger, Holzmaserung, Schäkelbolzen."))
    modelled = decisions(
        ("Unlit spot-colour solids of the same hand-set parts. The casing is hollow: two leaning side sheets, two end plates, a partition and a deck of two halves that leaves two real openings of 690 mm; through the bells one looks past the blades onto the mustard fins.", "Unbeleuchtete Schmuckfarbenkörper derselben handgesetzten Teile. Das Gehäuse ist hohl: zwei geneigte Seitenbleche, zwei Stirnbleche, eine Trennwand und ein Deck aus zwei Hälften, das zwei echte Öffnungen von 690 mm lässt; durch die Glocken blickt man an den Schaufeln vorbei auf die senfgelben Lamellen."),
        ("Sheets are 12 mm and the deck 20 mm thick instead of 2 mm; bell walls 22 mm; blades 12 mm thick, pitched by 22 degrees; ribs stand 6 mm, hail patches 12 mm proud of the fins; slings are flat straps of 30 x 20 mm.", "Die Bleche sind 12 mm und das Deck 20 mm dick statt 2 mm; Glockenwände 22 mm; Schaufeln 12 mm dick, um 22 Grad angestellt; die Rippen stehen 6 mm, die Hagelflecken 12 mm über die Lamellen vor; die Schlingen sind flache Bänder von 30 x 20 mm."),
        ("The coil is one block under the ribs; lugs are trapezoids without a bored eye, the shackle fork grips them; the guard is two crossing rods and three hoops; the master link is a pear of 18 mm wire.", "Das Register ist ein Block unter den Rippen; die Ösen sind Trapeze ohne Bohrung, die Schäkelgabel greift um sie; das Gitter besteht aus zwei gekreuzten Stäben und drei Ringen; das Aufhängeglied ist eine Birne aus 18-mm-Draht."),
        ("Coil tubes and return bends, the inside of pipes, box and motors, motor brackets, threads.", "Registerrohre und Umkehrbögen, das Innere von Rohren, Kasten und Motoren, Motorhalter, Gewinde."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    lean = lambda y: .545 - .025 * (y - .82) / .25
    block(f, "bearer-rear-timber", "bearer-rear", .09, .19, 0, .1, -.55, .55, MU, WOOD, cut=.02)
    block(f, "bearer-front-timber", "bearer-front", 2.31, 2.41, 0, .1, -.55, .55, OR, WOOD, cut=.02)
    for end, side, s in CORNERS:
        foot, top, out, lug = (.14, .185, .1, .3) if end == "rear" else (2.36, 2.315, 2.415, 2.2)
        tilt(f, f"leg-{end}-{side}", [(.1, foot, s * .518, .028, .028, 8), (.6, top, s * .5, .055, .046, 8)], BB, GALV, (2.55 if s < 0 else 1.46, out, .6))
        f.slab(f"lug-{end}-{side}", UN, [(lug - .05, 1.1), (lug + .05, 1.1), (lug + .025, 1.17), (lug - .025, 1.17)], s * .515 - .015, s * .515 + .015, BB, GALV, (2.62 if s < 0 else 1.6, 2.48 if end == "front" else 2.19, 1.31))
        strap(f, end, side, 0, 1.742 if end == "rear" else 1.641, .012, .02, 4)
    for end, x in (("rear", .155), ("front", 2.345)):
        f.path(f"cross-strut-{end}", UN, [(x, .32, -.49, .02), (x, .335, 0, .028), (x, .32, .49, .02)], TE, GALV, order(-.46, x + .02, .34), n=5)
    block(f, "coil", UN, .08, 2.42, .6, .82, -.535, .535, MU, FINS)
    for side, s in SIDES:
        for i, x in enumerate((.24, .53, .82, 1.11, 1.4, 1.69, 1.98, 2.27), 1):
            block(f, f"fin-rib-{side}-{i}", UN, x - .016, x + .016, .625, .82, min(s * .52, s * .545), max(s * .52, s * .545), OR, FINS)
        block(f, f"coil-rail-{side}", UN, .066, 2.434, .6, .63, min(s * .52, s * .548), max(s * .52, s * .548), BB, FINS)
        tilt(f, f"side-panel-{side}", [(.82, 1.25, s * .535, 1.17, .01, 14), (1.07, 1.25, s * .51, 1.17, .01, 14)], TE, SHEET, order(-.546 if s < 0 else .51, 2.42, 1.07))
    f.slab("hail-patch-1", UN, [(.5, .71), (.58, .735), (.6, .785), (.69, .745), (.77, .79), (.81, .74), (.92, .725), (.85, .69), (.87, .65), (.76, .67), (.69, .64), (.63, .68), (.55, .66)], -.55, -.525, CR, FINS, (2.58, 2.43, .8), role="detail")
    f.slab("hail-patch-2", UN, [(1.72, .68), (1.78, .72), (1.77, .77), (1.86, .745), (1.92, .79), (1.97, .735), (2.08, .74), (2.02, .7), (2.05, .655), (1.94, .67), (1.87, .642), (1.8, .665)], -.55, -.525, CR, FINS, (2.58, 2.43, .8), role="detail")
    f.slab("hail-patch-3", UN, [(.95, .705), (1.03, .73), (1.05, .785), (1.14, .745), (1.2, .78), (1.24, .73), (1.35, .72), (1.28, .69), (1.3, .65), (1.18, .672), (1.11, .642), (1.05, .68)], .525, .55, CR, FINS, (1.4, 2.43, .8), role="detail")
    f.stack("end-plate-rear", UN, [(.6, .07, .01, .55, 14), (.82, .07, .01, .545, 14), (1.07, .07, .01, .52, 14)], TE, SHEET, order(-.5, .08, 1.07))
    f.stack("end-plate-front", UN, [(.6, 2.43, .01, .55, 14), (.82, 2.43, .01, .545, 14), (1.07, 2.43, .01, .52, 14)], TE, SHEET, order(-.5, 2.44, 1.07))
    f.stack("partition", UN, [(.82, 1.25, .01, .525, 14), (1.07, 1.25, .01, .5, 14)], TE, SHEET, order(-.4, 1.26, 1.06))
    f.slab("bend-cover", UN, [(0, .66), (.06, .6), (.06, .82), (0, .77)], -.5, .5, CR, SHEET, order(-.5, .06, .82), role="detail")
    deck(f, "r", -1, .05, 2.45, .55, .345, 12, 1.07, 1.1, .04)
    deck(f, "l", 1, .05, 2.45, .55, .345, 12, 1.07, 1.1, .04)
    blade = blob([(.07, -.04), (.2, -.045), (.275, .015), (.3, .13), (.23, .12), (.15, .055), (.07, .04)], n=4)
    for k, bone, cx in FANS:
        ring(f, f"collar-{k}", cx, [(1.04, .335), (1.1, .335), (1.1, .39), (1.13, .358), (1.185, .345)], [(1.185, .315), (1.04, .315)], 26, TE, SHEET, (2.4, cx + .385, 1.2))
        for i, deg in enumerate((180, 252, 324, 36, 108), 1):
            boomerang(f, f"fan-{k}-blade-{i}", bone, cx, 1.095, blade, .01, 16, deg, OR, 1.14 + i / 1000)
        f.stack(f"fan-{k}-hub", bone, [(1.05, cx, .09, .09, 2), (1.15, cx, .09, .09, 2)], BB, MOTOR, (2.09, cx + .09, 1.15))
        f.stack(f"motor-{k}", UN, [(1.15, cx, .075, .075, 2), (1.18, cx, .075, .075, 2), (1.2, cx, .05, .05, 2)], CR, MOTOR, (2.08, cx + .08, 1.25), role="detail")
        ring(f, f"guard-{k}-hoop", cx, [(1.175, .219), (1.195, .219)], [(1.195, .199), (1.175, .199)], 24, BB, WIRE, (2.06, cx + .02, 1.23))
        for i, (c, s) in enumerate(((.238, .238), (.238, -.238)), 1):
            f.path(f"guard-{k}-strut-{i}", UN, [(cx - c, 1.186, -s, .01), (cx + c, 1.186, s, .01)], BB, WIRE, (2.05, cx + .01, 1.24), slender=True)
        f.board(f"dust-arc-{k}", UN, arc(cx, 0, .47, .47, 208, 252, 6) + arc(cx, 0, .41, .4, 252, 208, 6), .998, 1.008, MU, SHEET, (2.3, 2.451, 1.105))
    for i, (x, y1, s) in enumerate(((.5, .9, -1), (.86, .95, -1), (2.06, .92, -1), (.72, .92, 1), (1.7, .9, 1)), 1):
        f.path(f"dust-run-{i}", UN, [(x, 1.069, s * lean(1.07), .018), (x, y1, s * lean(y1), .008)], MU, SHEET, (2.571 if s < 0 else 1.4, 2.42, 1.069))
    tilt(f, "type-plate", [(.885, 2.24, -.54, .08, .008, 14), (.99, 2.24, -.5295, .08, .008, 14)], CR, SHEET, (2.575, 2.42, 1.0), role="detail")
    f.path("chalk-number", UN, [(x, y, -lean(y), .012) for x, y in ((1.42, .9), (1.47, 1.02), (1.53, .9), (1.59, 1.02), (1.65, .9))], CR, SHEET, (2.574, 2.42, 1.0))
    for name, y, z in (("inlet", .768, .3), ("outlet", .652, -.3)):
        f.path(f"header-{name}", UN, [(2.472, y, -.45, .018), (2.472, y, -.42, .031), (2.472, y, .42, .031), (2.472, y, .45, .018)], MU, COPPER, order(-.45, 2.503, y + .03))
        f.path(f"stub-{name}", UN, [(2.472, y, z, .038), (2.555, y, z, .032)], MU, COPPER, order(z - .03, 2.55, y + .03))
        f.path(f"flange-{name}", UN, [(2.55, y, z, .083), (2.58, y, z, .083)], OR, PRIMER, order(z - .083, 2.58, y + .083))
        f.path(f"blank-{name}", UN, [(2.58, y, z, .05), (2.6, y, z, .046)], CR, PRIMER, order(z - .05, 2.6, y + .05), role="detail")
    f.stack("terminal-box", UN, [(.88, 2.488, .048, .092, 10), (1.07, 2.492, .052, .1, 10)], CR, POLY, order(-.1, 2.544, 1.069), role="detail")
    f.path("isolator-knob", UN, [(2.53, .985, 0, .04), (2.555, .985, 0, .035)], OR, POLY, order(-.04, 2.555, 1.02))
    f.run("exchange-tag", UN, [(2.503, .672, .042, .042, 5), (2.518, .672, .042, .042, 5)], CR, CARD, order(.36, 2.518, .7), zc=.41, role="detail")
    link(f, .055, .055, .013, 12)
    drawn = decisions(
        ("The same hooded table with a coarser scissor: teal hood under a cream deck, mustard fin strip with eight orange ribs over one dark rail, four splayed dark wedges, two flared teal bells with five orange boomerangs under one hoop and a wire cross, mustard headers and orange flanges with a cream centre.", "Derselbe Haubentisch mit gröberer Schere: petrolfarbene Haube unter cremefarbenem Deck, senfgelber Lamellenstreifen mit acht orangefarbenen Rippen über einer dunklen Leiste, vier gespreizte dunkle Keile, zwei ausgestellte petrolfarbene Glocken mit fünf orangefarbenen Bumerangen unter einem Ring und einem Drahtkreuz, senfgelbe Sammler und orangefarbene Flansche mit cremefarbener Mitte."),
        ("Envelope 2.6 x 1.1 x 1.2 m. Legs swell from 56 mm to 110 x 92 mm, bells flare from 690 mm to 780 mm, the hood narrows by 50 mm.", "Hüllmass 2,6 x 1,1 x 1,2 m. Die Beine wachsen von 56 mm auf 110 x 92 mm, die Glocken weiten sich von 690 mm auf 780 mm, die Haube verjüngt sich um 50 mm."),
        ("Ribs from fourteen to eight, widened to 32 mm; drips from eight to five of 36 mm; three hoops are one of 20 mm; flange, blank and bolts are an orange ring with a cream centre of 100 mm; the chalked number is one zigzag of 24 mm; the paper tag grows to 84 mm; one dust crescent per bell; lugs are dark blocks 30 mm thick that take the place of the shackles; headers grow from 56 to 62 mm.", "Rippen von vierzehn auf acht, auf 32 mm verbreitert; Tropfnasen von acht auf fünf zu 36 mm; drei Ringe sind einer von 20 mm; Flansch, Blinddeckel und Schrauben sind ein orangefarbener Ring mit cremefarbener Mitte von 100 mm; die Kreidezahl ist ein Zickzack von 24 mm; der Papieranhänger wächst auf 84 mm; eine Staubsichel je Glocke; die Ösen sind 30 mm dicke dunkle Blöcke, die für die Schäkel mit stehen; die Sammler wachsen von 56 auf 62 mm."),
        ("Foot plates, tube ends, bolts, shackles, the cable tail, glycol runs, rust tongues, the upper coil rail, the panel joint, the bar on the type plate and the string of the tag.", "Fussplatten, Rohrenden, Schrauben, Schäkel, der Kabelrest, Glykolspuren, Rostzungen, die obere Registerleiste, die Blechfuge, der Balken auf dem Typenschild und die Schnur des Anhängers."))
    modelled = decisions(
        ("Spot-colour solids part for part as drawn; the hood stays hollow with two chambers, two openings of 690 mm and open bells over the pitched blades.", "Schmuckfarbenkörper Teil für Teil wie gezeichnet; die Haube bleibt hohl mit zwei Kammern, zwei Öffnungen von 690 mm und offenen Glocken über den angestellten Schaufeln."),
        ("Sheets 20 mm, deck and bell walls 30 mm, blades 20 mm thick and pitched by 16 degrees; ribs stand 10 mm and hail patches 15 mm proud.", "Bleche 20 mm, Deck und Glockenwände 30 mm, Schaufeln 20 mm dick und um 16 Grad angestellt; die Rippen stehen 10 mm, die Hagelflecken 15 mm vor."),
        ("Slings are straps of 40 x 24 mm running straight into the lug blocks; the link is a pear of 26 mm wire; motor and cap are one drum.", "Die Schlingen sind Bänder von 40 x 24 mm, die direkt in die Ösenblöcke laufen; das Glied ist eine Birne aus 26-mm-Draht; Motor und Kappe sind eine Trommel."),
        ("Everything the drawing of this scale omits, and the inside of coil, pipes and box.", "Alles, was die Zeichnung dieses Massstabs weglässt, sowie das Innere von Register, Rohren und Kasten."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    block(f, "bearer-rear-timber", "bearer-rear", .09, .19, 0, .1, -.55, .55, MU, WOOD)
    block(f, "bearer-front-timber", "bearer-front", 2.31, 2.41, 0, .1, -.55, .55, OR, WOOD)
    for end, side, s in CORNERS:
        foot, top, out, lug = (.14, .19, .1, .3) if end == "rear" else (2.36, 2.31, 2.415, 2.2)
        tilt(f, f"leg-{end}-{side}", [(.1, foot, s * .51, .036, .036, 6), (.6, top, s * .49, .065, .06, 6)], BB, GALV, (2.55 if s < 0 else 1.46, out, .6))
        block(f, f"lug-{end}-{side}", UN, lug - .045, lug + .045, 1.1, 1.17, s * .515 - .03, s * .515 + .03, BB, GALV, z=(2.62 if s < 0 else 1.6, 2.48 if end == "front" else 2.19, 1.31))
        strap(f, end, side, 0, 1.742 if end == "rear" else 1.641, .018, .025, 3)
    for end, x in (("rear", .16), ("front", 2.34)):
        block(f, f"cross-strut-{end}", UN, x - .025, x + .025, .3, .35, -.48, .48, TE, GALV, z=order(-.4, x + .02, .35))
    block(f, "coil", UN, .11, 2.39, .6, .82, -.52, .52, MU, FINS)
    for side, s in SIDES:
        for i, x in enumerate((.32, .94, 1.56, 2.18), 1):
            block(f, f"fin-rib-{side}-{i}", UN, x - .026, x + .026, .6, .82, min(s * .5, s * .54), max(s * .5, s * .54), OR, FINS)
        tilt(f, f"side-panel-{side}", [(.82, 1.25, s * .52, 1.14, .025, 14), (1.05, 1.25, s * .495, 1.14, .025, 14)], TE, SHEET, order(-.545 if s < 0 else .49, 2.39, 1.05))
    f.slab("hail-patch-1", UN, [(.45, .7), (.54, .73), (.57, .79), (.68, .74), (.78, .78), (.8, .72), (.88, .69), (.77, .67), (.7, .63), (.62, .67), (.52, .64)], -.55, -.5, CR, FINS, (2.58, 2.38, .8), role="detail")
    f.slab("hail-patch-2", UN, [(1.05, .71), (1.14, .73), (1.17, .79), (1.27, .74), (1.38, .77), (1.4, .71), (1.48, .68), (1.36, .67), (1.29, .63), (1.21, .67), (1.11, .65)], .5, .55, CR, FINS, (1.4, 2.38, .8), role="detail")
    f.stack("end-plate-rear", UN, [(.6, .085, .025, .55, 14), (.82, .085, .025, .545, 14), (1.05, .085, .025, .52, 14)], TE, SHEET, order(-.5, .11, 1.05))
    f.stack("end-plate-front", UN, [(.6, 2.415, .025, .55, 14), (.82, 2.415, .025, .545, 14), (1.05, 2.415, .025, .52, 14)], TE, SHEET, order(-.5, 2.44, 1.05))
    f.stack("partition", UN, [(.82, 1.25, .025, .5, 14), (1.05, 1.25, .025, .48, 14)], TE, SHEET, order(-.4, 1.275, 1.04))
    block(f, "bend-cover", UN, 0, .06, .6, .82, -.5, .5, CR, SHEET, role="detail")
    deck(f, "r", -1, .05, 2.45, .55, .33, 9, 1.05, 1.1, .05)
    deck(f, "l", 1, .05, 2.45, .55, .33, 9, 1.05, 1.1, .05)
    blade = blob([(.04, -.06), (.19, -.085), (.285, .0), (.27, .14), (.18, .11), (.04, .06)], n=3)
    for k, bone, cx in FANS:
        ring(f, f"collar-{k}", cx, [(1.05, .33), (1.1, .33), (1.1, .4), (1.185, .355)], [(1.185, .3), (1.05, .3)], 18, TE, SHEET, (2.4, cx + .385, 1.2))
        for i, deg in enumerate((180, 300, 60), 1):
            boomerang(f, f"fan-{k}-blade-{i}", bone, cx, 1.095, blade, .02, 0, deg, OR, 1.14 + i / 1000)
        f.stack(f"motor-{k}", UN, [(1.12, cx, .09, .09, 2), (1.2, cx, .075, .075, 2)], CR, MOTOR, (2.08, cx + .08, 1.25), role="detail")
        for i, (x0, x1, z0, z1) in enumerate(((-.33, .33, -.018, .018), (-.018, .018, -.33, .33)), 1):
            block(f, f"guard-{k}-bar-{i}", UN, cx + x0, cx + x1, 1.149, 1.184, z0, z1, BB, WIRE, z=(2.06, cx + .01, 1.24))
    tilt(f, "type-plate", [(.88, 2.22, -.538, .1, .012, 12), (.99, 2.22, -.527, .1, .012, 12)], CR, SHEET, (2.575, 2.38, 1.0), role="detail")
    block(f, "manifold", UN, 2.44, 2.52, .62, .8, -.45, .45, MU, COPPER, cut=.02)
    for name, y, z in (("inlet", .765, .3), ("outlet", .655, -.3)):
        f.path(f"flange-{name}", UN, [(2.52, y, z, .083), (2.6, y, z, .083)], OR, PRIMER, order(z - .083, 2.6, y + .083))
    block(f, "terminal-box", UN, 2.44, 2.54, .88, 1.05, -.1, .1, CR, POLY, z=order(-.1, 2.54, 1.049), role="detail")
    link(f, .06, .06, .018, 10)
    drawn = decisions(
        ("Cream deck on a teal hood, mustard strip with four orange ribs, four dark splayed wedges with daylight between them, and two teal rings in which three fat orange petals turn round a cream cap; one mustard manifold with two orange discs at the front end.", "Cremefarbenes Deck auf petrolfarbener Haube, senfgelber Streifen mit vier orangefarbenen Rippen, vier dunkle gespreizte Keile mit Luft dazwischen und zwei petrolfarbene Ringe, in denen sich drei dicke orangefarbene Blätter um eine cremefarbene Kappe drehen; ein senfgelber Verteilerblock mit zwei orangefarbenen Scheiben am vorderen Ende."),
        ("Envelope 2.6 x 1.1 x 1.2 m. Legs taper from 130 x 120 mm to 72 mm at the foot, ring walls are at least 55 mm, ribs 52 mm, guard bars 36 mm, cross struts 50 mm.", "Hüllmass 2,6 x 1,1 x 1,2 m. Die Beine verjüngen sich von 130 x 120 mm auf 72 mm am Fuss, die Ringwände sind mindestens 55 mm, die Rippen 52 mm, die Gitterstäbe 36 mm, die Querstreben 50 mm stark."),
        ("Five blades are three petals; the guard is a cross of two bars; two headers, stubs and tube ends are one block; flange and blank are one orange disc; ribs from eight to four; one hail patch per long side, 430 mm wide; the type plate grows to 200 x 110 mm; lugs are blocks of 60 mm.", "Fünf Schaufeln sind drei Blätter; das Gitter ist ein Kreuz aus zwei Stäben; zwei Sammler, Stutzen und Rohrenden sind ein Block; Flansch und Blinddeckel sind eine orangefarbene Scheibe; Rippen von acht auf vier; ein Hagelfleck je Längsseite, 430 mm breit; das Typenschild wächst auf 200 x 110 mm; die Ösen sind Blöcke von 60 mm."),
        ("Hoops, hubs, coil rails, drips, dust crescents, chalk, tag, knob, cable and shackles.", "Ringe des Gitters, Naben, Registerleisten, Tropfnasen, Staubsicheln, Kreide, Anhänger, Drehschalter, Kabel und Schäkel."))
    modelled = decisions(
        ("The same parts as spot-colour solids; the hood is still a hollow box of 50 mm walls with a partition and two openings of 660 mm, and the rings still open onto the mustard coil.", "Dieselben Teile als Schmuckfarbenkörper; die Haube ist weiterhin ein hohler Kasten aus 50-mm-Wänden mit Trennwand und zwei Öffnungen von 660 mm, und die Ringe öffnen sich weiterhin auf das senfgelbe Register."),
        ("Walls and deck 50 mm, blades 40 mm thick and level, ribs 20 mm and hail patches 30 mm proud of the coil.", "Wände und Deck 50 mm, Schaufeln 40 mm dick und waagerecht, Rippen 20 mm und Hagelflecken 30 mm über dem Register."),
        ("Slings are straps of 50 x 36 mm; the link is a ring of 36 mm wire; motor, hub and cap are one drum on the casing, so only the petals turn.", "Die Schlingen sind Bänder von 50 x 36 mm; das Glied ist ein Ring aus 36-mm-Draht; Motor, Nabe und Kappe sind eine Trommel am Gehäuse, sodass sich nur die Blätter drehen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    block(f, "bearer-rear-timber", "bearer-rear", .09, .19, 0, .1, -.55, .55, OR, WOOD)
    block(f, "bearer-front-timber", "bearer-front", 2.31, 2.41, 0, .1, -.55, .55, OR, WOOD)
    for end, side, s in CORNERS:
        x = .15 if end == "rear" else 2.35
        tilt(f, f"leg-{end}-{side}", [(.1, x, s * .5, .045, .045, 5), (.6, x, s * .48, .08, .07, 5)], BB, GALV, (2.55 if s < 0 else 1.46, x + .08, .6))
        strap(f, end, side, 0, 1.742 if end == "rear" else 1.641, .022, .03, 3)
    block(f, "coil", UN, 0, 2.44, .6, .8, -.55, .55, MU, FINS)
    f.stack("casing", UN, [(.8, 1.22, 1.22, .55, 14), (1.02, 1.22, 1.21, .53, 14)], TE, SHEET, order(-.55, 2.44, 1.02))
    block(f, "deck", UN, 0, 2.44, 1.02, 1.1, -.55, .55, CR, SHEET, role="detail")
    for view in ("elevation", "front"):
        next(s for s in f.views[view] if s["id"] == "deck")["role"] = "body"
    for k, bone, cx in FANS:
        ring(f, f"fan-drum-{k}", cx, [(1.1, .37), (1.2, .345)], [(1.2, .235), (1.1, .235)], 14, TE, WIRE, (2.4, cx + .345, 1.2))
        f.stack(f"fan-disc-{k}", UN, [(1.1, cx, .22, .22, 2), (1.17, cx, .22, .22, 2)], OR, WHEEL, (2.2, cx + .22, 1.17))
    block(f, "manifold", UN, 2.44, 2.6, .62, .8, -.45, .45, OR, COPPER)
    block(f, "terminal-box", UN, 2.44, 2.6, .8, 1.08, -.1, .1, CR, POLY, z=order(-.1, 2.6, 1.08), role="detail")
    drawn = decisions(
        ("Three flat stripes on four dark pegs: mustard coil, teal hood, cream deck, and on it two teal rings with an orange eye; the orange manifold with the cream box marks the one end with pipes.", "Drei flache Streifen auf vier dunklen Pflöcken: senfgelbes Register, petrolfarbene Haube, cremefarbenes Deck, darauf zwei petrolfarbene Ringe mit orangefarbenem Auge; der orangefarbene Verteilerblock mit dem cremefarbenen Kasten kennzeichnet das eine Ende mit Rohren."),
        ("Envelope 2.6 x 1.1 x 1.2 m. Legs taper from 160 x 140 mm to 90 mm, deck 80 mm, rings 110 mm wide with an eye of 440 mm.", "Hüllmass 2,6 x 1,1 x 1,2 m. Die Beine verjüngen sich von 160 x 140 mm auf 90 mm, das Deck ist 80 mm stark, die Ringe sind 110 mm breit mit einem Auge von 440 mm."),
        ("Wheel, hub, motor and guard are one orange disc in a teal ring; headers and flanges are one block 160 mm deep; the terminal box is widened to 160 x 280 mm; the return bend cover is merged into the coil; both bearers are orange; the slings are straps of 60 mm.", "Laufrad, Nabe, Motor und Gitter sind eine orangefarbene Scheibe in einem petrolfarbenen Ring; Sammler und Flansche sind ein 160 mm tiefer Block; der Klemmenkasten ist auf 160 x 280 mm vergrössert; die Haube der Umkehrbögen geht im Register auf; beide Kanthölzer sind orange; die Schlingen sind Bänder von 60 mm."),
        ("Fan blades, ribs, hail patches, flange discs, cross struts, lugs, the master link and every small trace of use.", "Ventilatorschaufeln, Rippen, Hagelflecken, Flanschscheiben, Querstreben, Ösen, das Aufhängeglied und jede kleine Gebrauchsspur."))
    modelled = decisions(
        ("The same stripes, pegs and rings as solids in four spot colours and dark; the empty space under the casing stays open.", "Dieselben Streifen, Pflöcke und Ringe als Körper in vier Schmuckfarben und Dunkel; der leere Raum unter dem Gehäuse bleibt offen."),
        ("The hood narrows by 40 mm to the deck; the orange eye lies 30 mm below the rim of its ring.", "Die Haube verjüngt sich zum Deck um 40 mm; das orangefarbene Auge liegt 30 mm unter dem Rand seines Rings."),
        ("Casing and deck are closed blocks, only the rings are recessed; the eyes stand on the casing, so the fan clip does not move them.", "Gehäuse und Deck sind geschlossene Blöcke, nur die Ringe sind vertieft; die Augen stehen auf dem Gehäuse, der Ventilator-Clip bewegt sie daher nicht."),
        ("The two fan chambers and everything the drawing of this scale omits.", "Die beiden Ventilatorkammern und alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
