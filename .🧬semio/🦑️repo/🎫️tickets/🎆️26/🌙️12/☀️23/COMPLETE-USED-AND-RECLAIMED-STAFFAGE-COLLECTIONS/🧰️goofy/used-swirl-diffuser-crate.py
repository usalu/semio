"""🌀 Goofy used swirl diffusers in a mesh crate: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-swirl-diffuser-crate.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-swirl-diffuser-crate.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-swirl-diffuser-crate"
ZINC, FACE, BLADE, WOOD, FLEX = "galvanised-steel", "powder-coated-steel", "black-polystyrene", "softwood", "aluminium-flex"
HERO, GRID = "diffuser-1", "ceiling-grid"


def cup(k, id, bone, sw, mat, x, outer, inner, floor=None, **near):
    """🥤 An open round neck about the vertical: outer and inner skin as rows of (up, radius), closed below by a bottom at `floor`."""
    skin = outer + inner[::-1] + ([] if floor is None else [(floor, 0.0), (outer[0][0], 0.0)])
    k.solid(id, "revolve", bone, sw, mat, "body", {"profile": [[n(y - k.frame(bone)[0][1]), n(r)] for y, r in skin + outer[:1]], "axis": [0, 1, 0], "origin": k.point(bone, (x, k.frame(bone)[0][1], 0.0))})
    q = k.rotation(bone, X, Z)
    k._both(id, bone, sw, mat, "body", [{"at": k.point(bone, (x, y, 0.0)), "rx": n(r), "ry": n(r), "rotation": q} for y, r in outer], (x, (outer[0][0] + outer[-1][0]) / 2, 0.0), near, solid=False)


def throat(k, id, bone, x, y, r):
    """🕳️ The black bottom of a neck, seen from above only."""
    k.egg(id, bone, "ink", ZINC, "y", [(y - 0.006, x, r * 0.92, r * 0.92), (y, x, r, r), (y + 0.006, x, r * 0.94, r * 0.94)], near={"e": -0.03, "f": -0.03, "p": 0.06})


def pinwheel(k, tag, bone, x, y, z, look, angles, lean, r0, r1, thin, fat):
    """🌪️ Black blades leaning like a pinwheel: one tapered hose per hand-set angle, on a standing face (`look` "side") or under a lying one ("down")."""
    for a in angles:
        p, q = math.radians(a), math.radians(a + lean)
        at = lambda t, r: (x + r * math.cos(t), y + r * math.sin(t), z) if look == "side" else (x + r * math.cos(t), y, z + r * math.sin(t))
        k.rope("%s-blade-%d" % (tag, a), bone, "ink", BLADE, at(p, r0), at(q, r1), thin, fat, near={"f": -1.5, "p": -0.6} if look == "side" else {"e": -0.4, "f": -1.5})


def smudge(k, id, bone, x, y, z, r, angles, radii):
    """🌫️ A cocoa welt of dust on a standing face, bent round the wheel beyond the blade tips: one hose along hand-set angles."""
    k.bend(id, bone, "shade", FACE, [(x + r * math.cos(math.radians(a)), y + r * math.sin(math.radians(a)), z, fat) for a, fat in zip(angles, radii)], near={"e": 0.006, "f": -1.5, "p": -0.6})


def gullet(k, bone, x, y, r):
    """🕳️ The black floor of the loose duct piece: hidden in the tin at rest, just above the spigot when the piece is pulled over it."""
    k.egg("duct-throat", bone, "ink", FLEX, "y", [(y - 0.006, x, r * 0.92, r * 0.92), (y, x, r, r), (y + 0.006, x, r * 0.94, r * 0.94)], near={"e": -0.03, "f": -0.03, "p": -0.02})


def character(k):
    k.pen = 0.09
    for end, x in (("rear", -0.540), ("front", 0.540)):
        for side, z in (("right", -0.3675), ("left", 0.3675)):
            k.egg("foot-%s-%s" % (end, side), "crate", "cherry" if (end, side) in (("front", "right"), ("rear", "left")) else "shade", ZINC, "y", [(0.000, x, 0.048, 0.040), (0.020, x, 0.056, 0.046), (0.085, x, 0.078, 0.050), (0.112, x, 0.074, 0.046)], exponent=7, cz=z)
            k.box("post-%s-%s" % (end, side), "crate", "shade", ZINC, math.copysign(0.5965, x), 0.540, math.copysign(0.394, z), 0.0235, 0.420, 0.0235)
    for side, z in (("right", -0.3935), ("left", 0.3935)):
        k.box("base-" + side, "crate", "shade", ZINC, 0.0, 0.127, z, 0.600, 0.027, 0.024)
        k.box("rim-" + side, "crate", "shade", ZINC, 0.0, 0.948, z, 0.620, 0.022, 0.024)
    for end, x in (("rear", -0.596), ("front", 0.596)):
        k.box("base-" + end, "crate", "shade", ZINC, x, 0.127, 0.0, 0.024, 0.027, 0.380)
        k.box("rim-" + end, "crate", "shade", ZINC, x, 0.948, 0.0, 0.024, 0.022, 0.380)
    for i, z in ((1, -0.302), (2, -0.151), (3, 0.0), (4, 0.151), (5, 0.302)):
        k.box("board-%d" % i, "crate", "sunflower", WOOD, 0.0, 0.158, z, 0.570, 0.013, 0.070)
    k.box("mid-rail", "crate", "shade", ZINC, 0.0, 0.612, -0.398, 0.575, 0.017, 0.018)
    k.box("flap-foot", "crate", "shade", ZINC, 0.0, 0.659, -0.400, 0.556, 0.016, 0.014)
    k.box("flap-rear", "crate", "shade", ZINC, -0.543, 0.790, -0.400, 0.015, 0.128, 0.014)
    k.box("flap-front", "crate", "shade", ZINC, 0.543, 0.790, -0.400, 0.015, 0.128, 0.014)
    for i, x in ((1, -0.402), (2, -0.186), (3, 0.0), (4, 0.186), (5, 0.402)):
        k.bar("wire-right-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, -0.400), (x, 0.935, -0.400), 0.0130)
        k.bar("wire-left-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, 0.404), (x, 0.935, 0.404), 0.0130)
    k.bend("wire-right-along-1", "mesh", "shade", ZINC, [(-0.580, 0.318, -0.400, 0.0130), (0.200, 0.318, -0.400, 0.0130), (0.310, 0.296, -0.400, 0.0135), (0.402, 0.246, -0.400, 0.0135), (0.490, 0.290, -0.400, 0.0135), (0.580, 0.318, -0.400, 0.0130)])
    for i, y in ((2, 0.522), (3, 0.785)):
        k.bar("wire-right-along-%d" % i, "mesh", "shade", ZINC, (-0.580, y, -0.400), (0.580, y, -0.400), 0.0130)
    for i, y in ((1, 0.318), (2, 0.522), (3, 0.785)):
        k.bar("wire-left-along-%d" % i, "mesh", "shade", ZINC, (-0.580, y, 0.404), (0.580, y, 0.404), 0.0130)
        k.bar("wire-rear-across-%d" % i, "mesh", "shade", ZINC, (-0.606, y, -0.375), (-0.606, y, 0.375), 0.0130)
        k.bar("wire-front-across-%d" % i, "mesh", "shade", ZINC, (0.606, y, -0.375), (0.606, y, 0.375), 0.0130)
    for i, z in ((1, -0.190), (2, 0.0), (3, 0.190)):
        k.bar("wire-rear-up-%d" % i, "mesh", "shade", ZINC, (-0.606, 0.150, z), (-0.606, 0.935, z), 0.0130)
        k.bar("wire-front-up-%d" % i, "mesh", "shade", ZINC, (0.606, 0.150, z), (0.606, 0.935, z), 0.0130)
    for tag, x, face, tin in (("u1", -0.292, -0.369, -0.292), ("u2", 0.292, -0.369, -0.292), ("u3", -0.292, -0.016, -0.090), ("u4", 0.292, -0.016, -0.090), ("u5", -0.292, 0.016, 0.090), ("u6", 0.292, 0.016, 0.090), ("u7", -0.292, 0.369, 0.292), ("u8", 0.292, 0.369, 0.292)):
        k.box(tag + "-face", "stack", "cream", FACE, x, 0.465, face, 0.284, 0.293, 0.013)
        k.box(tag + "-tin", "stack", "sky", ZINC, x, 0.462, tin, 0.258, 0.262, 0.060)
    for tag, x, z in (("u1", -0.292, -0.190), ("u2", 0.292, -0.190), ("u7", -0.292, 0.190), ("u8", 0.292, 0.190)):
        k.egg(tag + "-necks", "stack", "cream", ZINC, "z", [(z - 0.048, x, 0.098, 0.098), (z - 0.006, x, 0.098, 0.098), (z, x, 0.088, 0.088), (z + 0.006, x, 0.098, 0.098), (z + 0.048, x, 0.098, 0.098)], cz=0.462)
    pinwheel(k, "u1", "stack", -0.292, 0.445, -0.379, "side", (18, 54, 90, 126, 162, 198, 270, 306, 342), 22, 0.082, 0.198, 0.006, 0.0135)
    pinwheel(k, "u2", "stack", 0.292, 0.445, -0.379, "side", (18, 54, 90, 126, 162, 198, 234, 270, 306, 342), 22, 0.082, 0.198, 0.006, 0.0135)
    pinwheel(k, "u7", "stack", -0.292, 0.445, 0.379, "side", (18, 54, 90, 126, 162, 198, 234, 270, 306, 342), 22, 0.082, 0.198, 0.006, 0.0135)
    pinwheel(k, "u8", "stack", 0.292, 0.445, 0.379, "side", (18, 54, 90, 126, 162, 198, 234, 270, 306, 342), 22, 0.082, 0.198, 0.006, 0.0135)
    for tag, x, low in (("u1", -0.292, 272), ("u2", 0.292, 258)):
        for i, a in ((1, 180), (2, low), (3, 362)):
            smudge(k, "%s-dust-%d" % (tag, i), "stack", x, 0.445, -0.368, 0.242, (a - 27, a - 14, a, a + 14, a + 27), (0.010, 0.017, 0.020, 0.017, 0.010))
    for tag, x, z in (("u1", -0.292, -0.383), ("u2", 0.292, -0.383), ("u7", -0.292, 0.383), ("u8", 0.292, 0.383)):
        k.bead(tag + "-cap", "stack", "sky", FACE, (x, 0.445, z), (0.036, 0.036, 0.010))
    k.box("sign", "crate", "sky", ZINC, 0.0, 0.262, -0.4105, 0.112, 0.068, 0.006)
    k.bead("sign-ghost", "crate", "cream", ZINC, (0.008, 0.262, -0.4160), (0.062, 0.034, 0.0015))
    for i, x in ((1, -0.090), (2, 0.090)):
        k.bead("sign-rivet-%d" % i, "crate", "ink", ZINC, (x, 0.262, -0.4160), (0.008, 0.008, 0.0015))
    for side, z in (("right", -0.299), ("left", 0.299)):
        k.box("tee-" + side, GRID, "cream", FACE, 0.0, 0.786, z, 0.580, 0.019, 0.014)
    for tag, x in (("rear", -0.566), ("mid", 0.0), ("front", 0.566)):
        k.box("tee-" + tag, GRID, "cream", FACE, x, 0.786, 0.0, 0.014, 0.019, 0.285)
    for tag, bone, x, rear, front in (("u9", "stack", -0.283, -0.190, 0.190), ("d1", HERO, 0.283, -0.203, 0.227)):
        k.box(tag + "-face", bone, "cream", FACE, x, 0.777, 0.0, 0.264, 0.011, 0.278)
        k.box(tag + "-tin", bone, "sky", ZINC, x, 0.846, 0.0, 0.248, 0.058, 0.258)
        for i, dx, z in ((1, rear, -0.268), (2, front, -0.268), (3, rear, 0.268), (4, front, 0.268)):
            k.box("%s-lug-%d" % (tag, i), bone, "cream", ZINC, x + dx, 0.904, z, 0.022, 0.026, 0.009)
    pinwheel(k, "d1", HERO, 0.283, 0.773, 0.0, "down", (18, 54, 90, 126, 162, 198, 234, 270, 306, 342), 22, 0.082, 0.198, 0.006, 0.0135)
    k.bead("d1-cap", HERO, "sky", FACE, (0.283, 0.765, 0.0), (0.036, 0.010, 0.036), near={"e": -0.4, "f": -0.4})
    cup(k, "u9-neck", "stack", "sky", ZINC, -0.283, [(0.896, 0.094), (0.940, 0.094), (0.946, 0.088)], [(0.910, 0.076), (0.946, 0.078)], 0.910, e=-0.02, f=-0.02)
    throat(k, "u9-throat", "stack", -0.283, 0.912, 0.077)
    cup(k, "u9-flex", "stack", "cream", FLEX, -0.283, [(0.908, 0.116), (0.916, 0.128), (0.928, 0.118), (0.938, 0.128), (0.950, 0.118), (0.959, 0.127), (0.967, 0.118)], [(0.908, 0.096), (0.967, 0.096)])
    cup(k, "d1-neck", HERO, "sky", ZINC, 0.283, [(0.896, 0.096), (0.908, 0.106), (0.918, 0.100), (0.940, 0.100), (0.950, 0.106), (0.956, 0.098)], [(0.910, 0.080), (0.956, 0.082)], 0.910, e=-0.02, f=-0.02)
    throat(k, "d1-throat", HERO, 0.283, 0.912, 0.081)
    cup(k, "duct-piece", "duct-collar", "cream", FLEX, 0.283, [(0.793, 0.118), (0.804, 0.130), (0.820, 0.120), (0.836, 0.130), (0.852, 0.120), (0.868, 0.130), (0.884, 0.120), (0.896, 0.130), (0.902, 0.118)], [(0.793, 0.110), (0.902, 0.110)], e=-0.01, f=-0.01, p=-0.06)
    gullet(k, "duct-collar", 0.283, 0.818, 0.100)
    k.bend("u9-tongue-a", "stack", "cream", FLEX, [(-0.325, 0.930, -0.105, 0.030), (-0.355, 0.934, -0.200, 0.031), (-0.372, 0.922, -0.272, 0.032), (-0.382, 0.872, -0.312, 0.031), (-0.390, 0.822, -0.318, 0.018)], sagittal=False)
    k.bend("u9-tongue-b", "stack", "cream", FLEX, [(-0.280, 0.930, -0.112, 0.032), (-0.284, 0.936, -0.205, 0.034), (-0.288, 0.922, -0.278, 0.036), (-0.288, 0.850, -0.322, 0.036), (-0.284, 0.752, -0.330, 0.020)], sagittal=False)
    k.bend("u9-tongue-c", "stack", "cream", FLEX, [(-0.238, 0.930, -0.105, 0.030), (-0.212, 0.934, -0.200, 0.031), (-0.198, 0.922, -0.272, 0.032), (-0.186, 0.886, -0.310, 0.030), (-0.176, 0.846, -0.316, 0.018)], sagittal=False)
    for tag, z in (("right", -0.270), ("left", 0.270)):
        k.bar("rod-rear-" + tag, "hangers-rear", "ink", ZINC, (0.080, 0.922, z), (0.530, 0.922, z), 0.0095)
    for tag, z in (("right", -0.270), ("left", 0.270)):
        k.bar("rod-front-" + tag, "hangers-front", "ink", ZINC, (0.520, 0.922, z), (0.070, 0.922, z), 0.0095)
    k.bead("rust-rim", "crate", "cherry", ZINC, (0.360, 0.949, -0.416), (0.090, 0.015, 0.0015))
    k.bead("rust-rim-top", "crate", "cherry", ZINC, (-0.596, 0.9685, 0.180), (0.016, 0.0015, 0.080))
    k.bead("dust-wipe-1", HERO, "cream", ZINC, (0.440, 0.9045, -0.130), (0.055, 0.003, 0.032))
    k.bead("dust-wipe-2", HERO, "cream", ZINC, (0.450, 0.9045, 0.150), (0.034, 0.003, 0.060))
    return (
        text("The character: a dull cocoa mesh box on tapered feet, two of them rusted cherry, crammed with sky-blue tin boxes; behind the wide net two big cream faces look out, each with a black pinwheel of leaning blades round a blue button, and one blade of the left wheel is missing. On top lie two blue tins with open necks; out of the left one hangs a cut cream duct like a three-pointed tongue over the edge.", "Die Figur: eine stumpf kakaobraune Gitterbox auf konischen Füßen, zwei davon kirschrot verrostet, vollgestopft mit himmelblauen Blechkästen; hinter dem weiten Netz schauen zwei große cremeweiße Gesichter hervor, jedes mit einem schwarzen Windrad aus schrägen Lamellen um einen blauen Knopf, und dem linken Rad fehlt eine Lamelle. Obenauf liegen zwei blaue Kästen mit offenen Hälsen; aus dem linken hängt ein abgeschnittener cremeweißer Schlauch wie eine dreizipflige Zunge über den Rand."),
        text("Ten blades per wheel instead of 24, swelling from 12 to 27 mm and leaning by 22 degrees, button 72 mm; mesh wires 26 mm instead of 5 mm at about 200 mm pitch, placed so that they frame the buttons; faces 26 mm thick, posts and rim 48 mm, ceiling tees 28 mm, rods 19 mm; mid rail 45 mm higher so that the wheels stay free. The outer box is that of the real lot. Pen 0.09 (0.225 mm contour) so that the wires keep their colour.", "Zehn Lamellen je Rad statt 24, von 12 auf 27 mm anschwellend und um 22 Grad geneigt, Knopf 72 mm; Gitterdrähte 26 mm statt 5 mm im Abstand von rund 200 mm, so gesetzt, dass sie die Knöpfe rahmen; Fronten 26 mm dick, Pfosten und Rand 48 mm, Deckenschienen 28 mm, Stangen 19 mm; Mittelriegel 45 mm höher, damit die Räder frei bleiben. Der äußere Kasten ist der des echten Loses. Stift 0,09 (0,225 mm Kontur), damit die Drähte ihre Farbe behalten."),
        text("Two necks that meet are one cream drum with a waist. The box and mesh are cocoa for weathered zinc, the tins sky for clean zinc. Necks and duct pieces are hollow; the loose duct piece has a black floor just above the spigot, so that it stays open from above when it is pulled over it. Traces of use: the missing blade, three cocoa dust smudges beyond the blade tips of each near face, the cut duct, two rusted feet, two rust blooms on the rim, one bent wire, the pale ghost of the label between two rivets, two wipe marks in the dust of the right lid.", "Zwei Hälse, die sich treffen, sind eine cremeweiße Trommel mit Taille. Box und Gitter sind kakaobraun für verwittertes Zink, die Kästen himmelblau für sauberes. Hälse und Schlauchstücke sind hohl; das lose Schlauchstück hat einen schwarzen Boden knapp über dem Stutzen, damit es übergestülpt von oben offen bleibt. Gebrauchsspuren: die fehlende Lamelle, je drei kakaobraune Staubwülste jenseits der Lamellenspitzen der zwei vorderen Gesichter, der abgeschnittene Schlauch, zwei verrostete Füße, zwei Rostblüten am Rand, ein verbogener Draht, der blasse Umriss des Etiketts zwischen zwei Nieten, zwei Wischspuren im Staub des rechten Deckels."),
        text("Blades of the faces that nobody can see (two middle rows and the left lying diffuser), latches, dust smudges on the two far faces, dust arcs round the buttons, dust streaks on the box sides, seams.", "Lamellen der Fronten, die niemand sieht (zwei mittlere Reihen und der linke liegende Auslass), Riegel, Staubwülste der zwei hinteren Gesichter, Staubbögen um die Knöpfe, Staubstreifen an den Boxseiten, Nähte."),
    )


def toy(k):
    k.pen = 0.06
    for end, x in (("rear", -0.535), ("front", 0.535)):
        for side, z in (("right", -0.3625), ("left", 0.3625)):
            k.egg("foot-%s-%s" % (end, side), "crate", "cherry" if (end, side) in (("front", "right"), ("rear", "left")) else "shade", ZINC, "y", [(0.000, x, 0.052, 0.045), (0.022, x, 0.060, 0.052), (0.085, x, 0.083, 0.055), (0.112, x, 0.078, 0.050)], exponent=7, cz=z)
            k.box("post-%s-%s" % (end, side), "crate", "shade", ZINC, math.copysign(0.592, x), 0.540, math.copysign(0.3895, z), 0.028, 0.420, 0.028)
    for side, z in (("right", -0.3895), ("left", 0.3895)):
        k.box("base-" + side, "crate", "shade", ZINC, 0.0, 0.130, z, 0.596, 0.030, 0.028)
        k.box("rim-" + side, "crate", "shade", ZINC, 0.0, 0.942, z, 0.620, 0.028, 0.028)
    for end, x in (("rear", -0.592), ("front", 0.592)):
        k.box("base-" + end, "crate", "shade", ZINC, x, 0.130, 0.0, 0.028, 0.030, 0.372)
        k.box("rim-" + end, "crate", "shade", ZINC, x, 0.942, 0.0, 0.028, 0.028, 0.372)
    k.box("board-3", "crate", "sunflower", WOOD, 0.0, 0.158, 0.0, 0.565, 0.018, 0.362)
    k.box("mid-rail", "crate", "shade", ZINC, 0.0, 0.640, -0.394, 0.570, 0.025, 0.022)
    for i, x in ((1, -0.480), (3, -0.170), (6, 0.170), (8, 0.480)):
        k.bar("wire-right-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, -0.396), (x, 0.930, -0.396), 0.0165)
        k.bar("wire-left-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, 0.400), (x, 0.930, 0.400), 0.0165)
    k.bend("wire-right-along-1", "mesh", "shade", ZINC, [(-0.575, 0.320, -0.396, 0.0165), (0.230, 0.320, -0.396, 0.0165), (0.340, 0.296, -0.396, 0.0170), (0.420, 0.250, -0.396, 0.0180), (0.500, 0.290, -0.396, 0.0170), (0.575, 0.320, -0.396, 0.0165)])
    k.bar("wire-right-along-4", "mesh", "shade", ZINC, (-0.575, 0.790, -0.396), (0.575, 0.790, -0.396), 0.0165)
    for i, y in ((1, 0.320), (3, 0.560), (5, 0.790)):
        k.bar("wire-left-along-%d" % i, "mesh", "shade", ZINC, (-0.575, y, 0.400), (0.575, y, 0.400), 0.0165)
        k.bar("wire-rear-across-%d" % i, "mesh", "shade", ZINC, (-0.602, y, -0.370), (-0.602, y, 0.370), 0.0165)
        k.bar("wire-front-across-%d" % i, "mesh", "shade", ZINC, (0.602, y, -0.370), (0.602, y, 0.370), 0.0165)
    for i, z in ((1, -0.190), (4, 0.190)):
        k.bar("wire-rear-up-%d" % i, "mesh", "shade", ZINC, (-0.602, 0.150, z), (-0.602, 0.930, z), 0.0165)
        k.bar("wire-front-up-%d" % i, "mesh", "shade", ZINC, (0.602, 0.150, z), (0.602, 0.930, z), 0.0165)
    for tag, x, face, tin in (("u1", -0.286, -0.358, -0.268), ("u2", 0.286, -0.358, -0.268), ("u3", -0.286, -0.020, -0.105), ("u4", 0.286, -0.020, -0.105), ("u5", -0.286, 0.020, 0.105), ("u6", 0.286, 0.020, 0.105), ("u7", -0.286, 0.358, 0.268), ("u8", 0.286, 0.358, 0.268)):
        k.box(tag + "-face", "stack", "cream", FACE, x, 0.465, face, 0.276, 0.291, 0.018)
        k.box(tag + "-tin", "stack", "sky", ZINC, x, 0.460, tin, 0.250, 0.258, 0.068)
    pinwheel(k, "u1", "stack", -0.286, 0.445, -0.370, "side", (10, 55, 100, 145, 190, 280, 325), 24, 0.092, 0.186, 0.009, 0.0175)
    pinwheel(k, "u2", "stack", 0.286, 0.445, -0.370, "side", (10, 55, 100, 145, 190, 235, 280, 325), 24, 0.092, 0.186, 0.009, 0.0175)
    pinwheel(k, "u7", "stack", -0.286, 0.445, 0.370, "side", (10, 55, 100, 145, 190, 235, 280, 325), 24, 0.092, 0.186, 0.009, 0.0175)
    pinwheel(k, "u8", "stack", 0.286, 0.445, 0.370, "side", (10, 55, 100, 145, 190, 235, 280, 325), 24, 0.092, 0.186, 0.009, 0.0175)
    for tag, x, z in (("u1", -0.286, -0.377), ("u2", 0.286, -0.377), ("u7", -0.286, 0.377), ("u8", 0.286, 0.377)):
        k.bead(tag + "-cap", "stack", "sky", FACE, (x, 0.445, z), (0.042, 0.042, 0.010))
    k.box("sign", "crate", "sky", ZINC, 0.0, 0.250, -0.408, 0.105, 0.065, 0.008)
    for side, z in (("right", -0.293), ("left", 0.293)):
        k.box("tee-" + side, GRID, "cream", FACE, 0.0, 0.786, z, 0.570, 0.021, 0.020)
    for tag, x in (("rear", -0.548), ("mid", 0.0), ("front", 0.548)):
        k.box("tee-" + tag, GRID, "cream", FACE, x, 0.786, 0.0, 0.020, 0.021, 0.275)
    for tag, bone, x in (("u9", "stack", -0.274), ("d1", HERO, 0.274)):
        k.box(tag + "-face", bone, "cream", FACE, x, 0.780, 0.0, 0.250, 0.015, 0.270)
        k.box(tag + "-tin", bone, "sky", ZINC, x, 0.846, 0.0, 0.234, 0.058, 0.248)
    for i, x, z in ((1, 0.090, -0.262), (2, 0.500, -0.262), (3, 0.090, 0.262), (4, 0.500, 0.262)):
        k.box("d1-lug-%d" % i, HERO, "cream", ZINC, x, 0.900, z, 0.028, 0.030, 0.014)
    pinwheel(k, "d1", HERO, 0.274, 0.778, 0.0, "down", (10, 55, 100, 145, 190, 235, 280, 325), 24, 0.092, 0.186, 0.009, 0.0175)
    k.bead("d1-cap", HERO, "sky", FACE, (0.274, 0.764, 0.0), (0.042, 0.010, 0.042), near={"e": -0.4, "f": -0.4})
    cup(k, "u9-flex", "stack", "cream", FLEX, -0.274, [(0.896, 0.124), (0.910, 0.136), (0.928, 0.124), (0.946, 0.136), (0.960, 0.126)], [(0.910, 0.086), (0.960, 0.090)], 0.910)
    throat(k, "u9-throat", "stack", -0.274, 0.913, 0.087)
    cup(k, "d1-neck", HERO, "sky", ZINC, 0.274, [(0.896, 0.106), (0.910, 0.118), (0.924, 0.112), (0.948, 0.118), (0.956, 0.108)], [(0.910, 0.080), (0.956, 0.084)], 0.910, e=-0.02, f=-0.02)
    throat(k, "d1-throat", HERO, 0.274, 0.913, 0.081)
    cup(k, "duct-piece", "duct-collar", "cream", FLEX, 0.274, [(0.794, 0.128), (0.808, 0.142), (0.832, 0.130), (0.856, 0.142), (0.880, 0.130), (0.896, 0.142), (0.902, 0.130)], [(0.794, 0.121), (0.902, 0.121)], e=-0.01, f=-0.01, p=-0.06)
    gullet(k, "duct-collar", 0.274, 0.818, 0.110)
    k.bend("u9-tongue-a", "stack", "cream", FLEX, [(-0.330, 0.928, -0.110, 0.040), (-0.354, 0.926, -0.215, 0.040), (-0.364, 0.902, -0.280, 0.040), (-0.372, 0.838, -0.312, 0.024)], sagittal=False)
    k.bend("u9-tongue-b", "stack", "cream", FLEX, [(-0.232, 0.928, -0.110, 0.040), (-0.236, 0.926, -0.215, 0.042), (-0.240, 0.900, -0.285, 0.042), (-0.240, 0.752, -0.322, 0.026)], sagittal=False)
    for tag, z in (("right", -0.262), ("left", 0.262)):
        k.bar("rod-rear-" + tag, "hangers-rear", "ink", ZINC, (0.084, 0.922, z), (0.526, 0.922, z), 0.012)
    for tag, z in (("right", -0.262), ("left", 0.262)):
        k.bar("rod-front-" + tag, "hangers-front", "ink", ZINC, (0.516, 0.922, z), (0.074, 0.922, z), 0.012)
    k.bead("rust-rim", "crate", "cherry", ZINC, (0.360, 0.942, -0.416), (0.105, 0.022, 0.0015))
    k.bead("dust-wipe-1", HERO, "cream", ZINC, (0.455, 0.9045, -0.150), (0.042, 0.003, 0.038))
    return (
        text("The toy: a cocoa mesh box with fat wires and two cherry feet, two cream faces with black pinwheels behind the net, two blue tins with open necks on top and a cream two-pointed duct tongue over the edge.", "Das Spielzeug: eine kakaobraune Gitterbox mit dicken Drähten und zwei kirschroten Füßen, zwei cremeweiße Gesichter mit schwarzen Windrädern hinter dem Netz, obenauf zwei blaue Kästen mit offenen Hälsen und eine cremeweiße zweizipflige Schlauchzunge über dem Rand."),
        text("Eight blades per wheel, 18 to 35 mm wide and leaning by 24 degrees, button 84 mm; wires 33 mm with four uprights per long side, one left and one right of each wheel; posts and rim 56 mm, mid rail 50 mm, faces 36 mm thick, tees 40 mm, rods 24 mm, duct 272 mm wide. Pen 0.06 (0.15 mm contour).", "Acht Lamellen je Rad, 18 bis 35 mm breit und um 24 Grad geneigt, Knopf 84 mm; Drähte 33 mm mit vier Stäben je Langseite, einer links und einer rechts von jedem Rad; Pfosten und Rand 56 mm, Mittelriegel 50 mm, Fronten 36 mm dick, Schienen 40 mm, Stangen 24 mm, Schlauch 272 mm breit. Stift 0,06 (0,15 mm Kontur)."),
        text("The boards are one floor, the flap frame is part of the mid rail, the tins of two neighbouring rows meet without necks, the left neck is one with its duct. Traces of use: the missing blade, the cut duct, two rusted feet, one rust bloom, the bent wire, one wipe mark.", "Die Bretter sind ein Boden, der Klappenrahmen ist Teil des Mittelriegels, die Kästen zweier Nachbarreihen treffen sich ohne Hälse, der linke Hals ist eins mit seinem Schlauch. Gebrauchsspuren: die fehlende Lamelle, der abgeschnittene Schlauch, zwei verrostete Füße, eine Rostblüte, der verbogene Draht, eine Wischspur."),
        text("One upright wire per long side and per end, label ghost and rivets, lugs of the left lying diffuser, second rust bloom, dust smudges at the blade tips.", "Ein senkrechter Draht je Lang- und Stirnseite, Etikettumriss und Nieten, Laschen des linken liegenden Auslasses, zweite Rostblüte, Staubwülste an den Lamellenspitzen."),
    )


def pictogram(k):
    k.pen = 0.045
    for end, x in (("rear", -0.525), ("front", 0.525)):
        for side, z in (("right", -0.3475), ("left", 0.3475)):
            k.egg("foot-%s-%s" % (end, side), "crate", "cherry" if (end, side) == ("front", "right") else "shade", ZINC, "y", [(0.000, x, 0.066, 0.060), (0.025, x, 0.076, 0.068), (0.085, x, 0.092, 0.070), (0.115, x, 0.086, 0.064)], exponent=7, cz=z)
            k.box("post-%s-%s" % (end, side), "crate", "shade", ZINC, math.copysign(0.584, x), 0.535, math.copysign(0.3815, z), 0.036, 0.415, 0.036)
    for side, z in (("right", -0.3815), ("left", 0.3815)):
        k.box("base-" + side, "crate", "shade", ZINC, 0.0, 0.138, z, 0.590, 0.038, 0.036)
        k.box("rim-" + side, "crate", "shade", ZINC, 0.0, 0.934, z, 0.620, 0.036, 0.036)
    for end, x in (("rear", -0.584), ("front", 0.584)):
        k.box("base-" + end, "crate", "shade", ZINC, x, 0.138, 0.0, 0.036, 0.038, 0.355)
        k.box("rim-" + end, "crate", "shade", ZINC, x, 0.934, 0.0, 0.036, 0.036, 0.355)
    k.box("board-3", "crate", "sunflower", WOOD, 0.0, 0.160, 0.0, 0.555, 0.020, 0.350)
    k.box("mid-rail", "crate", "shade", ZINC, 0.0, 0.672, -0.388, 0.560, 0.032, 0.028)
    for i, x in ((4, 0.0),):
        k.bar("wire-right-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, -0.394), (x, 0.925, -0.394), 0.023)
        k.bar("wire-left-up-%d" % i, "mesh", "shade", ZINC, (x, 0.150, 0.394), (x, 0.925, 0.394), 0.023)
    k.bar("wire-right-along-1", "mesh", "shade", ZINC, (-0.560, 0.262, -0.394), (0.560, 0.262, -0.394), 0.023)
    k.bar("wire-left-along-1", "mesh", "shade", ZINC, (-0.560, 0.262, 0.394), (0.560, 0.262, 0.394), 0.023)
    k.bar("wire-left-along-4", "mesh", "shade", ZINC, (-0.560, 0.672, 0.394), (0.560, 0.672, 0.394), 0.023)
    for end, x in (("rear", -0.596), ("front", 0.596)):
        k.bar("wire-%s-up-2" % end, "mesh", "shade", ZINC, (x, 0.150, 0.0), (x, 0.925, 0.0), 0.023)
        k.bar("wire-%s-across-1" % end, "mesh", "shade", ZINC, (x, 0.390, -0.355), (x, 0.390, 0.355), 0.023)
        k.bar("wire-%s-across-4" % end, "mesh", "shade", ZINC, (x, 0.672, -0.355), (x, 0.672, 0.355), 0.023)
    for tag, x, z in (("u1", -0.276, -0.332), ("u2", 0.276, -0.332), ("u7", -0.276, 0.332), ("u8", 0.276, 0.332)):
        k.box(tag + "-face", "stack", "cream", FACE, x, 0.462, z, 0.266, 0.286, 0.026)
    for tag, x in (("u3", -0.276), ("u4", 0.276)):
        k.box(tag + "-face", "stack", "cream", FACE, x, 0.462, 0.0, 0.266, 0.286, 0.034)
    for tag, x, z in (("u1", -0.276, -0.172), ("u2", 0.276, -0.172), ("u7", -0.276, 0.172), ("u8", 0.276, 0.172)):
        k.box(tag + "-tin", "stack", "sky", ZINC, x, 0.456, z, 0.236, 0.252, 0.130)
    pinwheel(k, "u1", "stack", -0.276, 0.462, -0.348, "side", (30, 90, 150, 270, 330), 26, 0.094, 0.166, 0.016, 0.026)
    pinwheel(k, "u2", "stack", 0.276, 0.462, -0.348, "side", (30, 90, 150, 210, 270, 330), 26, 0.094, 0.166, 0.016, 0.026)
    pinwheel(k, "u7", "stack", -0.276, 0.462, 0.348, "side", (30, 90, 150, 210, 270, 330), 26, 0.094, 0.166, 0.016, 0.026)
    pinwheel(k, "u8", "stack", 0.276, 0.462, 0.348, "side", (30, 90, 150, 210, 270, 330), 26, 0.094, 0.166, 0.016, 0.026)
    for side, z in (("right", -0.276), ("left", 0.276)):
        k.box("tee-" + side, GRID, "cream", FACE, 0.0, 0.788, z, 0.548, 0.026, 0.030)
    for tag, x in (("rear", -0.518), ("mid", 0.0), ("front", 0.518)):
        k.box("tee-" + tag, GRID, "cream", FACE, x, 0.788, 0.0, 0.030, 0.026, 0.250)
    for tag, bone, x in (("u9", "stack", -0.259), ("d1", HERO, 0.259)):
        k.box(tag + "-face", bone, "cream", FACE, x, 0.786, 0.0, 0.222, 0.022, 0.242)
        k.box(tag + "-tin", bone, "sky", ZINC, x, 0.848, 0.0, 0.212, 0.056, 0.232)
    for i, z in ((2, -0.222), (4, 0.222)):
        k.box("d1-lug-%d" % i, HERO, "cream", ZINC, 0.497, 0.888, z, 0.045, 0.026, 0.032)
    pinwheel(k, "d1", HERO, 0.259, 0.784, 0.0, "down", (30, 90, 150, 210, 270, 330), 26, 0.094, 0.166, 0.016, 0.026)
    cup(k, "u9-flex", "stack", "cream", FLEX, -0.259, [(0.896, 0.138), (0.915, 0.150), (0.945, 0.150), (0.962, 0.138)], [(0.912, 0.084), (0.962, 0.088)], 0.912)
    throat(k, "u9-throat", "stack", -0.259, 0.916, 0.085)
    cup(k, "d1-neck", HERO, "sky", ZINC, 0.259, [(0.896, 0.124), (0.915, 0.134), (0.940, 0.134), (0.956, 0.124)], [(0.912, 0.078), (0.956, 0.082)], 0.912, e=-0.02, f=-0.02)
    throat(k, "d1-throat", HERO, 0.259, 0.916, 0.079)
    cup(k, "duct-piece", "duct-collar", "cream", FLEX, 0.259, [(0.796, 0.144), (0.815, 0.158), (0.880, 0.158), (0.900, 0.144)], [(0.796, 0.137), (0.900, 0.137)], e=-0.01, f=-0.01, p=-0.06)
    gullet(k, "duct-collar", 0.259, 0.818, 0.124)
    k.bend("u9-tongue-b", "stack", "cream", FLEX, [(-0.262, 0.915, -0.115, 0.055), (-0.272, 0.912, -0.215, 0.058), (-0.280, 0.880, -0.290, 0.058), (-0.284, 0.775, -0.320, 0.038)], sagittal=False)
    for tag, z in (("right", -0.222), ("left", 0.222)):
        k.bar("rod-rear-" + tag, "hangers-rear", "ink", ZINC, (0.082, 0.916, z), (0.518, 0.916, z), 0.013)
        k.bar("rod-front-" + tag, "hangers-front", "ink", ZINC, (0.518, 0.916, z), (0.082, 0.916, z), 0.013)
    return (
        text("The pictogram: a fat cocoa frame with a four-pane net, two cream faces with six-armed black pinwheels, two blue tins with black mouths on top, one cream duct tongue over the edge, one cherry foot.", "Das Piktogramm: ein dicker kakaobrauner Rahmen mit einem Netz aus vier Feldern, zwei cremeweiße Gesichter mit sechsarmigen schwarzen Windrädern, obenauf zwei blaue Kästen mit schwarzen Mäulern, eine cremeweiße Schlauchzunge über dem Rand, ein kirschroter Fuß."),
        text("Six blades per wheel, 32 to 52 mm wide, without button; one upright wire of 46 mm between the wheels and one bar below them; posts and rim 72 mm, mid rail 64 mm, tees 60 mm, rods 26 mm, duct 300 mm wide with one tongue of 116 mm. Pen 0.045 (0.1125 mm contour).", "Sechs Lamellen je Rad, 32 bis 52 mm breit, ohne Knopf; ein senkrechter Draht von 46 mm zwischen den Rädern und ein Stab darunter; Pfosten und Rand 72 mm, Mittelriegel 64 mm, Schienen 60 mm, Stangen 26 mm, Schlauch 300 mm breit mit einer Zunge von 116 mm. Stift 0,045 (0,1125 mm Kontur)."),
        text("The two middle rows are one cream slab per side, two tins back to back are one block. Traces of use: the missing blade of the left wheel, the cut duct, one rusted foot.", "Die zwei mittleren Reihen sind je Seite eine cremeweiße Platte, zwei Kästen Rücken an Rücken ein Block. Gebrauchsspuren: die fehlende Lamelle des linken Rads, der abgeschnittene Schlauch, ein verrosteter Fuß."),
        text("Most mesh wires, buttons, sign plate, rear lugs, rust blooms, bent wire, wipe marks, dust smudges.", "Die meisten Gitterdrähte, Knöpfe, Schildblech, hintere Laschen, Rostblüten, verbogener Draht, Wischspuren, Staubwülste."),
    )


def confetti(k):
    k.pen = 0.04
    for end, x in (("rear", -0.500), ("front", 0.500)):
        k.box("foot-%s-right" % end, "crate", "cherry" if end == "front" else "shade", ZINC, x, 0.070, 0.0, 0.110, 0.070, 0.400)
        for side, z in (("right", -0.3525), ("left", 0.3525)):
            k.box("post-%s-%s" % (end, side), "crate", "shade", ZINC, math.copysign(0.555, x), 0.530, z, 0.065, 0.400, 0.065)
        k.box("rim-" + end, "crate", "shade", ZINC, math.copysign(0.555, x), 0.915, 0.0, 0.065, 0.055, 0.300)
    for side, z in (("right", -0.3525), ("left", 0.3525)):
        k.box("base-" + side, "crate", "shade", ZINC, 0.0, 0.160, z, 0.560, 0.060, 0.065)
        k.box("rim-" + side, "crate", "shade", ZINC, 0.0, 0.915, z, 0.620, 0.055, 0.065)
        k.bar("wire-%s-up-4" % side, "mesh", "shade", ZINC, (0.0, 0.180, z * 1.02), (0.0, 0.880, z * 1.02), 0.038)
    k.box("u1-face", "stack", "cream", FACE, 0.0, 0.455, -0.243, 0.495, 0.250, 0.052)
    k.box("u7-face", "stack", "cream", FACE, 0.0, 0.455, 0.243, 0.495, 0.250, 0.052)
    k.box("u3-tin", "stack", "sky", ZINC, 0.0, 0.450, 0.0, 0.485, 0.240, 0.195)
    for tag, x, z in (("u1", -0.262, -0.297), ("u2", 0.262, -0.297), ("u7", -0.262, 0.297), ("u8", 0.262, 0.297)):
        k.bead(tag + "-blade-ring", "stack", "ink", BLADE, (x, 0.462, z), (0.155, 0.155, 0.012), near={"f": -1.5})
        k.bead(tag + "-cap", "stack", "cream", FACE, (x, 0.462, z * 1.035), (0.084, 0.084, 0.012), near={"f": -1.5})
    for side, z in (("right", -0.195), ("left", 0.195)):
        k.box("tee-" + side, GRID, "cream", FACE, 0.0, 0.792, z, 0.468, 0.030, 0.042)
        k.near["tee-" + side].update(e=-0.5, f=-0.6)
    for tag, x in (("rear", -0.426), ("mid", 0.0), ("front", 0.426)):
        k.box("tee-" + tag, GRID, "cream", FACE, x, 0.792, 0.0, 0.042, 0.030, 0.160)
        k.near["tee-" + tag].update(e=-0.5, f=-0.6)
    for tag, bone, x in (("u9", "stack", -0.258), ("d1", HERO, 0.258)):
        k.box(tag + "-tin", bone, "sky", ZINC, x, 0.850, 0.0, 0.214, 0.075, 0.245)
    k.bead("d1-blade-ring", HERO, "ink", BLADE, (0.258, 0.776, 0.0), (0.155, 0.012, 0.155), near={"e": -0.4, "f": -0.4})
    k.bead("d1-cap", HERO, "cream", FACE, (0.258, 0.766, 0.0), (0.084, 0.010, 0.084), near={"e": -0.5, "f": -0.5})
    throat(k, "d1-throat", HERO, 0.258, 0.932, 0.090)
    cup(k, "duct-piece", "duct-collar", "cream", FLEX, 0.258, [(0.785, 0.120), (0.800, 0.135), (0.890, 0.135), (0.905, 0.120)], [(0.785, 0.080), (0.905, 0.080)], e=-0.01, f=-0.01, p=-0.06)
    gullet(k, "duct-collar", 0.258, 0.805, 0.074)
    k.bend("u9-tongue-b", "stack", "cream", FLEX, [(-0.258, 0.895, 0.060, 0.070), (-0.258, 0.895, -0.150, 0.075), (-0.258, 0.870, -0.245, 0.072), (-0.258, 0.790, -0.300, 0.050)], sagittal=False)
    for tag, z in (("right", -0.170), ("left", 0.170)):
        k.rope("rod-rear-" + tag, "hangers-rear", "ink", ZINC, (0.078, 0.880, z), (0.500, 0.880, z), 0.022, near={"e": -0.4, "f": -0.4, "p": -0.2})
        k.rope("rod-front-" + tag, "hangers-front", "ink", ZINC, (0.540, 0.880, z), (0.100, 0.880, z), 0.022, near={"e": -0.4, "f": -0.4, "p": -0.2})
    return (
        text("The confetti: a fat cocoa frame on one brown and one cherry skid, two black rings on cream looking out like eyes, two blue cushions on top, one with a black mouth and one with a cream tongue.", "Das Konfetti: ein dicker kakaobrauner Rahmen auf einer braunen und einer kirschroten Kufe, zwei schwarze Ringe auf Creme schauen wie Augen heraus, obenauf zwei blaue Kissen, eines mit schwarzem Maul und eines mit cremeweißer Zunge."),
        text("Posts and rim 130 mm instead of 40 mm, one mesh wire of 76 mm per long side, blade rings 310 mm with a cream middle of 168 mm, duct tongue 150 mm wide, tees 84 mm, rods 44 mm. Pen 0.04 (0.1 mm contour).", "Pfosten und Rand 130 mm statt 40 mm, ein Gitterdraht von 76 mm je Langseite, Lamellenringe 310 mm mit cremeweißer Mitte von 168 mm, Schlauchzunge 150 mm breit, Schienen 84 mm, Stangen 44 mm. Stift 0,04 (0,1 mm Kontur)."),
        text("The eight standing diffusers are two cream plates and one blue block, each wheel is one ring, the feet are two skids. Lifted diffuser, grid piece, four rods and duct piece stay figures of their own. Traces of use: the cut duct and the rusted skid.", "Die acht stehenden Auslässe sind zwei cremeweiße Platten und ein blauer Block, jedes Rad ist ein Ring, die Füße sind zwei Kufen. Herausgehobener Auslass, Rasterstück, vier Stangen und Schlauchstück bleiben eigene Figuren. Gebrauchsspuren: der abgeschnittene Schlauch und die verrostete Kufe."),
        text("Single blades and the missing one, mid rail, floor, necks, end wires, sign plate and every smaller part.", "Einzelne Lamellen und die fehlende, Mittelriegel, Boden, Hälse, Drähte der Stirnseiten, Schildblech und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
