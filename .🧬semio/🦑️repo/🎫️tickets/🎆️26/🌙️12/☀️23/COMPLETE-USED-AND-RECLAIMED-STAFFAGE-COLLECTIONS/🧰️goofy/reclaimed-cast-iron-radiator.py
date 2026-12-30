"""♨️ Goofy reclaimed cast-iron radiator: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 reclaimed-cast-iron-radiator.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-cast-iron-radiator.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-cast-iron-radiator"
IRON, BRASS, PIPE, PINE, WEB, RATCHET = "cast-iron", "brass", "pipe-steel", "softwood", "polyester", "ratchet-steel"


def loaf(k, id, sw, x, y, rx, ry, rz, crown):
    """🍞 A header lying across the radiator: a loaf with rounded crowns and drawn-in heels, painted before its columns."""
    k.egg(id, "radiator", sw, IRON, "z", [(-rz, x, rx * 0.72, ry * 0.78), (-rz * 0.84, x, rx, ry), (rz * 0.84, x, rx, ry), (rz, x, rx * 0.72, ry * 0.78)], exponent=crown, cz=y)
    k.near[id].update(e=0.1, f=0.01)


def board(k, id, bone, sw, x0, x1, y0, y1, z0, z1):
    """🪵 A soap-bar board or block by its ranges ahead, up and left."""
    k.box(id, bone, sw, PINE, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (y1 - y0) / 2, (z1 - z0) / 2)


def sling(k, x, half, near, far, low, top, order=0.1):
    """🎗️ The six bands of the strap, each flat on its own hinged bone: `near`, `far`, `low` and `top` are (inner, outer) faces."""
    middle, reach = (low[1] + top[1]) / 2, (top[1] - low[1]) / 2
    a, b = near[1] / 2, far[1] / 2
    k.box("strap-near", "strap", "sky", WEB, x, middle, (near[0] + near[1]) / 2, half, reach, (near[0] - near[1]) / 2)
    k.box("strap-far", "strap-far", "sky", WEB, x, middle, (far[0] + far[1]) / 2, half, reach, (far[1] - far[0]) / 2)
    k.box("strap-top-a", "strap-top-a", "sky", WEB, x, (top[0] + top[1]) / 2, a, half, (top[1] - top[0]) / 2, -a)
    k.box("strap-top-b", "strap-top-b", "sky", WEB, x, (top[0] + top[1]) / 2, b, half, (top[1] - top[0]) / 2, b)
    k.box("strap-bottom-a", "strap-bottom-a", "sky", WEB, x, (low[0] + low[1]) / 2, a, half, (low[0] - low[1]) / 2, -a)
    k.box("strap-bottom-b", "strap-bottom-b", "sky", WEB, x, (low[0] + low[1]) / 2, b, half, (low[0] - low[1]) / 2, b)
    k.near["strap-near"].update(e=order, p=0.05)
    k.near["strap-bottom-a"].update(p=0.3)
    k.near["strap-bottom-b"].update(p=0.3)


def paw(k, id, x, z, rows):
    """🐾 A waisted cast foot: rows of (up, half width ahead, half width left)."""
    k.egg(id, "radiator", "cream", IRON, "y", [(y, x, rx, rz) for y, rx, rz in rows], exponent=3, cz=z)


def bone(k, id, sw, x, rows):
    """🦴 A whole section as one flat bone, fat at both headers: rows of (up, half width ahead, half depth)."""
    k.egg(id, "radiator", sw, IRON, "y", [(y, x, rx, rz) for y, rx, rz in rows], exponent=5)
    k.near[id].update(e=0.05)


def character(k):
    k.pen = 0.07
    for i, z0, z1 in ((0, -0.400, -0.300), (1, -0.0725, 0.0725), (2, 0.300, 0.400)):
        board(k, f"bottom-board-{i}", "pallet", "sunflower", 0.0, 1.2, 0.0, 0.024, z0, z1)
        for j, x0, x1 in ((0, 0.004, 0.145), (1, 0.5275, 0.6725), (2, 1.055, 1.196)):
            board(k, f"block-{j}{i}", "pallet", "shade", x0, x1, 0.022, 0.102, z0 + 0.004, z1 - 0.004)
    for j, x0, x1 in ((0, 0.002, 0.145), (1, 0.5275, 0.6725), (2, 1.055, 1.198)):
        board(k, f"cross-board-{j}", "pallet", "shade", x0, x1, 0.099, 0.123, -0.396, 0.396)
    for i, z0, z1 in ((0, -0.400, -0.255), (1, -0.214, -0.114), (2, -0.0725, 0.0725), (3, 0.114, 0.214), (4, 0.255, 0.400)):
        board(k, f"deck-board-{i}", "pallet", "sunflower", 0.0, 1.2, 0.120, 0.144, z0, z1)
    k.egg("sill", "sill", "cherry", PINE, "x", [(0.000, 0.160, 0.013, 0.118), (0.025, 0.160, 0.016, 0.125), (1.175, 0.160, 0.016, 0.125), (1.200, 0.160, 0.013, 0.118)], exponent=5, cz=0.255)
    k.near["sill"].update(p=1.5)
    k.bead("sill-knot", "sill", "shade", PINE, (0.880, 0.1755, 0.285), (0.050, 0.004, 0.024))
    k.near["sill-knot"].update(p=1.6)
    k.bar("hub-top", "radiator", "shade", IRON, (0.192, 0.990, 0.0), (1.005, 0.990, 0.0), 0.034)
    k.bar("hub-bottom", "radiator", "shade", IRON, (0.192, 0.299, 0.0), (1.005, 0.299, 0.0), 0.034)
    k.near["hub-top"].update(p=-0.2)
    for i in range(15):
        x = 0.180 + 0.060 * i
        new = i == 9
        sw = "grass" if new else "cream"
        for side, z in (("near", -0.058), ("far", 0.058)) + ((("middle", 0.0),) if i in (0, 14) else ()):
            k.egg(f"column-{side}-{i}", "radiator", sw, IRON, "y", [(0.310, x, 0.018, 0.018), (0.420, x, 0.021, 0.021), (0.645, x, 0.0235, 0.0235), (0.870, x, 0.021, 0.021), (0.980, x, 0.018, 0.018)], cz=z)
        loaf(k, f"header-top-{i}", sw, x, 0.992, 0.027 if new else 0.0255, 0.050 if new else 0.048, 0.084, 8 if new else 2.6)
        loaf(k, f"header-bottom-{i}", sw, x, 0.299, 0.027 if new else 0.0255, 0.050 if new else 0.048, 0.084, 8 if new else 2.6)
    for tag, x in (("rear", 0.180), ("front", 1.020)):
        for side, z in (("near", -0.060), ("far", 0.060)):
            paw(k, f"foot-{tag}-{side}", x, z, [(0.144, 0.032, 0.028), (0.160, 0.036, 0.032), (0.205, 0.019, 0.017), (0.275, 0.025, 0.024)])
    for side, z in (("near", -0.060), ("far", 0.060)):
        k.bead(f"rust-sock-{side}", "radiator", "cherry", IRON, (1.020, 0.166, z), (0.043, 0.022, 0.037))
        k.near[f"rust-sock-{side}"].update(e=0.01, f=0.02)
    k.bead("plug-top", "radiator", "shade", IRON, (0.143, 0.990, 0.0), (0.020, 0.032, 0.032))
    k.bead("plug-bottom", "radiator", "shade", IRON, (1.057, 0.299, 0.0), (0.020, 0.032, 0.032))
    k.bar("valve-body", "radiator", "sunflower", BRASS, (1.055, 0.990, 0.0), (1.125, 0.990, 0.0), 0.026, 0.016)
    k.egg("valve-wheel", "radiator", "sunflower", BRASS, "x", [(1.128, 0.990, 0.044, 0.044), (1.135, 0.990, 0.054, 0.054), (1.148, 0.990, 0.054, 0.054), (1.155, 0.990, 0.044, 0.044)])
    k.bead("valve-cap", "radiator", "cherry", BRASS, (1.156, 0.990, 0.0), (0.008, 0.020, 0.020))
    k.bar("valve-stub", "radiator", "shade", PIPE, (1.088, 0.920, 0.0), (1.088, 0.868, 0.0), 0.017)
    k.egg("valve-tail", "radiator", "sunflower", BRASS, "y", [(0.903, 1.088, 0.020, 0.020), (0.912, 1.088, 0.026, 0.026), (0.930, 1.088, 0.026, 0.026), (0.942, 1.088, 0.017, 0.017), (0.985, 1.088, 0.017, 0.017)])
    k.bar("return-body", "radiator", "sunflower", BRASS, (0.145, 0.299, 0.0), (0.108, 0.299, 0.0), 0.024)
    k.bar("return-stub", "radiator", "shade", PIPE, (0.106, 0.236, 0.0), (0.106, 0.184, 0.0), 0.017)
    k.egg("return-tail", "radiator", "sunflower", BRASS, "y", [(0.220, 0.106, 0.020, 0.020), (0.229, 0.106, 0.026, 0.026), (0.247, 0.106, 0.026, 0.026), (0.259, 0.106, 0.017, 0.017), (0.294, 0.106, 0.017, 0.017)])
    for tag, x, y, rx, ry in (("crown", 0.600, 0.996, 0.017, 0.028), ("column", 0.840, 0.600, 0.015, 0.060), ("low", 0.480, 0.300, 0.017, 0.026)):
        k.bead(f"chip-{tag}", "radiator", "shade", IRON, (x, y, -0.081), (rx, ry, 0.007))
        k.near[f"chip-{tag}"].update(e=0.12)
    sling(k, 0.390, 0.030, (-0.085, -0.098), (0.085, 0.098), (0.122, 0.109), (1.038, 1.050))
    k.box("strap-tail", "strap", "sky", WEB, 0.402, 0.470, -0.102, 0.020, 0.110, 0.006)
    k.near["strap-tail"].update(e=0.11, p=0.4)
    k.box("ratchet", "strap", "ink", RATCHET, 0.390, 0.620, -0.110, 0.038, 0.060, 0.016)
    k.near["ratchet"].update(e=0.12, p=0.5)
    k.bar("ratchet-lever", "strap", "cream", RATCHET, (0.390, 0.592, -0.127), (0.390, 0.652, -0.127), 0.013)
    k.near["ratchet-lever"].update(e=0.13, p=0.6)
    return (
        text("Fifteen balloon sausages in a row between loaf-shaped headers, strapped to a sunflower pallet, one of them a green stranger.", "Fünfzehn Ballonwürste in einer Reihe zwischen brotförmigen Köpfen, auf eine sonnengelbe Palette gezurrt, eine davon eine grüne Fremde."),
        text("Columns bulge in the middle, the handwheel is swollen by two thirds, the feet are fat waisted paws, the strap web is 13 mm thick.", "Die Säulen schwellen in der Mitte, das Handrad ist um zwei Drittel vergrößert, die Füße sind dicke taillierte Pfoten, das Gurtband ist 13 mm dick."),
        text("The replaced tenth section is a square green one, three chips show bare iron, the front feet wear socks of rust; the middle columns stand only in the two end sections.", "Das ersetzte zehnte Glied ist ein kantiges grünes, drei Abplatzer zeigen blankes Eisen, die vorderen Füße tragen Rostsocken; die mittleren Säulen stehen nur in den zwei Endgliedern."),
        text("Bushings, thread details, casting relief and nails.", "Reduzierstücke, Gewindedetails, Gussrelief und Nägel."),
    )


def toy(k):
    k.pen = 0.05
    for i, z0, z1 in ((0, -0.400, -0.300), (1, -0.0725, 0.0725), (2, 0.300, 0.400)):
        board(k, f"bottom-board-{i}", "pallet", "sunflower", 0.0, 1.2, 0.0, 0.032, z0, z1)
        for j, x0, x1 in ((0, 0.004, 0.155), (1, 0.520, 0.680), (2, 1.045, 1.196)):
            board(k, f"block-{j}{i}", "pallet", "shade", x0, x1, 0.026, 0.112, z0 + 0.004, z1 - 0.004)
    for j, x0, x1 in ((0, 0.002, 0.155), (1, 0.520, 0.680), (2, 1.045, 1.198)):
        board(k, f"cross-board-{j}", "pallet", "shade", x0, x1, 0.086, 0.116, -0.396, 0.396)
    for i, z0, z1 in ((0, -0.400, -0.205), (1, -0.100, 0.100), (2, 0.205, 0.400)):
        board(k, f"deck-plank-{i}", "pallet", "sunflower", 0.0, 1.2, 0.106, 0.144, z0, z1)
    k.egg("sill", "sill", "cherry", PINE, "x", [(0.000, 0.164, 0.016, 0.116), (0.030, 0.164, 0.020, 0.125), (1.170, 0.164, 0.020, 0.125), (1.200, 0.164, 0.016, 0.116)], exponent=5, cz=0.255)
    k.near["sill"].update(p=1.5)
    k.bar("hub-top", "radiator", "shade", IRON, (0.220, 0.984, 0.0), (0.980, 0.984, 0.0), 0.036)
    k.bar("hub-bottom", "radiator", "shade", IRON, (0.220, 0.304, 0.0), (0.980, 0.304, 0.0), 0.036)
    k.near["hub-top"].update(p=-0.6)
    for i in range(10):
        bone(k, f"section-{i}", "grass" if i == 6 else "cream", 0.195 + 0.090 * i, [(0.250, 0.025, 0.066), (0.268, 0.036, 0.081), (0.340, 0.037, 0.084), (0.380, 0.029, 0.079), (0.645, 0.032, 0.081), (0.910, 0.029, 0.079), (0.950, 0.037, 0.084), (1.020, 0.036, 0.081), (1.038, 0.025, 0.066)])
    for side, z in (("near", -0.036), ("far", 0.036)):
        k.bar(f"slot-{side}", "radiator", "shade", IRON, (1.032, 0.430, z), (1.032, 0.860, z), 0.013)
        k.near[f"slot-{side}"].update(f=0.03)
    for tag, x in (("rear", 0.195), ("front", 1.005)):
        for side, z in (("near", -0.056), ("far", 0.056)):
            paw(k, f"foot-{tag}-{side}", x, z, [(0.144, 0.040, 0.032), (0.166, 0.043, 0.035), (0.212, 0.026, 0.021), (0.280, 0.032, 0.026)])
    k.bead("rust-sock", "radiator", "cherry", IRON, (1.005, 0.172, -0.056), (0.050, 0.028, 0.041))
    k.near["rust-sock"].update(e=0.01, f=0.02)
    k.bar("valve-body", "radiator", "sunflower", BRASS, (1.055, 0.984, 0.0), (1.120, 0.984, 0.0), 0.030, 0.020)
    k.egg("valve-wheel", "radiator", "sunflower", BRASS, "x", [(1.122, 0.984, 0.050, 0.050), (1.131, 0.984, 0.060, 0.060), (1.151, 0.984, 0.060, 0.060), (1.160, 0.984, 0.050, 0.050)])
    k.bar("valve-stub", "radiator", "shade", PIPE, (1.086, 0.955, 0.0), (1.086, 0.875, 0.0), 0.023)
    k.bar("return-body", "radiator", "sunflower", BRASS, (0.150, 0.304, 0.0), (0.108, 0.304, 0.0), 0.032)
    k.bar("return-stub", "radiator", "shade", PIPE, (0.104, 0.272, 0.0), (0.104, 0.196, 0.0), 0.023)
    for tag, x, y, rx, ry in (("crown", 0.645, 0.985, 0.024, 0.034), ("column", 0.915, 0.600, 0.020, 0.070)):
        k.bead(f"chip-{tag}", "radiator", "shade", IRON, (x, y, -0.082), (rx, ry, 0.008))
        k.near[f"chip-{tag}"].update(e=0.12)
    sling(k, 0.420, 0.036, (-0.085, -0.103), (0.085, 0.103), (0.122, 0.104), (1.036, 1.052))
    k.box("ratchet", "strap", "ink", RATCHET, 0.420, 0.620, -0.114, 0.048, 0.068, 0.018)
    k.near["ratchet"].update(e=0.12, p=0.5)
    k.bar("ratchet-lever", "strap", "cream", RATCHET, (0.420, 0.592, -0.132), (0.420, 0.648, -0.132), 0.018)
    k.near["ratchet-lever"].update(e=0.13, p=0.6)
    return (
        text("Ten fat bones in a row, one of them green, on a toy pallet with a sky-blue strap.", "Zehn dicke Knochen in einer Reihe, einer davon grün, auf einer Spielzeugpalette mit himmelblauem Gurt."),
        text("Each section is one flat bone, fat at both headers and slim between, so that the slits stay open; handwheel nearly twice its size.", "Jedes Glied ist ein flacher Knochen, dick an beiden Köpfen und schlank dazwischen, damit die Schlitze offen bleiben; Handrad fast doppelt so groß."),
        text("Ten of fifteen sections, two dark slots stand for the three columns at the valve end, three deck planks instead of five boards.", "Zehn von fünfzehn Gliedern, zwei dunkle Schlitze stehen am Ventilende für die drei Säulen, drei Deckbretter statt fünf."),
        text("Plugs, nuts, strap tail, sill knot and one chip.", "Stopfen, Muttern, Gurtende, Astloch der Fensterbank und ein Abplatzer."),
    )


def pictogram(k):
    k.pen = 0.045
    for i, z0, z1 in ((0, -0.400, -0.280), (1, -0.080, 0.080), (2, 0.280, 0.400)):
        for j, x0, x1 in ((0, 0.006, 0.190), (1, 0.505, 0.695), (2, 1.010, 1.194)):
            board(k, f"block-{j}{i}", "pallet", "shade", x0, x1, 0.0, 0.100, z0 + 0.004, z1 - 0.004)
    for j, x0, x1 in ((0, 0.004, 0.190), (1, 0.505, 0.695), (2, 1.010, 1.196)):
        board(k, f"cross-beam-{j}", "pallet", "shade", x0, x1, 0.054, 0.104, -0.396, 0.396)
    for i, z0, z1 in ((0, -0.400, -0.215), (1, -0.105, 0.105), (2, 0.215, 0.400)):
        board(k, f"deck-plank-{i}", "pallet", "sunflower", 0.0, 1.2, 0.082, 0.144, z0, z1)
    k.egg("sill", "sill", "cherry", PINE, "x", [(0.000, 0.169, 0.020, 0.112), (0.040, 0.169, 0.025, 0.122), (1.160, 0.169, 0.025, 0.122), (1.200, 0.169, 0.020, 0.112)], exponent=5, cz=0.272)
    k.near["sill"].update(p=1.5)
    k.bar("hub-top", "radiator", "shade", IRON, (0.215, 0.972, 0.0), (0.985, 0.972, 0.0), 0.046)
    k.bar("hub-bottom", "radiator", "shade", IRON, (0.215, 0.316, 0.0), (0.985, 0.316, 0.0), 0.046)
    k.near["hub-top"].update(p=-0.6)
    for i in range(6):
        bone(k, f"section-{i}", "grass" if i == 3 else "cream", 0.225 + 0.150 * i, [(0.246, 0.044, 0.068), (0.272, 0.060, 0.083), (0.350, 0.061, 0.086), (0.420, 0.047, 0.080), (0.870, 0.047, 0.080), (0.940, 0.061, 0.086), (1.012, 0.060, 0.083), (1.036, 0.044, 0.068)])
    for tag, x in (("rear", 0.225), ("front", 0.975)):
        for side, z in (("near", -0.054), ("far", 0.054)):
            paw(k, f"foot-{tag}-{side}", x, z, [(0.144, 0.054, 0.038), (0.176, 0.056, 0.040), (0.222, 0.040, 0.028), (0.290, 0.044, 0.028)])
    k.bead("rust-sock", "radiator", "cherry", IRON, (0.975, 0.180, -0.054), (0.066, 0.038, 0.046))
    k.near["rust-sock"].update(e=0.01, f=0.02)
    k.egg("valve-wheel", "radiator", "sunflower", BRASS, "x", [(1.040, 0.972, 0.036, 0.036), (1.088, 0.972, 0.032, 0.032), (1.100, 0.972, 0.070, 0.070), (1.115, 0.972, 0.078, 0.078), (1.145, 0.972, 0.078, 0.078), (1.160, 0.972, 0.066, 0.066)])
    k.bar("valve-stub", "radiator", "shade", PIPE, (1.074, 0.930, 0.0), (1.074, 0.850, 0.0), 0.030)
    k.near["valve-stub"].update(e=-0.05)
    k.bead("return-union", "radiator", "sunflower", BRASS, (0.118, 0.300, 0.0), (0.050, 0.056, 0.050))
    k.bead("chip", "radiator", "shade", IRON, (0.825, 0.690, -0.080), (0.036, 0.090, 0.012))
    k.near["chip"].update(e=0.12)
    sling(k, 0.420, 0.046, (-0.086, -0.114), (0.086, 0.114), (0.126, 0.100), (1.032, 1.056))
    k.box("ratchet", "strap", "ink", RATCHET, 0.420, 0.640, -0.120, 0.062, 0.080, 0.022)
    k.near["ratchet"].update(e=0.12, p=0.5)
    return (
        text("Six bones, one green, a blue strap, a brass knob: the radiator as a sign of itself.", "Sechs Knochen, einer grün, ein blauer Gurt, ein Messingknauf: der Heizkörper als Zeichen seiner selbst."),
        text("Sections 120 mm wide with open slits, handwheel 156 mm, feet as thick as the sections, sill board 50 mm thick.", "Glieder 120 mm breit mit offenen Schlitzen, Handrad 156 mm, Füße so dick wie die Glieder, Fensterbank 50 mm dick."),
        text("Six of fifteen sections, the union is one brass ball, three planks on three beams and nine blocks, one chip and one rusted foot.", "Sechs von fünfzehn Gliedern, die Verschraubung ist eine Messingkugel, drei Bretter auf drei Balken und neun Klötzen, ein Abplatzer und ein verrosteter Fuß."),
        text("Valve body, ratchet lever, bottom boards, union stub and column slots.", "Ventilkörper, Ratschenhebel, Bodenbretter, Rohrstummel der Verschraubung und Säulenschlitze."),
    )


def confetti(k):
    k.pen = 0.04
    for i, z0, z1 in ((0, -0.396, -0.236), (1, -0.090, 0.090), (2, 0.236, 0.396)):
        board(k, f"runner-{i}", "pallet", "shade", 0.010, 1.190, 0.0, 0.075, z0, z1)
    board(k, "deck", "pallet", "sunflower", 0.0, 1.2, 0.042, 0.144, -0.400, 0.400)
    k.near["deck"].update(e=0.4)
    k.egg("sill", "sill", "cherry", PINE, "x", [(0.000, 0.181, 0.030, 0.105), (0.060, 0.181, 0.037, 0.120), (1.140, 0.181, 0.037, 0.120), (1.200, 0.181, 0.030, 0.105)], exponent=5, cz=0.275)
    k.near["sill"].update(p=1.5)
    k.bar("hub-top", "radiator", "shade", IRON, (0.260, 0.940, 0.0), (0.940, 0.940, 0.0), 0.060)
    k.bar("hub-bottom", "radiator", "shade", IRON, (0.260, 0.350, 0.0), (0.940, 0.350, 0.0), 0.060)
    k.near["hub-top"].update(p=-0.6)
    for i in range(4):
        bone(k, f"section-{i}", "grass" if i == 2 else "cream", 0.2625 + 0.225 * i, [(0.262, 0.066, 0.074), (0.300, 0.090, 0.094), (0.400, 0.090, 0.097), (0.500, 0.076, 0.090), (0.790, 0.076, 0.090), (0.890, 0.090, 0.097), (0.990, 0.090, 0.094), (1.028, 0.066, 0.074)])
    for tag, x in (("rear", 0.2625), ("front", 0.9375)):
        paw(k, f"foot-{tag}", x, 0.0, [(0.144, 0.084, 0.094), (0.180, 0.086, 0.096), (0.240, 0.070, 0.084), (0.320, 0.070, 0.084)])
    k.bead("valve-wheel", "radiator", "sunflower", BRASS, (1.090, 0.930, 0.0), (0.082, 0.100, 0.092))
    k.bead("return-union", "radiator", "sunflower", BRASS, (0.120, 0.340, 0.0), (0.078, 0.086, 0.080))
    sling(k, 0.375, 0.062, (-0.090, -0.114), (0.090, 0.114), (0.130, 0.106), (1.020, 1.046))
    return (
        text("Four lumps with a green one, two brass knobs, a blue belt and a red board on a yellow raft.", "Vier Klumpen mit einem grünen, zwei Messingknäufe, ein blauer Gürtel und ein rotes Brett auf einem gelben Floß."),
        text("Sections 180 mm wide, knobs up to 200 mm, strap 125 mm wide, sill board 75 mm thick.", "Glieder 180 mm breit, Knäufe bis 200 mm, Gurt 125 mm breit, Fensterbank 75 mm dick."),
        text("Four of fifteen sections, two feet blocks instead of four paws, the pallet is one slab on three runners.", "Vier von fünfzehn Gliedern, zwei Fußblöcke statt vier Pfoten, die Palette ist eine Platte auf drei Kufen."),
        text("Ratchet, pipe stubs, chips, rust, deck gaps and blocks.", "Ratsche, Rohrstummel, Abplatzer, Rost, Deckfugen und Klötze."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")
    print(scale, len(k.solids), "solids")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
