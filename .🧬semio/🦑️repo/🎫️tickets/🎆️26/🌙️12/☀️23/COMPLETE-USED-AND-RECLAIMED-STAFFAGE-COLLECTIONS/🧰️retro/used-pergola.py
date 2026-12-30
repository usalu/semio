"""🌹️ Retro: used park pergola with a climbing rose, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-pergola.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, X, Y, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-pergola", "🧱️components/used-pergola"
GREY, NEW, ROT, ZINC, LEAF, PETAL, CANE = "larch-weathered", "larch-new", "larch-rot", "galv-steel", "rose-leaf", "rose-petal", "rose-cane"
OR, MU, TE, BB, CR, HALF = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream", "teal"
ROWS = {"a": 1.15, "b": -1.15}
COLUMNS = {"1": -1.7, "2": 0.0, "3": 1.7}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used park pergola: mustard posts tapering down to thin teal pins, brown-black beams with wedge ends, burnt-orange boomerang braces, rafters with fin tails alternating burnt orange and mustard around the one cream replacement, the brown-black necked foot of post B1, and the rose as brown-black canes carrying teal leaf discs with cream and burnt-orange blooms.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Parkpergola gezeichnet: senfgelbe Pfosten, die sich zu dünnen petrolfarbenen Dornen verjüngen, braunschwarze Pfetten mit Keilenden, gebranntorange Bumerang-Kopfbänder, Sparren mit Flossenenden abwechselnd gebranntorange und senfgelb um den einen cremefarbenen Ersatzsparren, der braunschwarz eingeschnürte Fuss von Pfosten B1 und die Rose als braunschwarze Triebe mit petrolfarbenen Laubscheiben und creme- und gebranntorangen Blüten."}


def rank(x, y, z, e=0.0):
    """🎴️ Paint order of a part from its nearest point: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - z + e, 10 + x + e, 10 + y + e)


def rafter(f, id, bone, x, stations, half, ink, material, e=0.0, role="body"):
    """🪚️ A rafter across the beams through stations (lateral, underside, top) with half its width."""
    sections = [f.section(bone, (x, (low + top) / 2, z), half, (top - low) / 2, 14, X, Y) for z, low, top in stations]
    f._loft(id, bone, sections, ink, material, rank(x + half, stations[1][2], stations[0][0], e), role, kit.VIEWS, True, {})


def brace(f, row, tag, sections, ink, e=0.0, n=8):
    """🪃️ A knee brace in the frame of its bone: (along, bow towards the corner, half depth, half width)."""
    bone = f"brace-{row}{tag}"
    side = 1 if tag in ("1", "2r") else -1
    column = {"1": -1.64, "2l": -.06, "2r": .06, "3": 1.64}[tag]
    f.limb(bone, bone, [(u, side * bow, d, w, n) for u, bow, d, w in sections], ink, GREY, rank(column + .56 * (1 if tag in ("1", "2r") else 0), 2.3, ROWS[row] - sections[0][3], e))


def wind(f, id, bone, centre, start, turns, steps, y0, y1, a0, a1, r0, r1, ink, e=0.0, tail=()):
    """🌀️ A cane winding round a post: `steps` stations over `turns` turns from height y0 to y1, distance from the post axis a0 to a1, cane radius r0 to r1, then the hand-set `tail` stations."""
    stations = []
    for i in range(steps + 1):
        t = i / steps
        deg = math.radians(start - 360 * turns * t)
        stations.append((centre[0] + (a0 + (a1 - a0) * t) * math.cos(deg), y0 + (y1 - y0) * t, centre[1] + (a0 + (a1 - a0) * t) * math.sin(deg), r0 + (r1 - r0) * t))
    stations += list(tail)
    f.path(id, bone, stations, ink, CANE, rank(centre[0] + a0 + r0, y1, centre[1] - a0 - r0, e), slender=True)


def cane(f, id, bone, stations, ink, e=0.0):
    """🌿️ A cane through hand-set stations (x, y, z, radius)."""
    f.path(id, bone, stations, ink, CANE, rank(max(s[0] + s[3] for s in stations), max(s[1] + s[3] for s in stations), min(s[2] - s[3] for s in stations), e), slender=True)


def disc(f, id, bone, centre, radii, ink=TE, steps=7, e=0.0):
    """🥏️ A leaf disc: semi-axes ahead, up and across."""
    f.orb(id, bone, centre, radii, ink, LEAF, rank(centre[0] + radii[0], centre[1] + radii[1], centre[2] - radii[2], e), steps=steps)


def bloom(f, id, bone, centre, r, ink, steps=5):
    """🌼️ A bloom as a bead on the skin of a leaf disc."""
    f.orb(id, bone, centre, (r, r * .8, r), ink, PETAL, rank(centre[0] + r, centre[1] + r, centre[2] - r, .02), role="detail" if ink == CR else "body", steps=steps)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for row, z in ROWS.items():
        for column, x in COLUMNS.items():
            tag, bone = row + column, f"post-{row}{column}"
            foot = .36 if tag == "b1" else .108
            f.turned(f"pin-{tag}", bone, [(0, 0), (0, .017), (.1, .03), (.1, 0)], TE, ZINC, rank(x, .1, z, -.2))
            f.stack(f"plate-{tag}", bone, [(.096, x, .07, .07, 6), (.108, x, .07, .07, 6)], TE, ZINC, rank(x + .07, .108, z - .07, -.1), zc=z)
            f.stack(f"post-{tag}", bone, [(foot, x, .046 if tag == "b1" else .04, .046 if tag == "b1" else .04, 12), (1.74, x, .058, .058, 12), (2.3, x, .06, .06, 12)], MU, GREY, rank(x + .06, 2.3, z - .06), zc=z)
            for side, s in (("l", 1), ("r", -1)):
                near = z + s * .047
                f.stack(f"strap-{tag}-{side}", bone, [(.108, x, .031, .006, 12), (.308, x, .021, .006, 12)], TE, ZINC, rank(x + .031, .308, min(near - .006, z - .061), .001 if s < 0 else -.3), zc=near)
                for k, y in ((1, .165), (2, .258)):
                    f.orb(f"bolt-{tag}-{side}{k}", bone, (x, y, z + s * .056), (.011, .011, .007), MU, ZINC, rank(x + .032, y, min(z + s * .056 - .007, z - .0615), .002 if s < 0 else -.3), steps=5)
    f.stack("rot-b1", "post-b1", [(.108, -1.7, .037, .037, 10), (.19, -1.7, .026, .026, 6), (.28, -1.7, .033, .033, 6), (.36, -1.7, .046, .046, 12)], BB, ROT, rank(-1.64, .36, -1.21, .001), zc=-1.15)
    for row, z in ROWS.items():
        f.slab(f"beam-{row}", f"beam-{row}", [(-2, 2.392), (-1.77, 2.3), (1.77, 2.3), (2, 2.392), (2, 2.46), (-2, 2.46)], z - .04, z + .04, BB, GREY, rank(2, 2.46, z - .04, .03))
        for tag in ("1", "2l", "2r", "3"):
            brace(f, row, tag, [(-.03, 0, .052, .04), (.2, .034, .044, .04), (.45, .04, .036, .04), (.735, 0, .03, .04)], OR, .04)
    for i, x in enumerate([-1.88, -1.41, -.94, -.47, 0, .47, .94, 1.41, 1.88], 1):
        new = i == 5
        rafter(f, "rafter-new" if new else f"rafter-{i}", "rafter-new" if new else "rafters", x, [(-1.5, 2.508, 2.55), (-1.27, 2.43, 2.55), (1.27, 2.43, 2.55), (1.5, 2.508, 2.55)], .03, CR if new else OR if i % 2 else MU, NEW if new else GREY, role="detail" if new else "body")
    f.path("check-b2", "post-b2", [(.012, .62, -1.1975, .004), (-.006, 1.05, -1.2015, .005), (.008, 1.52, -1.207, .004)], BB, GREY, rank(.06, 2.3, -1.21, .01), role="texture", slender=True)
    f.path("check-a3", "post-a3", [(1.7475, .8, 1.165, .004), (1.7525, 1.3, 1.14, .005), (1.7565, 1.66, 1.155, .004)], BB, GREY, rank(1.76, 2.3, 1.09, .01), role="texture", slender=True)
    for tag, x, z in (("b2", 0, -1.15), ("b1", -1.7, -1.15), ("a3", 1.7, 1.15)):
        near = z - .0545 if z < 0 else z + .0545
        f.path(f"rust-run-{tag}", f"post-{tag}", [(x + .002, .152, near, .004), (x + .006, .132, near, .0045), (x + .004, .114, near, .0035)], OR, ZINC, rank(x + .04, .165, near - .009 if z < 0 else near, .004 if z < 0 else -.3), role="texture", slender=True)
    f.stack("tie-wire-low", "rose-cane", [(1.07, 1.7, .068, .068, 5), (1.084, 1.7, .068, .068, 5)], MU, ZINC, rank(1.768, 1.084, -1.218, .003), zc=-1.15)
    f.stack("tie-wire-high", "rose-cane", [(1.78, 1.7, .076, .076, 5), (1.794, 1.7, .076, .076, 5)], MU, ZINC, rank(1.776, 1.794, -1.226, .003), zc=-1.15)
    f.orb("rose-stool", "rose-cane", (1.8, .032, -1.2), (.075, .032, .07), BB, CANE, rank(1.875, .064, -1.27, .01), steps=5)
    wind(f, "cane-main", "rose-cane", (1.7, -1.15), -28, 2, 16, .05, 2.26, .108, .096, .023, .015, BB, .02, tail=[(1.775, 2.4, -1.245, .014), (1.77, 2.52, -1.22, .013), (1.76, 2.565, -1.17, .013)])
    cane(f, "cane-second", "rose-cane", [(1.845, .05, -1.235, .019), (1.9, .8, -1.25, .017), (1.925, 1.6, -1.235, .015), (1.985, 2.2, -1.22, .013), (2.03, 2.4, -1.22, .011), (2.07, 2.455, -1.225, .01), (2.11, 2.4, -1.235, .009), (2.1, 2.2, -1.245, .008), (2.08, 2.02, -1.245, .007)], BB, .02)
    cane(f, "cane-young", "rose-cane", [(1.865, .04, -1.16, .015), (1.95, .45, -1.1, .013), (2.02, .74, -1.01, .01), (2.095, .85, -.9, .007)], OR, .02)
    cane(f, "leader", "rose-crown", [(1.76, 2.565, -1.17, .015), (1.3, 2.565, -1.02, .013), (.8, 2.565, -.9, .011), (.5, 2.565, -.83, .008)], BB)
    cane(f, "branch-9", "rose-crown", [(1.77, 2.565, -1.14, .012), (1.88, 2.565, -.8, .011), (1.88, 2.565, -.3, .009), (1.88, 2.565, .17, .007)], BB)
    cane(f, "branch-8", "rose-crown", [(1.5, 2.565, -1.08, .011), (1.41, 2.565, -.7, .01), (1.41, 2.565, .1, .007)], BB)
    cane(f, "branch-7", "rose-crown", [(1.15, 2.565, -.98, .01), (.94, 2.565, -.5, .009), (.94, 2.565, -.14, .007)], BB)
    cane(f, "branch-over", "rose-crown", [(1.765, 2.565, -1.18, .011), (1.87, 2.565, -1.35, .01), (1.87, 2.565, -1.5, .008)], BB)
    cane(f, "hang-1", "rose-crown", [(1.16, 2.55, -.95, .008), (1.18, 2.3, -.93, .0075), (1.18, 2.1, -.93, .007)], OR)
    cane(f, "hang-2", "rose-crown", [(1.9, 2.55, .17, .008), (1.94, 2.35, .24, .0075), (1.955, 2.18, .27, .007)], OR)
    cane(f, "hang-3", "rose-crown", [(1.88, 2.55, -1.5, .008), (1.905, 2.3, -1.565, .0075), (1.915, 2.15, -1.57, .007)], OR)
    for i, (centre, radii) in enumerate([((1.84, .37, -1.26), (.1, .09, .1)), ((1.64, .66, -1.29), (.16, .13, .09)), ((1.85, 1.0, -1.21), (.09, .14, .16)), ((1.72, 1.33, -1.3), (.17, .12, .09)), ((1.86, 1.63, -1.12), (.09, .15, .17)), ((1.62, 1.93, -1.29), (.15, .13, .09)), ((1.85, 2.1, -1.25), (.1, .11, .13))], 1):
        disc(f, f"leaf-post-{i}", "rose-cane", centre, radii, e=.03)
    disc(f, "leaf-garland-1", "rose-cane", (2.045, 2.3, -1.225), (.11, .13, .09), e=.03)
    disc(f, "leaf-garland-2", "rose-cane", (2.065, 2.04, -1.245), (.085, .1, .08), e=.03)
    disc(f, "leaf-apex", "rose-crown", (1.58, 2.735, -1.02), (.27, .17, .25), HALF, steps=9)
    for i, (centre, radii) in enumerate([((1.18, 2.59, -.95), (.2, .055, .17)), ((.8, 2.59, -.86), (.18, .05, .15)), ((.52, 2.585, -.82), (.12, .045, .11)), ((1.9, 2.59, -.62), (.15, .055, .2)), ((1.87, 2.59, -.2), (.13, .05, .19)), ((1.9, 2.585, .14), (.1, .045, .13)), ((1.41, 2.59, -.5), (.14, .055, .19)), ((1.42, 2.585, -.08), (.11, .045, .16)), ((.95, 2.59, -.42), (.13, .05, .18)), ((1.86, 2.59, -1.47), (.16, .055, .185))], 1):
        disc(f, f"leaf-roof-{i}", "rose-crown", centre, radii, steps=5)
    for i, (centre, radii) in enumerate([((1.18, 2.11, -.93), (.07, .09, .07)), ((1.955, 2.19, .265), (.07, .09, .07)), ((1.915, 2.17, -1.57), (.06, .1, .07))], 1):
        disc(f, f"leaf-hang-{i}", "rose-crown", centre, radii, steps=5)
    for i, (bone, centre, ink) in enumerate([("rose-cane", (1.57, .73, -1.375), CR), ("rose-cane", (1.93, 1.05, -1.29), OR), ("rose-cane", (1.78, 1.4, -1.385), CR), ("rose-cane", (1.945, 1.7, -1.1), CR), ("rose-cane", (1.55, 1.98, -1.37), OR), ("rose-cane", (2.105, 2.38, -1.29), CR), ("rose-crown", (1.36, 2.82, -.93), CR), ("rose-crown", (1.16, 2.665, -.9), OR), ("rose-crown", (.78, 2.655, -.8), CR), ("rose-crown", (1.92, 2.665, -.55), CR), ("rose-crown", (1.4, 2.665, -.4), OR), ("rose-crown", (1.84, 2.665, -1.5), CR)], 1):
        bloom(f, f"bloom-{i}", bone, centre, .045, ink)
    drawn = decisions(
        ("A pergola as a mid-century print: mustard posts on thin teal pins, brown-black beams, burnt-orange boomerang braces and nine rafters in alternating inks, one of them cream and new; a rose of teal discs climbs the front right corner.", "Eine Pergola als Druck der Fünfzigerjahre: senfgelbe Pfosten auf dünnen petrolfarbenen Dornen, braunschwarze Pfetten, gebranntorange Bumerang-Kopfbänder und neun Sparren in wechselnden Farben, einer davon cremefarben und neu; eine Rose aus petrolfarbenen Scheiben klettert an der vorderen rechten Ecke."),
        ("Posts taper from 120 mm at the beam to 80 mm at the shoe, pins from 60 to 34 mm at the ground; beams end in wedges rising 92 mm over the last 230 mm; braces bow 40 mm towards the corner and thin from 104 to 60 mm; rafter tails rise 78 mm over the last 230 mm.", "Pfosten verjüngen sich von 120 mm an der Pfette auf 80 mm am Schuh, Dorne von 60 auf 34 mm am Boden; Pfetten enden in Keilen, die auf den letzten 230 mm um 92 mm steigen; Kopfbänder wölben sich 40 mm zur Ecke und verjüngen sich von 104 auf 60 mm; Sparrenenden steigen auf den letzten 230 mm um 78 mm."),
        ("The 105 sprays are 22 teal leaf discs, the largest with the halftone screen, the 26 blooms 12 beads of 90 mm; the canes are one winding bar, two canes at the post and nine bars on the rafters; plate and straps are drawn 12 mm thick; rot is a necked brown-black foot, checks are two strokes, rust runs three strokes, tie wires two mustard bands.", "Die 105 Laubbüschel sind 22 petrolfarbene Laubscheiben, die grösste mit Raster, die 26 Blüten 12 Perlen von 90 mm; die Triebe sind ein windender Stab, zwei Triebe am Pfosten und neun Stäbe auf den Sparren; Platte und Laschen sind 12 mm dick gezeichnet; die Fäule ist ein eingeschnürter braunschwarzer Fuss, Risse sind zwei Striche, Rostläufer drei Striche, Bindedrähte zwei senfgelbe Bänder."),
        ("Pegs of the braces, cogging, end grain hatch, splash dirt, carved initials, prickles and single leaves.", "Holznägel der Kopfbänder, Verkämmung, Hirnholzschraffur, Spritzschmutz, eingeschnitzte Initialen, Stacheln und einzelne Blätter."))
    modelled = decisions(
        ("The cut-out in the round: unlit spot colours, every drawn part one solid.", "Der Scherenschnitt im Raum: unbeleuchtete Schmuckfarben, jedes gezeichnete Teil ein Körper."),
        ("Posts, beams, braces and rafters are boxy lofts and plates with the tapers of the drawing; pins are turned.", "Pfosten, Pfetten, Kopfbänder und Sparren sind kantige Lofts und Platten mit den Verjüngungen der Zeichnung; Dorne sind gedreht."),
        ("Leaf discs and blooms are ellipsoids, canes round lofts of 14 to 46 mm; checks and rust runs stand 4 mm proud of the surface.", "Laubscheiben und Blüten sind Ellipsoide, Triebe runde Lofts von 14 bis 46 mm; Risse und Rostläufer stehen 4 mm vor der Fläche."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)



def s100():
    f = Fig(SLUG, FOLDER, 100)
    for row, z in ROWS.items():
        for column, x in COLUMNS.items():
            tag, bone = row + column, f"post-{row}{column}"
            f.turned(f"pin-{tag}", bone, [(0, 0), (0, .02), (.088, .032), (.088, 0)], TE, ZINC, rank(x, .088, z, -.2))
            f.stack(f"plate-{tag}", bone, [(.088, x, .075, .075, 6), (.108, x, .075, .075, 6)], TE, ZINC, rank(x + .075, .108, z - .075, -.1), zc=z)
            f.stack(f"post-{tag}", bone, [(.36, x, .046, .046, 12), (2.3, x, .06, .06, 12)] if tag == "b1" else [(.108, x, .04, .04, 12), (2.3, x, .06, .06, 12)], MU, GREY, rank(x + .06, 2.3, z - .06), zc=z)
            for side, s in (("l", 1), ("r", -1)):
                f.stack(f"strap-{tag}-{side}", bone, [(.108, x, .032, .01, 12), (.3, x, .022, .01, 12)], TE, ZINC, rank(x + .032, .3, min(z + s * .05 - .01, z - .061), .001 if s < 0 else -.3), zc=z + s * .05)
    f.stack("rot-b1", "post-b1", [(.108, -1.7, .038, .038, 10), (.23, -1.7, .027, .027, 6), (.36, -1.7, .046, .046, 12)], BB, ROT, rank(-1.64, .36, -1.21, .001), zc=-1.15)
    for row, z in ROWS.items():
        f.slab(f"beam-{row}", f"beam-{row}", [(-2, 2.4), (-1.75, 2.3), (1.75, 2.3), (2, 2.4), (2, 2.46), (-2, 2.46)], z - .04, z + .04, BB, GREY, rank(2, 2.46, z - .04, .03))
        for tag in ("1", "2l", "2r", "3"):
            brace(f, row, tag, [(-.03, 0, .052, .04), (.35, .042, .04, .04), (.735, 0, .03, .04)], OR, .04)
    for i, x in enumerate([-1.88, -1.41, -.94, -.47, 0, .47, .94, 1.41, 1.88], 1):
        new = i == 5
        rafter(f, "rafter-new" if new else f"rafter-{i}", "rafter-new" if new else "rafters", x, [(-1.5, 2.51, 2.55), (-1.25, 2.43, 2.55), (1.25, 2.43, 2.55), (1.5, 2.51, 2.55)], .03, CR if new else OR if i % 2 else MU, NEW if new else GREY, role="detail" if new else "body")
    f.path("check-b2", "post-b2", [(.01, .6, -1.201, .01), (-.008, 1.5, -1.214, .01)], BB, GREY, rank(.06, 2.3, -1.21, .01), role="texture", slender=True)
    for tag, x in (("b2", 0), ("b1", -1.7)):
        f.path(f"rust-run-{tag}", f"post-{tag}", [(x + .004, .2, -1.214, .015), (x + .008, .13, -1.214, .013)], OR, ZINC, rank(x + .04, .2, -1.23, .004), role="texture", slender=True)
    f.stack("tie-wire", "rose-cane", [(1.4, 1.7, .074, .074, 5), (1.43, 1.7, .074, .074, 5)], MU, ZINC, rank(1.774, 1.43, -1.224, .003), zc=-1.15)
    f.orb("rose-stool", "rose-cane", (1.8, .04, -1.2), (.085, .04, .08), BB, CANE, rank(1.885, .08, -1.28, .01), steps=5)
    wind(f, "cane-main", "rose-cane", (1.7, -1.15), -28, 2, 12, .06, 2.26, .112, .1, .024, .016, BB, .02, tail=[(1.775, 2.42, -1.24, .015), (1.76, 2.566, -1.17, .014)])
    cane(f, "cane-second", "rose-cane", [(1.85, .06, -1.24, .02), (1.92, 1.3, -1.25, .017), (1.99, 2.2, -1.22, .014), (2.07, 2.45, -1.225, .012), (2.105, 2.2, -1.24, .011)], BB, .02)
    cane(f, "cane-young", "rose-cane", [(1.87, .05, -1.16, .016), (1.96, .5, -1.09, .014), (2.09, .85, -.9, .011)], OR, .02)
    cane(f, "leader", "rose-crown", [(1.76, 2.566, -1.17, .016), (1.2, 2.566, -1.0, .014), (.52, 2.566, -.83, .011)], BB)
    cane(f, "branch-9", "rose-crown", [(1.77, 2.566, -1.14, .014), (1.88, 2.566, -.8, .013), (1.88, 2.566, .16, .011)], BB)
    cane(f, "branch-8", "rose-crown", [(1.5, 2.566, -1.08, .013), (1.41, 2.566, -.7, .012), (1.41, 2.566, .08, .011)], BB)
    cane(f, "branch-7", "rose-crown", [(1.15, 2.566, -.98, .012), (.94, 2.566, -.5, .011), (.94, 2.566, -.16, .011)], BB)
    cane(f, "branch-over", "rose-crown", [(1.765, 2.566, -1.18, .013), (1.87, 2.566, -1.5, .011)], BB)
    cane(f, "hang-1", "rose-crown", [(1.16, 2.55, -.95, .011), (1.18, 2.12, -.93, .011)], OR)
    cane(f, "hang-3", "rose-crown", [(1.88, 2.55, -1.5, .011), (1.91, 2.16, -1.57, .011)], OR)
    for i, (centre, radii) in enumerate([((1.66, .62, -1.3), (.18, .15, .1)), ((1.86, 1.02, -1.2), (.1, .16, .18)), ((1.7, 1.4, -1.31), (.19, .14, .1)), ((1.87, 1.74, -1.13), (.1, .16, .18)), ((1.66, 2.02, -1.3), (.17, .13, .1))], 1):
        disc(f, f"leaf-post-{i}", "rose-cane", centre, radii, e=.03)
    disc(f, "leaf-garland", "rose-cane", (2.035, 2.24, -1.235), (.12, .19, .1), e=.03)
    disc(f, "leaf-apex", "rose-crown", (1.58, 2.735, -1.02), (.28, .17, .26), HALF, steps=7)
    for i, (centre, radii) in enumerate([((1.12, 2.595, -.94), (.24, .06, .2)), ((.66, 2.595, -.84), (.2, .055, .17)), ((1.9, 2.595, -.58), (.17, .06, .24)), ((1.88, 2.595, -.02), (.15, .055, .23)), ((1.41, 2.595, -.42), (.16, .06, .23)), ((.95, 2.595, -.38), (.15, .055, .2)), ((1.86, 2.595, -1.45), (.17, .06, .205))], 1):
        disc(f, f"leaf-roof-{i}", "rose-crown", centre, radii, steps=5)
    disc(f, "leaf-hang-1", "rose-crown", (1.18, 2.1, -.93), (.085, .11, .085), steps=5)
    disc(f, "leaf-hang-3", "rose-crown", (1.915, 2.15, -1.565), (.075, .12, .085), steps=5)
    for i, (bone, centre, ink) in enumerate([("rose-cane", (1.58, .7, -1.4), CR), ("rose-cane", (1.955, 1.08, -1.3), OR), ("rose-cane", (1.76, 1.48, -1.41), CR), ("rose-crown", (1.34, 2.82, -.92), CR), ("rose-crown", (1.1, 2.68, -.86), OR), ("rose-crown", (1.92, 2.68, -.52), CR)], 1):
        bloom(f, f"bloom-{i}", bone, centre, .055, ink)
    drawn = decisions(
        ("The pergola as a poster: mustard posts on teal pins, brown-black beams, burnt-orange boomerang braces, nine rafters in alternating inks with the cream new one, and the rose as a chain of teal discs up the corner post and over three rafters.", "Die Pergola als Plakat: senfgelbe Pfosten auf petrolfarbenen Dornen, braunschwarze Pfetten, gebranntorange Bumerang-Kopfbänder, neun Sparren in wechselnden Farben mit dem cremefarbenen neuen und die Rose als Kette petrolfarbener Scheiben am Eckpfosten und über drei Sparren."),
        ("Posts taper from 120 to 80 mm in one cut, pins from 64 to 40 mm; beam wedges rise 100 mm over 250 mm, braces bow 42 mm, rafter tails rise 80 mm over 250 mm.", "Pfosten verjüngen sich in einem Schnitt von 120 auf 80 mm, Dorne von 64 auf 40 mm; Pfettenkeile steigen 100 mm auf 250 mm, Kopfbänder wölben sich 42 mm, Sparrenenden steigen 80 mm auf 250 mm."),
        ("Against 1:50: plate and straps are drawn 20 mm thick, canes at least 22 mm; 22 leaf discs become 16 larger ones, 12 blooms six of 110 mm, three hanging shoots two, two checks one stroke of 20 mm, three rust runs two of 30 mm, two tie wires one band of 30 mm; the rot neck has three levels.", "Gegenüber 1:50: Platte und Laschen sind 20 mm dick gezeichnet, Triebe mindestens 22 mm; aus 22 Laubscheiben werden 16 grössere, aus 12 Blüten sechs von 110 mm, aus drei Hängetrieben zwei, aus zwei Rissen ein Strich von 20 mm, aus drei Rostläufern zwei von 30 mm, aus zwei Bindedrähten ein Band von 30 mm; die Einschnürung der Fäule hat drei Ebenen."),
        ("The 24 bolt heads, the check of post A3, the third hanging shoot and what 1:50 already omits.", "Die 24 Schraubenköpfe, der Riss an Pfosten A3, der dritte Hängetrieb und was schon 1:50 weglässt."))
    modelled = decisions(
        ("The poster cut-out in the round, one solid per drawn part.", "Der Plakat-Scherenschnitt im Raum, ein Körper je gezeichnetem Teil."),
        ("The same tapers as the drawing: posts and rafters as boxy lofts, beams as plates, pins turned.", "Dieselben Verjüngungen wie die Zeichnung: Pfosten und Sparren als kantige Lofts, Pfetten als Platten, Dorne gedreht."),
        ("Leaf discs and blooms are ellipsoids, canes round lofts of 22 to 48 mm, straps 20 mm plates.", "Laubscheiben und Blüten sind Ellipsoide, Triebe runde Lofts von 22 bis 48 mm, Laschen 20-mm-Platten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for row, z in ROWS.items():
        for column, x in COLUMNS.items():
            tag, bone = row + column, f"post-{row}{column}"
            f.turned(f"pin-{tag}", bone, [(0, 0), (0, .022), (.108, .034), (.108, 0)], TE, ZINC, rank(x, .108, z, -.2))
            f.stack(f"post-{tag}", bone, [(.36, x, .046, .046, 12), (2.3, x, .06, .06, 12)] if tag == "b1" else [(.108, x, .042, .042, 12), (2.3, x, .06, .06, 12)], MU, GREY, rank(x + .06, 2.3, z - .06), zc=z)
    f.stack("rot-b1", "post-b1", [(.108, -1.7, .036, .036, 8), (.22, -1.7, .028, .028, 6), (.36, -1.7, .046, .046, 12)], BB, ROT, rank(-1.64, .36, -1.21, .001), zc=-1.15)
    for row, z in ROWS.items():
        f.slab(f"beam-{row}", f"beam-{row}", [(-2, 2.4), (-1.74, 2.3), (1.74, 2.3), (2, 2.4), (2, 2.46), (-2, 2.46)], z - .04, z + .04, BB, GREY, rank(2, 2.46, z - .04, .03))
        for tag in ("1", "2l", "2r", "3"):
            brace(f, row, tag, [(-.03, 0, .05, .04), (.36, .045, .042, .04), (.735, 0, .034, .04)], BB, .04)
    for i, x in enumerate([-1.88, -1.253, -.627, 0, .627, 1.253, 1.88], 1):
        new = i == 4
        rafter(f, "rafter-new" if new else f"rafter-{i}", "rafter-new" if new else "rafters", x, [(-1.5, 2.505, 2.55), (-1.24, 2.44, 2.55), (1.24, 2.44, 2.55), (1.5, 2.505, 2.55)], .03, CR if new else OR, NEW if new else GREY, role="detail" if new else "body")
    wind(f, "cane-main", "rose-cane", (1.7, -1.15), -30, 1, 8, .02, 2.3, .115, .1, .022, .018, BB, .02, tail=[(1.76, 2.568, -1.17, .018)])
    cane(f, "cane-second", "rose-cane", [(1.86, .02, -1.25, .02), (1.94, 1.4, -1.25, .018), (2.03, 2.3, -1.23, .018)], BB, .02)
    cane(f, "leader", "rose-crown", [(1.76, 2.568, -1.17, .018), (1.2, 2.568, -1.0, .018), (.6, 2.568, -.85, .018)], BB)
    cane(f, "branch-9", "rose-crown", [(1.78, 2.568, -1.14, .018), (1.88, 2.568, -.8, .018), (1.88, 2.568, .1, .018)], BB)
    cane(f, "branch-8", "rose-crown", [(1.45, 2.568, -1.06, .018), (1.3, 2.568, -.6, .018), (1.28, 2.568, -.1, .018)], BB)
    for i, (centre, radii) in enumerate([((1.72, .72, -1.33), (.22, .2, .13)), ((1.88, 1.3, -1.22), (.13, .22, .22)), ((1.7, 1.86, -1.33), (.22, .19, .13))], 1):
        disc(f, f"leaf-post-{i}", "rose-cane", centre, radii, e=.03, steps=5)
    disc(f, "leaf-garland", "rose-cane", (2.02, 2.25, -1.24), (.135, .2, .12), e=.03, steps=5)
    disc(f, "leaf-apex", "rose-crown", (1.56, 2.725, -1.03), (.31, .18, .29), steps=5)
    for i, (centre, radii) in enumerate([((.95, 2.61, -.9), (.3, .07, .25)), ((1.88, 2.61, -.4), (.2, .07, .36)), ((1.3, 2.61, -.4), (.2, .07, .3)), ((1.85, 2.61, -1.43), (.2, .07, .225))], 1):
        disc(f, f"leaf-roof-{i}", "rose-crown", centre, radii, steps=5)
    for i, (bone, centre, ink) in enumerate([("rose-cane", (1.62, .82, -1.44), CR), ("rose-cane", (1.99, 1.4, -1.34), OR), ("rose-crown", (1.32, 2.82, -.9), CR)], 1):
        bloom(f, f"bloom-{i}", bone, centre, .06, ink, steps=5)
    drawn = decisions(
        ("The pergola as a stencil: mustard posts on teal pins under a brown-black frame of beams and boomerang braces, seven burnt-orange rafters with the cream new one in the middle, and nine teal discs of rose at the corner.", "Die Pergola als Schablone: senfgelbe Pfosten auf petrolfarbenen Dornen unter einem braunschwarzen Rahmen aus Pfetten und Bumerang-Kopfbändern, sieben gebranntorange Sparren mit dem cremefarbenen neuen in der Mitte und neun petrolfarbene Rosenscheiben an der Ecke."),
        ("Posts taper from 120 to 84 mm, pins from 68 to 44 mm; braces bow 45 mm; rafter tails rise 65 mm over 260 mm; canes are 36 to 44 mm thick so they print.", "Pfosten verjüngen sich von 120 auf 84 mm, Dorne von 68 auf 44 mm; Kopfbänder wölben sich 45 mm; Sparrenenden steigen 65 mm auf 260 mm; Triebe sind 36 bis 44 mm dick, damit sie drucken."),
        ("Against 1:100: nine rafters are counted down to seven at 627 mm and take one ink, braces take the ink of the beams, the shoe is the pin alone, the main cane winds once, ten canes become five, 16 leaf discs nine larger ones and six blooms three of 120 mm; mustard stays on the posts as the one accent.", "Gegenüber 1:100: neun Sparren sind auf sieben im Abstand von 627 mm heruntergezählt und erhalten eine Farbe, Kopfbänder erhalten die Farbe der Pfetten, der Schuh ist nur der Dorn, der Haupttrieb windet einmal, aus zehn Trieben werden fünf, aus 16 Laubscheiben neun grössere und aus sechs Blüten drei von 120 mm; Senfgelb bleibt an den Pfosten als der eine Akzent."),
        ("Plates, straps, check, rust runs, tie wire, stool, young cane, hanging shoots and what 1:100 already omits.", "Platten, Laschen, Riss, Rostläufer, Bindedraht, Stock, Jungtrieb, Hängetriebe und was schon 1:100 weglässt."))
    modelled = decisions(
        ("The stencil in the round, one solid per drawn part.", "Die Schablone im Raum, ein Körper je gezeichnetem Teil."),
        ("Tapers and thickenings are the numbers of the drawing.", "Verjüngungen und Verdickungen sind die Zahlen der Zeichnung."),
        ("Leaf discs and blooms are ellipsoids, canes round lofts of 36 to 44 mm, pins turned.", "Laubscheiben und Blüten sind Ellipsoide, Triebe runde Lofts von 36 bis 44 mm, Dorne gedreht."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for row, z in ROWS.items():
        for column, x in COLUMNS.items():
            tag, bone = row + column, f"post-{row}{column}"
            f.turned(f"shoe-{tag}", bone, [(0, 0), (0, .04), (.108, .046), (.108, 0)], TE, ZINC, rank(x, .108, z, -.2))
            f.stack(f"post-{tag}", bone, [(.42, x, .048, .048, 12), (2.3, x, .06, .06, 12)] if tag == "b1" else [(.108, x, .044, .044, 12), (2.3, x, .06, .06, 12)], OR, GREY, rank(x + .06, 2.3, z - .06), zc=z)
    f.stack("rot-b1", "post-b1", [(.108, -1.7, .05, .05, 8), (.42, -1.7, .05, .05, 12)], BB, ROT, rank(-1.64, .42, -1.21, .001), zc=-1.15)
    for row, z in ROWS.items():
        f.slab(f"beam-{row}", f"beam-{row}", [(-2, 2.41), (-1.7, 2.3), (1.7, 2.3), (2, 2.41), (2, 2.46), (-2, 2.46)], z - .05, z + .05, BB, GREY, rank(2, 2.46, z - .05, .03))
        for tag in ("1", "2l", "2r", "3"):
            brace(f, row, tag, [(-.03, 0, .05, .05), (.37, .05, .045, .05), (.735, 0, .04, .05)], BB, .04)
    for i, x in enumerate([-1.88, -.94, 0, .94, 1.88], 1):
        new = i == 3
        rafter(f, "rafter-new" if new else f"rafter-{i}", "rafter-new" if new else "rafters", x, [(-1.5, 2.5, 2.56), (-1.2, 2.44, 2.56), (1.2, 2.44, 2.56), (1.5, 2.5, 2.56)], .05, CR if new else OR, NEW if new else GREY, role="detail" if new else "body")
    wind(f, "cane-main", "rose-cane", (1.7, -1.15), -40, .5, 3, .06, 2.3, .13, .12, .04, .04, BB, .02, tail=[(1.76, 2.6, -1.19, .04)])
    cane(f, "leader", "rose-crown", [(1.76, 2.6, -1.17, .04), (1.2, 2.6, -1.0, .04), (.62, 2.6, -.85, .04)], BB)
    disc(f, "leaf-post-1", "rose-cane", (1.86, .85, -1.3), (.29, .33, .24), e=.03, steps=5)
    disc(f, "leaf-post-2", "rose-cane", (1.855, 1.86, -1.32), (.3, .37, .25), e=.03, steps=5)
    disc(f, "leaf-apex", "rose-crown", (1.55, 2.66, -1.05), (.42, .245, .4), steps=5)
    disc(f, "leaf-roof", "rose-crown", (1.72, 2.67, -.28), (.32, .11, .46), steps=5)
    disc(f, "leaf-eave", "rose-crown", (1.8, 2.66, -1.38), (.3, .12, .275), steps=5)
    drawn = decisions(
        ("The pergola as a pictogram: burnt-orange posts on teal shoes, a brown-black frame, five rafters with the cream one in the middle and a teal lollipop rose at the corner.", "Die Pergola als Piktogramm: gebranntorange Pfosten auf petrolfarbenen Schuhen, ein braunschwarzer Rahmen, fünf Sparren mit dem cremefarbenen in der Mitte und eine petrolfarbene Lutscher-Rose an der Ecke."),
        ("Posts taper from 120 to 88 mm on shoes of 80 to 92 mm; beams and braces are widened from 80 to 100 mm, rafters from 60 to 100 mm, canes to 80 mm so they print; the widening lies inside the envelope.", "Pfosten verjüngen sich von 120 auf 88 mm auf Schuhen von 80 bis 92 mm; Pfetten und Kopfbänder sind von 80 auf 100 mm verbreitert, Sparren von 60 auf 100 mm, Triebe auf 80 mm, damit sie drucken; die Verbreiterung liegt innerhalb der Hülle."),
        ("Against 1:200: seven rafters are counted down to five at 940 mm, posts take the ink of the rafters, pins become shoe blocks, the rot is a plain dark foot of 0.31 m, five canes become a half winding cane and a leader, nine leaf discs five of 0.5 to 0.9 m.", "Gegenüber 1:200: sieben Sparren sind auf fünf im Abstand von 940 mm heruntergezählt, Pfosten erhalten die Farbe der Sparren, Dorne werden Schuhblöcke, die Fäule ist ein schlichter dunkler Fuss von 0,31 m, aus fünf Trieben werden ein halb windender Trieb und ein Leittrieb, aus neun Laubscheiben fünf von 0,5 bis 0,9 m."),
        ("Blooms, the mustard accent, the second cane, branches and what 1:200 already omits.", "Blüten, der senfgelbe Akzent, der zweite Trieb, Äste und was schon 1:200 weglässt."))
    modelled = decisions(
        ("The pictogram in the round, one solid per drawn part.", "Das Piktogramm im Raum, ein Körper je gezeichnetem Teil."),
        ("The widened sizes of the drawing: beams, braces and rafters 100 mm, canes 80 mm.", "Die verbreiterten Masse der Zeichnung: Pfetten, Kopfbänder und Sparren 100 mm, Triebe 80 mm."),
        ("Five ellipsoid leaf discs, two round cane lofts, turned shoes.", "Fünf Ellipsoid-Laubscheiben, zwei runde Trieb-Lofts, gedrehte Schuhe."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
