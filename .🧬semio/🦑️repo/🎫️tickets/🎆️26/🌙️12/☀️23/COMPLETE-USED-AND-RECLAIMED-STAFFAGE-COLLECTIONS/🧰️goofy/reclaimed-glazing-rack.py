"""🪟 Goofy reclaimed insulating glass on an A-frame: every number placed by hand (rack in rest-pose metres: ahead, up, left; leaning parts by side, way up the glass from the seat and depth outwards from the realistic rubber face; loose unit and timber frame in the frame of their bone).

Usage: python3 reclaimed-glazing-rack.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-glazing-rack.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-glazing-rack"
GLASS, SEAL, SILICONE, STEEL, RUBBER, STRAP, TIMBER, BLOCK = "float-glass", "edge-seal", "sealant-remnant", "rack-steel", "epdm-rubber", "strap-polyester", "frame-timber", "setting-block"
SIDE = {"front": 1, "back": -1}


def at(side, u, d, z):
    """🧭 A place on a leaning side in the world: way up the glass, depth outwards, left."""
    s = SIDE[side]
    return 0.55 + s * (0.4112 - 0.0872 * u + 0.9962 * d), 0.1521 + 0.9962 * u + 0.0872 * d, z


def post(k, id, side, d, z, u0, u1, r0, r1):
    """🦵 A leaning post, fatter at the foot."""
    k.bar(id, "rack", "grass", STEEL, at(side, u0, d, z), at(side, u1, d, z), r0, r1)


def pane(k, id, bone, sw, d, u0, u1, half, width, s=0.05):
    """🍞 A slab of glass standing on its edge like a slice of toast: bone, mid depth outwards, foot and head, half thickness and half width."""
    v = {"pack-front": -d, "pack-back": d, "unit": d}[bone]
    k.own(id, bone, sw, GLASS, [(u0, v, half * 0.92, width * 0.955), (u0 + s * 0.35, v, half, width * 0.987), (u0 + s, v, half, width), (u1 - s, v, half, width), (u1 - s * 0.35, v, half, width * 0.987), (u1, v, half * 0.92, width * 0.955)], exponent=7)


def band(k, id, side, u, h, d, half, z, width):
    """🎀 A flat run of a strap: height up the glass and half height, mid depth and half depth, middle and half width across."""
    v = -SIDE[side] * d
    k.own(id, "strap-" + side, "sunflower", STRAP, [(u - h, v, half * 0.95, width * 0.95), (u - h * 0.7, v, half, width), (u + h * 0.7, v, half, width), (u + h, v, half * 0.95, width * 0.95)], w=z, exponent=7)


def timber(k, id, u0, u1, z, depth, width, s=0.02):
    """🪵 A member of the lying timber frame standing on y = 0: from and to along the frame, middle across, depth and half width."""
    h = depth / 2
    k.own(id, "frame", "sunflower", TIMBER, [(u0, h, h * 0.95, width * 0.97), (u0 + s, h, h, width), (u1 - s, h, h, width), (u1, h, h * 0.95, width * 0.97)], w=z, exponent=7)


def loaf(k, id, sw, z, x0, x1, up, ry, rz, s=0.04):
    """🥖 A runner lying ahead: ends, height of the middle, half height and half width."""
    k.egg(id, "rack", sw, STEEL, "x", [(x0, up, ry * 0.9, rz * 0.9), (x0 + s, up, ry, rz), (x1 - s, up, ry, rz), (x1, up, ry * 0.9, rz * 0.9)], exponent=7, cz=z)


def order(k):
    """🎨 Paints the leaning layers by their depth instead of by their height: outer glass over inner glass, marks over the loose unit."""
    for solid in k.solids:
        id, bone = solid["id"], solid["bone"]
        if bone not in ("pack-front", "pack-back", "strap-front", "strap-back", "unit"):
            continue
        s = -1 if bone.endswith("back") else 1
        x, y, _ = k.centre[id]
        depth = (s * (x - 0.55) - 0.4112) * 0.9962 + (y - 0.1521) * 0.0872
        lift = k.near[id]
        k.near[id] = {"f": (0.95 if s > 0 else 0.2) + s * 0.3 * depth - x + lift.get("f", 0.0), "p": 2.0 + depth - y + lift.get("p", 0.0)}


OVER = {"f": 0.004, "p": 0.02}


def character(k):
    k.pen = 0.10
    for tag, z in (("right", -0.605), ("left", 0.605)):
        loaf(k, "runner-" + tag, "grass", z, 0.0, 1.100, 0.042, 0.042, 0.033)
        post(k, "post-front-" + tag, "front", -0.090, z, -0.045, 1.790, 0.042, 0.033)
        post(k, "post-back-" + tag, "back", -0.090, z, -0.045, 1.790, 0.042, 0.033)
        k.bar("pad-front-" + tag, "rack", "ink", RUBBER, at("front", 0.04, -0.050, z), at("front", 1.780, -0.050, z), 0.011)
        k.bar("pad-back-" + tag, "rack", "ink", RUBBER, at("back", 0.04, -0.050, z), at("back", 1.780, -0.050, z), 0.011)
        k.bar("mid-tie-" + tag, "rack", "grass", STEEL, (0.309, 1.066, z), (0.791, 1.066, z), 0.028)
        k.bar("head-tie-" + tag, "rack", "grass", STEEL, (0.384, 1.905, z), (0.716, 1.905, z), 0.031)
    k.bar("base-tube", "rack", "grass", STEEL, (0.550, 0.036, -0.600), (0.550, 0.036, 0.600), 0.036)
    k.bar("top-tube", "rack", "grass", STEEL, (0.550, 1.905, -0.600), (0.550, 1.905, 0.600), 0.034)
    for side in SIDE:
        k.bar("rail-low-" + side, "rack", "grass", STEEL, at(side, 0.500, -0.072, -0.580), at(side, 0.500, -0.072, 0.580), 0.026)
        k.bar("rail-high-" + side, "rack", "grass", STEEL, at(side, 1.500, -0.072, -0.580), at(side, 1.500, -0.072, 0.580), 0.026)
    k.box("seat-front", "rack", "grass", STEEL, 1.000, 0.108, 0.0, 0.108, 0.028, 0.630)
    k.box("seat-back", "rack", "grass", STEEL, 0.110, 0.108, 0.0, 0.108, 0.028, 0.630)
    k.bar("liquorice-front-1", "rack", "ink", RUBBER, (0.955, 0.139, -0.590), (0.955, 0.139, 0.590), 0.012)
    k.bar("liquorice-front-2", "rack", "ink", RUBBER, (1.077, 0.148, -0.590), (1.077, 0.148, 0.590), 0.013)
    k.bar("liquorice-back-1", "rack", "ink", RUBBER, (0.145, 0.139, -0.590), (0.145, 0.139, 0.590), 0.012)
    k.bar("liquorice-back-2", "rack", "ink", RUBBER, (0.035, 0.148, -0.590), (0.035, 0.148, 0.590), 0.012)
    pane(k, "front-unit-1", "pack-front", "sky", -0.0235, 0.004, 1.975, 0.0165, 0.590)
    pane(k, "front-unit-2", "pack-front", "cream", 0.0095, 0.002, 1.940, 0.0165, 0.598)
    pane(k, "front-unit-3", "pack-front", "shade", 0.0425, 0.004, 1.985, 0.0165, 0.592)
    pane(k, "front-unit-4", "pack-front", "sky", 0.0755, 0.002, 1.952, 0.0165, 0.600)
    pane(k, "back-unit-1", "pack-back", "sky", -0.0235, 0.004, 1.945, 0.0165, 0.598)
    pane(k, "back-unit-2", "pack-back", "cream", 0.0100, 0.002, 1.985, 0.0165, 0.590)
    pane(k, "back-unit-3", "pack-back", "sky", 0.0435, 0.004, 1.955, 0.0165, 0.600)
    pane(k, "back-unit-4", "pack-back", "cream", 0.0770, 0.002, 1.990, 0.0165, 0.592)
    pane(k, "back-unit-5", "pack-back", "sky", 0.1105, 0.002, 1.965, 0.0165, 0.600)
    for side, out, thick in (("front", 0.1040, 0.012), ("back", 0.1400, 0.013)):
        for tag, u in (("low", 0.750), ("high", 1.450)):
            band(k, f"strap-{side}-{tag}-glass", side, u, 0.030, out, thick, 0.0, 0.650)
            band(k, f"strap-{side}-{tag}-post", side, u, 0.030, -0.137, 0.006, 0.0, 0.650)
            for hand, z in (("right", -0.646), ("left", 0.646)):
                band(k, f"strap-{side}-{tag}-{hand}", side, u, 0.030, (out - 0.137) / 2, (out + 0.137) / 2, z, 0.008)
    pane(k, "unit", "unit", "sky", -0.012, 0.000, 2.000, 0.0220, 0.600, 0.07)
    k.own_rope("spacer-foot", "unit", "ink", SEAL, (0.070, -0.031, -0.530), (0.070, -0.031, 0.530), 0.0075, near=OVER)
    k.own_rope("spacer-head", "unit", "ink", SEAL, (1.930, -0.031, -0.530), (1.930, -0.031, 0.530), 0.0075, near=OVER)
    k.own_rope("spacer-right", "unit", "ink", SEAL, (0.070, -0.031, -0.530), (1.930, -0.031, -0.530), 0.0075, near=OVER)
    k.own_rope("spacer-left", "unit", "ink", SEAL, (0.070, -0.031, 0.530), (1.930, -0.031, 0.530), 0.0075, near=OVER)
    k.own("silicone-edge", "unit", "cream", SILICONE, [(0.330, -0.034, 0.003, 0.007), (0.360, -0.034, 0.008, 0.021), (0.620, -0.034, 0.009, 0.027), (0.860, -0.034, 0.008, 0.017), (1.120, -0.034, 0.009, 0.028), (1.360, -0.034, 0.008, 0.018), (1.530, -0.034, 0.008, 0.025), (1.560, -0.034, 0.003, 0.007)], w=-0.557, near={"f": 0.008, "p": 0.04})
    k.own_bead("silicone-head", "unit", "cream", SILICONE, (1.952, -0.034, -0.190), (0.022, 0.008, 0.290), near={"f": 0.008, "p": 0.04})
    k.own("label-ghost", "unit", "cream", GLASS, [(0.150, -0.034, 0.004, 0.066), (0.162, -0.034, 0.004, 0.072), (0.238, -0.034, 0.004, 0.072), (0.250, -0.034, 0.004, 0.066)], w=-0.380, exponent=7, near=OVER)
    k.own_bead("pad-ring", "unit", "cream", GLASS, (1.060, -0.034, -0.290), (0.082, 0.004, 0.082), near=OVER)
    k.own_bead("pad-ring-middle", "unit", "sky", GLASS, (1.060, -0.036, -0.290), (0.050, 0.004, 0.050), near={"f": 0.008, "p": 0.04})
    k.own_rope("scratch-long", "unit", "ink", GLASS, (1.440, -0.032, 0.060), (1.290, -0.032, 0.330), 0.0065, near=OVER)
    k.own_rope("scratch-short", "unit", "ink", GLASS, (1.330, -0.032, 0.110), (1.260, -0.032, 0.230), 0.0065, near=OVER)
    k.own_bead("dirt-line", "unit", "shade", GLASS, (0.125, -0.034, 0.170), (0.014, 0.004, 0.270), near=OVER)
    timber(k, "frame-sill", 0.000, 0.100, 0.0, 0.068, 0.680)
    timber(k, "frame-head", 2.060, 2.160, 0.0, 0.068, 0.680)
    timber(k, "frame-jamb-right", 0.096, 2.064, -0.626, 0.066, 0.048)
    timber(k, "frame-jamb-left", 0.096, 2.064, 0.626, 0.066, 0.048)
    k.own_bead("end-grain-sill", "frame", "cream", TIMBER, (0.050, 0.034, -0.677), (0.034, 0.022, 0.004))
    k.own_bead("end-grain-head", "frame", "cream", TIMBER, (2.110, 0.034, -0.677), (0.034, 0.022, 0.004))
    for tag, z in (("right", -0.430), ("left", 0.430)):
        k.own("setting-block-" + tag, "frame", "shade", BLOCK, [(0.090, 0.034, 0.016, 0.062), (0.100, 0.034, 0.017, 0.066), (0.114, 0.034, 0.017, 0.066), (0.124, 0.034, 0.016, 0.062)], w=z, exponent=7, near={"f": -5.0})
    loaf(k, "rust-sock-front", "cherry", -0.605, 0.985, 1.102, 0.0455, 0.0455, 0.037, 0.018)
    loaf(k, "rust-sock-back", "cherry", 0.605, -0.001, 0.110, 0.0455, 0.0455, 0.037, 0.018)
    k.bar("rust-mid-tie", "rack", "cherry", STEEL, (0.500, 1.066, -0.605), (0.580, 1.066, -0.605), 0.033)
    k.bar("rust-top-tube", "rack", "cherry", STEEL, (0.550, 1.905, 0.230), (0.550, 1.905, 0.330), 0.039)
    k.bead("rust-seat", "rack", "cherry", STEEL, (1.108, 0.108, -0.330), (0.005, 0.020, 0.080))
    k.bead("chip-seat", "rack", "cream", STEEL, (1.108, 0.110, 0.440), (0.005, 0.017, 0.055))
    k.bead("chip-post-front", "rack", "cream", STEEL, at("front", 1.180, -0.090, -0.641), (0.016, 0.050, 0.005))
    k.bead("chip-post-back", "rack", "cream", STEEL, at("back", 0.420, -0.090, -0.643), (0.018, 0.045, 0.005))
    k.near["seat-front"].update(f=0.02)
    return (
        text("The character: a grass-green A-frame on two fat loaves carries slices of old insulating glass like toast in a rack, five on the back and four on the front, tied with sunny yellow straps; the tenth, a big sky-blue pane with a black spacer line and a cream lump of old silicone, leans loose in front, and its new yellow timber frame lies ready on the ground.", "Die Figur: ein grasgrüner Glasbock auf zwei dicken Broten trägt alte Isolierglasscheiben wie Toast im Ständer, fünf hinten und vier vorn, mit sonnengelben Gurten gebunden; die zehnte, eine große himmelblaue Scheibe mit schwarzer Randverbundlinie und einer cremeweißen Wurst alten Silikons, lehnt lose davor, und ihr neuer gelber Holzrahmen liegt am Boden bereit."),
        text("Strapped units 33 mm thick instead of 24 mm, the loose one 44 mm; the packs grow inwards and the posts step back by 25 mm. Posts are hoses of 84 mm at the foot and 66 mm at the head instead of 50 mm, the spacer line 15 mm instead of 6 mm, silicone up to 56 mm wide instead of 8 mm, straps 60 mm high and up to 26 mm thick instead of 50 and 3 mm, timber members 100 mm instead of 75 mm; heads of the strapped units up to 60 mm uneven. The outer box is the realistic one. Pen 0.10 (0.25 mm contour).", "Verzurrte Scheiben 33 mm statt 24 mm dick, die lose 44 mm; die Pakete wachsen nach innen, die Pfosten rücken um 25 mm zurück. Pfosten sind Schläuche von 84 mm am Fuß und 66 mm am Kopf statt 50 mm, die Randverbundlinie 15 mm statt 6 mm, Silikon bis 56 mm breit statt 8 mm, Gurte 60 mm hoch und bis 26 mm dick statt 50 und 3 mm, Rahmenhölzer 100 mm statt 75 mm; die Köpfe der verzurrten Scheiben sind bis 60 mm ungleich hoch. Der Außenkasten ist der realistische. Stift 0,10 (0,25 mm Kontur)."),
        text("Each unit is one slab; sky slices outside and sky, cream and one cocoa slab in turn between them keep every slice countable, cream standing for the foam sheet still on the pane. The rubber is four black hoses on the posts and two liquorice sticks on each seat. Traces of use: silicone along the right edge and the head, cream label ghost, ring of a suction pad, two black scratches and a cocoa dirt line on the loose unit; cherry rust socks on two runner ends, a tie and the top tube, a rust bloom and a paint chip on the seat, two chips on the posts.", "Jede Scheibe ist eine Platte; außen stehen himmelblaue Scheiben, dazwischen wechseln Himmelblau, Creme und eine kakaobraune Platte, damit jede zählbar bleibt, Creme steht für die Schaumlage, die noch an der Scheibe hängt. Der Gummi sind vier schwarze Schläuche an den Pfosten und zwei Lakritzstangen auf jeder Auflage. Gebrauchsspuren: Silikon an der rechten Kante und am Kopf, cremeweißer Etikettenschatten, Ring eines Saugnapfs, zwei schwarze Kratzer und eine kakaobraune Schmutzlinie an der losen Scheibe; kirschrote Rostsocken an zwei Kufenenden, einem Riegel und dem Kopfrohr, eine Rostblüte und ein Lackabplatzer an der Auflage, zwei Abplatzer an den Pfosten."),
        text("Air cavity and single panes, stop and glazing bead of the frame, rubber on the rails, ratchets and hooks of the straps, wall thickness of the tubes.", "Scheibenzwischenraum und Einzelscheiben, Anschlag und Glasleiste des Rahmens, Gummi an den Riegeln, Ratschen und Haken der Gurte, Wanddicke der Rohre."),
    )


def toy(k):
    k.pen = 0.07
    for tag, z in (("right", -0.603), ("left", 0.603)):
        loaf(k, "runner-" + tag, "grass", z, 0.0, 1.100, 0.044, 0.044, 0.037)
        post(k, "post-front-" + tag, "front", -0.088, z, -0.040, 1.780, 0.045, 0.037)
        post(k, "post-back-" + tag, "back", -0.088, z, -0.040, 1.780, 0.045, 0.037)
        k.bar("mid-tie-" + tag, "rack", "grass", STEEL, (0.309, 1.066, z), (0.791, 1.066, z), 0.032)
        k.bar("head-tie-" + tag, "rack", "grass", STEEL, (0.384, 1.895, z), (0.716, 1.895, z), 0.036)
    k.bar("base-tube", "rack", "grass", STEEL, (0.550, 0.040, -0.590), (0.550, 0.040, 0.590), 0.040)
    k.bar("top-tube", "rack", "grass", STEEL, (0.550, 1.895, -0.590), (0.550, 1.895, 0.590), 0.040)
    k.box("seat-front", "rack", "grass", STEEL, 1.000, 0.108, 0.0, 0.108, 0.032, 0.632)
    k.box("seat-back", "rack", "grass", STEEL, 0.110, 0.108, 0.0, 0.108, 0.032, 0.632)
    k.bar("liquorice-front", "rack", "ink", RUBBER, (1.020, 0.143, -0.585), (1.020, 0.143, 0.585), 0.014)
    k.bar("liquorice-back", "rack", "ink", RUBBER, (0.080, 0.143, -0.585), (0.080, 0.143, 0.585), 0.014)
    pane(k, "front-unit-1", "pack-front", "sky", -0.018, 0.004, 1.980, 0.022, 0.592)
    pane(k, "front-unit-2", "pack-front", "shade", 0.026, 0.002, 1.935, 0.022, 0.600)
    pane(k, "front-unit-3", "pack-front", "sky", 0.070, 0.002, 1.965, 0.022, 0.596)
    pane(k, "back-unit-1", "pack-back", "sky", -0.019, 0.004, 1.940, 0.021, 0.600)
    pane(k, "back-unit-2", "pack-back", "cream", 0.023, 0.002, 1.985, 0.021, 0.592)
    pane(k, "back-unit-3", "pack-back", "shade", 0.065, 0.004, 1.945, 0.021, 0.600)
    pane(k, "back-unit-4", "pack-back", "sky", 0.107, 0.002, 1.980, 0.021, 0.596)
    for side, out, thick in (("front", 0.1060, 0.015), ("back", 0.1440, 0.017)):
        for tag, u in (("low", 0.750), ("high", 1.450)):
            band(k, f"strap-{side}-{tag}-glass", side, u, 0.038, out, thick, 0.0, 0.655)
            for hand, z in (("right", -0.650), ("left", 0.650)):
                band(k, f"strap-{side}-{tag}-{hand}", side, u, 0.038, (out - 0.138) / 2, (out + 0.138) / 2, z, 0.010)
    pane(k, "unit", "unit", "sky", -0.012, 0.000, 2.000, 0.0240, 0.600, 0.08)
    k.own_rope("spacer-foot", "unit", "ink", SEAL, (0.075, -0.031, -0.520), (0.075, -0.031, 0.520), 0.010, near=OVER)
    k.own_rope("spacer-head", "unit", "ink", SEAL, (1.925, -0.031, -0.520), (1.925, -0.031, 0.520), 0.010, near=OVER)
    k.own_rope("spacer-right", "unit", "ink", SEAL, (0.075, -0.031, -0.520), (1.925, -0.031, -0.520), 0.010, near=OVER)
    k.own_rope("spacer-left", "unit", "ink", SEAL, (0.075, -0.031, 0.520), (1.925, -0.031, 0.520), 0.010, near=OVER)
    k.own("silicone-edge", "unit", "cream", SILICONE, [(0.330, -0.036, 0.004, 0.010), (0.370, -0.036, 0.010, 0.030), (0.760, -0.036, 0.010, 0.036), (1.140, -0.036, 0.010, 0.025), (1.510, -0.036, 0.010, 0.035), (1.560, -0.036, 0.004, 0.010)], w=-0.550, near={"f": 0.008, "p": 0.04})
    k.own("label-ghost", "unit", "cream", GLASS, [(0.160, -0.036, 0.004, 0.080), (0.176, -0.036, 0.004, 0.088), (0.264, -0.036, 0.004, 0.088), (0.280, -0.036, 0.004, 0.080)], w=-0.350, exponent=7, near={"f": 0.004, "p": -0.5})
    k.own_rope("scratch", "unit", "ink", GLASS, (1.440, -0.032, 0.060), (1.270, -0.032, 0.330), 0.010, near=OVER)
    timber(k, "frame-sill", 0.000, 0.104, 0.0, 0.070, 0.680)
    timber(k, "frame-head", 2.056, 2.160, 0.0, 0.070, 0.680)
    timber(k, "frame-jamb-right", 0.100, 2.060, -0.624, 0.068, 0.050)
    timber(k, "frame-jamb-left", 0.100, 2.060, 0.624, 0.068, 0.050)
    loaf(k, "rust-sock-front", "cherry", -0.603, 0.965, 1.103, 0.0475, 0.0475, 0.041, 0.020)
    k.bar("rust-top-tube", "rack", "cherry", STEEL, (0.550, 1.895, 0.210), (0.550, 1.895, 0.340), 0.046)
    k.bead("rust-seat", "rack", "cherry", STEEL, (1.108, 0.110, -0.320), (0.006, 0.024, 0.100))
    k.bead("chip-post-front", "rack", "cream", STEEL, at("front", 1.130, -0.088, -0.643), (0.020, 0.062, 0.006))
    k.near["seat-front"].update(f=0.02)
    return (
        text("The toy: a green toast rack with three slices in front and four behind, two yellow straps a side, the big blue pane with its black line leaning loose and the yellow frame lying on the ground.", "Das Spielzeug: ein grüner Toastständer mit drei Scheiben vorn und vier hinten, zwei gelbe Gurte je Seite, die große blaue Scheibe mit ihrer schwarzen Linie lose angelehnt und der gelbe Rahmen am Boden."),
        text("Slices 42 to 44 mm thick, the loose unit 48 mm, posts hoses of 90 to 74 mm, ties 64 to 72 mm, straps 76 mm high, spacer line 20 mm, silicone up to 72 mm, timber members 104 mm. Pen 0.07 (0.18 mm contour).", "Scheiben 42 bis 44 mm dick, die lose 48 mm, Pfosten Schläuche von 90 bis 74 mm, Riegel 64 bis 72 mm, Gurte 76 mm hoch, Randverbundlinie 20 mm, Silikon bis 72 mm, Rahmenhölzer 104 mm. Stift 0,07 (0,18 mm Kontur)."),
        text("Seven strapped slices stand for nine; one liquorice stick per seat; each strap is one run over the glass and two over the sides. Traces of use: silicone along the right edge, label ghost, one scratch, rust sock on a runner end and on the top tube, rust bloom on the seat, one paint chip on a post.", "Sieben verzurrte Scheiben stehen für neun; eine Lakritzstange je Auflage; jeder Gurt ist eine Bahn über dem Glas und zwei an den Seiten. Gebrauchsspuren: Silikon an der rechten Kante, Etikettenschatten, ein Kratzer, Rostsocke an einem Kufenende und am Kopfrohr, Rostblüte an der Auflage, ein Lackabplatzer an einem Pfosten."),
        text("Rails and rubber of the posts, strap runs behind the posts, silicone at the head, suction ring, dirt line, setting blocks, end grain.", "Riegel und Gummi der Pfosten, Gurtbahnen hinter den Pfosten, Silikon am Kopf, Saugnapfring, Schmutzlinie, Klötze, Hirnholz."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, z in (("right", -0.600), ("left", 0.600)):
        loaf(k, "runner-" + tag, "grass", z, 0.0, 1.100, 0.048, 0.048, 0.043)
        post(k, "post-front-" + tag, "front", -0.090, z, -0.030, 1.770, 0.049, 0.043)
        post(k, "post-back-" + tag, "back", -0.090, z, -0.030, 1.770, 0.049, 0.043)
        k.bar("head-tie-" + tag, "rack", "grass", STEEL, (0.390, 1.885, z), (0.710, 1.885, z), 0.043)
    k.bar("base-tube", "rack", "grass", STEEL, (0.550, 0.047, -0.580), (0.550, 0.047, 0.580), 0.047)
    k.bar("top-tube", "rack", "grass", STEEL, (0.550, 1.885, -0.580), (0.550, 1.885, 0.580), 0.047)
    k.box("seat-front", "rack", "grass", STEEL, 1.000, 0.110, 0.0, 0.106, 0.040, 0.634)
    k.box("seat-back", "rack", "grass", STEEL, 0.108, 0.110, 0.0, 0.106, 0.040, 0.634)
    pane(k, "front-unit-1", "pack-front", "sky", -0.009, 0.002, 1.930, 0.032, 0.592, 0.07)
    pane(k, "front-unit-2", "pack-front", "sky", 0.055, 0.002, 1.975, 0.032, 0.600, 0.07)
    pane(k, "back-unit-1", "pack-back", "sky", -0.013, 0.002, 1.985, 0.028, 0.600, 0.07)
    pane(k, "back-unit-2", "pack-back", "cream", 0.043, 0.002, 1.930, 0.028, 0.592, 0.07)
    pane(k, "back-unit-3", "pack-back", "sky", 0.099, 0.002, 1.975, 0.028, 0.600, 0.07)
    for side, out, thick in (("front", 0.0930, 0.012), ("back", 0.1480, 0.023)):
        band(k, f"strap-{side}-glass", side, 1.180, 0.058, out, thick, 0.0, 0.662)
        for hand, z in (("right", -0.655), ("left", 0.655)):
            band(k, f"strap-{side}-{hand}", side, 1.180, 0.058, (out - 0.146) / 2, (out + 0.146) / 2, z, 0.012)
    pane(k, "unit", "unit", "sky", -0.012, 0.000, 2.000, 0.0280, 0.600, 0.10)
    k.own_bead("silicone-edge", "unit", "cream", SILICONE, (0.960, -0.040, -0.505), (0.620, 0.007, 0.042), near=OVER)
    k.own("label-ghost", "unit", "cream", GLASS, [(0.150, -0.040, 0.005, 0.100), (0.172, -0.040, 0.005, 0.110), (0.288, -0.040, 0.005, 0.110), (0.310, -0.040, 0.005, 0.100)], w=-0.300, exponent=7, near={"f": 0.004, "p": -0.5})
    timber(k, "frame-sill", 0.000, 0.110, 0.0, 0.076, 0.680)
    timber(k, "frame-head", 2.050, 2.160, 0.0, 0.076, 0.680)
    timber(k, "frame-jamb-right", 0.106, 2.054, -0.620, 0.074, 0.054)
    timber(k, "frame-jamb-left", 0.106, 2.054, 0.620, 0.074, 0.054)
    loaf(k, "rust-sock-front", "cherry", -0.600, 0.930, 1.104, 0.0515, 0.0515, 0.047, 0.024)
    k.bar("rust-top-tube", "rack", "cherry", STEEL, (0.550, 1.885, 0.180), (0.550, 1.885, 0.340), 0.054)
    k.near["seat-front"].update(f=0.02)
    return (
        text("The pictogram: a green A with an open middle, fat glass slices on both sides under one yellow band each, a blue pane leaning loose and a yellow frame on the ground.", "Das Piktogramm: ein grünes A mit offener Mitte, dicke Glasscheiben auf beiden Seiten unter je einem gelben Band, eine lose angelehnte blaue Scheibe und ein gelber Rahmen am Boden."),
        text("Slices 56 to 64 mm, the loose unit 56 mm, posts hoses of 98 to 86 mm, tubes 94 mm, one strap a side of 116 mm half way between the real two, silicone 84 mm wide, timber members 110 mm. Pen 0.05 (0.13 mm contour).", "Scheiben 56 bis 64 mm, die lose 56 mm, Pfosten Schläuche von 98 bis 86 mm, Rohre 94 mm, ein Gurt von 116 mm je Seite zwischen den beiden wirklichen, Silikon 84 mm breit, Rahmenhölzer 110 mm. Stift 0,05 (0,13 mm Kontur)."),
        text("Two slices in front and three behind stand for nine. Traces of use: the flat cream silicone bean on the right edge, the label ghost, one rust sock on a runner end and one on the top tube.", "Zwei Scheiben vorn und drei hinten stehen für neun. Gebrauchsspuren: die flache cremeweiße Silikonbohne an der rechten Kante, der Etikettenschatten, eine Rostsocke an einem Kufenende und eine am Kopfrohr."),
        text("Mid ties, rails, all rubber, the spacer line, the second strap of each side, scratch, paint chips and the bloom on the seat.", "Mittelriegel, Querriegel, aller Gummi, die Randverbundlinie, der zweite Gurt jeder Seite, Kratzer, Lackabplatzer und die Rostblüte an der Auflage."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, z in (("right", -0.595), ("left", 0.595)):
        loaf(k, "runner-" + tag, "grass", z, 0.0, 1.095, 0.055, 0.055, 0.055)
        post(k, "post-front-" + tag, "front", -0.128, z, 0.000, 1.740, 0.058, 0.052)
        post(k, "post-back-" + tag, "back", -0.128, z, 0.000, 1.740, 0.058, 0.052)
        k.bar("head-tie-" + tag, "rack", "grass", STEEL, (0.425, 1.860, z), (0.675, 1.860, z), 0.054)
    k.bar("base-tube", "rack", "grass", STEEL, (0.550, 0.055, -0.560), (0.550, 0.055, 0.560), 0.055)
    k.box("seat-front", "rack", "grass", STEEL, 0.985, 0.105, 0.0, 0.112, 0.045, 0.640)
    k.box("seat-back", "rack", "grass", STEEL, 0.115, 0.105, 0.0, 0.112, 0.045, 0.640)
    pane(k, "front-pack", "pack-front", "sky", -0.012, 0.002, 1.960, 0.066, 0.600, 0.10)
    pane(k, "back-pack", "pack-back", "sky", 0.030, 0.002, 1.980, 0.098, 0.600, 0.10)
    for side, out in (("front", 0.058), ("back", 0.128)):
        for hand, z in (("right", -0.664), ("left", 0.664)):
            band(k, f"strap-{side}-{hand}", side, 1.150, 0.075, (out - 0.184) / 2, (out + 0.184) / 2, z, 0.016)
    pane(k, "unit", "unit", "sky", 0.000, 0.000, 2.000, 0.0460, 0.600, 0.12)
    k.own_bead("silicone-edge", "unit", "cream", SILICONE, (0.980, -0.046, -0.440), (0.560, 0.010, 0.080), near={"f": 0.004, "p": -0.5})
    timber(k, "frame-sill", 0.000, 0.130, 0.0, 0.100, 0.682)
    timber(k, "frame-head", 2.030, 2.160, 0.0, 0.100, 0.682)
    timber(k, "frame-jamb-right", 0.124, 2.036, -0.618, 0.098, 0.064)
    timber(k, "frame-jamb-left", 0.124, 2.036, 0.618, 0.098, 0.064)
    loaf(k, "rust-sock-front", "cherry", -0.595, 0.880, 1.098, 0.0585, 0.0585, 0.059, 0.030)
    k.near["seat-front"].update(f=0.02)
    return (
        text("The confetti: a green A with a blue glass flank behind and one in front, a blue pane with a cream bean leaning on it and a yellow frame lying beside it.", "Das Konfetti: ein grünes A mit je einer blauen Glasflanke hinten und vorn, daran eine blaue Scheibe mit cremeweißer Bohne und ein gelber Rahmen daneben."),
        text("Packs 132 and 196 mm thick instead of 102 and 128 mm, the loose unit 92 mm instead of 24 mm, posts, ties and base tube hoses of 104 to 116 mm, one strap of 150 mm a side, timber members 130 mm wide and 100 mm deep. Pen 0.04 (0.10 mm contour, the thinnest that prints).", "Pakete 132 und 196 mm statt 102 und 128 mm dick, die lose Scheibe 92 mm statt 24 mm, Pfosten, Riegel und Fußrohr Schläuche von 104 bis 116 mm, ein Gurt von 150 mm je Seite, Rahmenhölzer 130 mm breit und 100 mm tief. Stift 0,04 (0,10 mm Kontur, die dünnste druckbare)."),
        text("Each pack is one mass; each strap shows only at the two sides. Traces of use: the cream silicone bean on the loose unit and one rust sock on a runner end.", "Jedes Paket ist eine Masse; jeder Gurt zeigt sich nur an den beiden Seiten. Gebrauchsspuren: die cremeweiße Silikonbohne an der losen Scheibe und eine Rostsocke an einem Kufenende."),
        text("Top tube, single slices, strap runs over the glass, label ghost.", "Kopfrohr, einzelne Scheiben, Gurtbahnen über dem Glas, Etikettenschatten."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    order(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
