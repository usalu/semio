"""🎧️ Goofy used DJ turntable setup: every number placed by hand (rest-pose metres ahead, up, left; X stand: metres along each arm, across it, left).

Usage: python3 used-turntable-dj-setup.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-turntable-dj-setup.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🔌️appliances/used-turntable-dj-setup"
CASE, RIM, ZINC, FOAM, DECK, RUBBER, PLATTER, FELT, ARM, STEEL, KNOB, SHELL, LEATHER, CABLE, STAND, TREAD, TAPE = "case-laminate", "alu-profile", "zinc-steel", "case-foam", "deck-alu", "deck-rubber", "platter-alu", "felt", "tonearm-alu", "mixer-steel", "knob-plastic", "phones-plastic", "leatherette", "cable-pvc", "stand-steel", "rubber", "gaffer-tape"
ENDS = (("l", -1), ("r", 1))
SIDES = (("front", -1), ("rear", 1))
DISCS = (("l", -0.4455), ("r", 0.3645))
PIVOTS = (("l", -0.2455), ("r", 0.5645))
CROSS = (("x-a", 1), ("x-b", -1))

def nearest(k):
    """🔭 Ranks every part by its nearest point to the eye of each view, so that the paint order at rest agrees with the depth in every pose (closed lid over the decks, tray over the stand)."""
    for id in k.centre:
        shape = k.flat[("p", id)][0]
        _, *frame = k.frame(shape["bone"])
        low, high = [math.inf] * 3, [-math.inf] * 3
        for section in shape["sections"]:
            at, reach = k.world(shape["bone"], section["at"]), [section["rx"]] * 3
            if "rotation" in section:
                x, y, z, w = section["rotation"]
                columns = ((1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)), (2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)))
                reach = [math.hypot(*(r * sum(c[j] * frame[j][i] for j in range(3)) for r, c in zip((section["rx"], section["ry"]), columns))) for i in range(3)]
            low, high = [min(low[i], at[i] - reach[i]) for i in range(3)], [max(high[i], at[i] + reach[i]) for i in range(3)]
        k.centre[id] = (high[0], high[1], low[2])

def sheet(k, id, bone, sw, mat, y, z, rx, ry, rz):
    """🟫 A flat board that reaches into its corners: centre height and side, half sizes."""
    k.egg(id, bone, sw, mat, "y", [(y - ry, 0.0, rx * 0.99, rz * 0.985), (y - ry * 0.6, 0.0, rx, rz), (y + ry * 0.6, 0.0, rx, rz), (y + ry, 0.0, rx * 0.99, rz * 0.985)], exponent=24, cz=z)


def button(k, id, bone, sw, mat, x, y, z, r, h):
    """🔘 A mushroom of a knob standing at height y."""
    k.egg(id, bone, sw, mat, "y", [(y - 0.006, x, r * 0.86, r * 0.86), (y + h * 0.35, x, r, r), (y + h * 0.75, x, r * 0.94, r * 0.94), (y + h, x, r * 0.62, r * 0.62)], cz=z)


def smile(k, id, bone, sw, x, y, z, reach, r, a0=205, a1=335):
    """🙂 A bent hose lying on the slipmat."""
    k.bend(id, bone, sw, FELT, [(x + reach * math.cos(math.radians(a)), y, z + reach * math.sin(math.radians(a)), r) for a in range(a0, a1 + 1, 13)], sagittal=False)


def character(k):
    k.pen = 0.06
    sheet(k, "case-floor", "case", "cherry", CASE, 0.013, -0.28, 0.638, 0.006, 0.223)
    sheet(k, "case-foam", "case", "shade", FOAM, 0.024, -0.28, 0.628, 0.007, 0.214)
    for side, s in SIDES:
        k.box("case-wall-" + side, "case", "cherry", CASE, 0.0, 0.066, -0.28 + s * 0.222, 0.640, 0.058, 0.009)
        k.box("case-rim-" + side, "case", "cream", RIM, 0.0, 0.125, -0.28 + s * 0.222, 0.647, 0.010, 0.012)
        k.box("lid-wall-" + side, "lid", "cherry", CASE, 0.0, 0.058, 0.28 + s * 0.222, 0.640, 0.048, 0.009)
        k.box("lid-rim-" + side, "lid", "cream", RIM, 0.0, 0.010, 0.28 + s * 0.222, 0.647, 0.010, 0.012)
    for end, s in ENDS:
        k.box("case-wall-" + end, "case", "cherry", CASE, s * 0.632, 0.066, -0.28, 0.009, 0.058, 0.224)
        k.box("case-rim-" + end, "case", "cream", RIM, s * 0.635, 0.125, -0.28, 0.012, 0.010, 0.232)
        k.box("lid-wall-" + end, "lid", "cherry", CASE, s * 0.632, 0.058, 0.28, 0.009, 0.048, 0.224)
        k.box("lid-rim-" + end, "lid", "cream", RIM, s * 0.635, 0.010, 0.28, 0.012, 0.010, 0.232)
        k.box("divider-" + end, "case", "cherry", CASE, s * 0.169, 0.082, -0.318, 0.010, 0.053, 0.178)
        k.box("case-handle-" + end, "case", "sky", ZINC, s * 0.644, 0.068, -0.28, 0.006, 0.044, 0.080)
        k.bar("case-grip-" + end, "case", "ink", TREAD, (s * 0.645, 0.070, -0.325), (s * 0.645, 0.070, -0.235), 0.0085)
        k.box("case-latch-" + end, "case", "sky", ZINC, s * 0.400, 0.098, -0.512, 0.056, 0.030, 0.005)
        k.bead("case-turn-" + end, "case", "ink", ZINC, (s * 0.400, 0.092, -0.515), (0.022, 0.013, 0.003))
        k.box("lid-latch-" + end, "lid", "sky", ZINC, s * 0.400, 0.030, 0.048, 0.056, 0.024, 0.005)
        for side, t in SIDES:
            k.bead("case-corner-%s-%s" % (side, end), "case", "sky", ZINC, (s * 0.625, 0.028, -0.28 + t * 0.210), (0.028, 0.028, 0.028))
            if (side, end) != ("rear", "r"):
                k.bead("lid-corner-%s-%s" % (side, end), "lid", "sky", ZINC, (s * 0.625, 0.093, 0.28 + t * 0.210), (0.028, 0.028, 0.028))
    k.bead("lid-corner-raw", "lid", "shade", CASE, (0.630, 0.100, 0.494), (0.014, 0.018, 0.014))
    k.bead("case-sticker", "case", "grass", TAPE, (-0.215, 0.066, -0.5125), (0.075, 0.034, 0.003))
    k.box("case-label", "case", "cream", TAPE, 0.215, 0.070, -0.512, 0.056, 0.024, 0.003)
    k.bar("case-scuff-1", "case", "cream", CASE, (-0.060, 0.038, -0.511), (0.075, 0.054, -0.511), 0.003, 0.008)
    k.bead("case-dent", "case", "shade", CASE, (0.535, 0.040, -0.512), (0.040, 0.016, 0.003))
    k.bend("lead-l", "case", "ink", CABLE, [(-0.500, 0.046, -0.098, 0.009), (-0.380, 0.044, -0.112, 0.009), (-0.240, 0.044, -0.088, 0.009), (-0.090, 0.044, -0.100, 0.009)], sagittal=False)
    k.bend("lead-r", "case", "ink", CABLE, [(0.500, 0.046, -0.098, 0.009), (0.360, 0.044, -0.090, 0.009), (0.230, 0.044, -0.110, 0.009), (0.090, 0.044, -0.096, 0.009)], sagittal=False)

    for (d, x), (_, a) in zip(DISCS, PIVOTS):
        deck, platter, arm = "deck-" + d, "platter-" + d, "arm-" + d
        k.box("cabinet-" + d, deck, "cream", DECK, x + 0.0405, 0.086, -0.320, 0.2255, 0.047, 0.1755)
        k.egg("disc-" + d, platter, "sky", PLATTER, "y", [(0.128, x, 0.160, 0.160), (0.134, x, 0.168, 0.168), (0.144, x, 0.168, 0.168), (0.150, x, 0.161, 0.161)], cz=-0.3105)
        k.egg("mat-" + d, platter, "ink", FELT, "y", [(0.147, x, 0.140, 0.140), (0.150, x, 0.142, 0.142), (0.154, x, 0.139, 0.139)], cz=-0.3105)
        smile(k, "mouth-" + d, platter, "cream", x, 0.1525, -0.3105, 0.088, 0.0075)
        k.bead("nose-" + d, platter, "cherry", PLATTER, (x, 0.156, -0.3105), (0.015, 0.012, 0.015))
        k.bead("eye-%s-1" % d, platter, "cream", FELT, (x - 0.048, 0.153, -0.248), (0.019, 0.0045, 0.030))
        k.egg("tower-" + d, deck, "sky", ARM, "y", [(0.128, a, 0.036, 0.036), (0.141, a, 0.037, 0.037), (0.147, a, 0.026, 0.026), (0.174, a, 0.023, 0.023)], cz=-0.2095)
        k.bead("housing-" + d, arm, "cherry", ARM, (a, 0.188, -0.2095), (0.021, 0.019, 0.021))
        k.bar("tube-" + d, arm, "sky", ARM, (a, 0.188, -0.232), (a, 0.188, -0.425), 0.010, 0.008)
        k.egg("counterweight-" + d, arm, "shade", ARM, "z", [(-0.189, a, 0.019, 0.019), (-0.182, a, 0.024, 0.024), (-0.158, a, 0.024, 0.024), (-0.151, a, 0.019, 0.019)], cz=0.188)
        k.box("headshell-" + d, arm, "sunflower", ARM, a, 0.189, -0.442, 0.017, 0.011, 0.032)
        k.box("cartridge-" + d, arm, "ink", KNOB, a, 0.170, -0.448, 0.010, 0.010, 0.014)
        k.bar("rest-" + d, deck, "ink", ARM, (a, 0.132, -0.3095), (a, 0.170, -0.3095), 0.007)
        k.bead("bare-paint-" + d, deck, "shade", DECK, (x - 0.150, 0.134, -0.4345), (0.034, 0.004, 0.040))
        button(k, "start-" + d, deck, "cherry", DECK, x - 0.148, 0.134, -0.4345, 0.025, 0.022)
        k.bar("light-" + d, deck, "sunflower", DECK, (x + 0.176, 0.134, -0.4615), (x + 0.176, 0.160, -0.4615), 0.010)
        k.bar("slot-" + d, deck, "ink", DECK, (x + 0.240, 0.133, -0.460), (x + 0.240, 0.133, -0.300), 0.005)
    k.bead("eye-r-2", "platter-r", "cream", FELT, (0.4125, 0.153, -0.248), (0.019, 0.0045, 0.030))
    k.bead("rub-l", "platter-l", "shade", FELT, (-0.3975, 0.153, -0.248), (0.026, 0.0035, 0.018))
    k.box("pitch-l", "deck-l", "cherry", KNOB, -0.2055, 0.142, -0.3905, 0.015, 0.009, 0.012)
    k.box("pitch-r", "deck-r", "cherry", KNOB, 0.6045, 0.142, -0.3545, 0.015, 0.009, 0.012)
    button(k, "adapter", "deck-l", "sky", PLATTER, -0.5955, 0.133, -0.1785, 0.022, 0.012)
    k.bead("seat", "deck-r", "ink", DECK, (0.2145, 0.133, -0.1785), (0.021, 0.0035, 0.021))
    k.bar("scratch-deck", "deck-r", "shade", DECK, (0.500, 0.132, -0.170), (0.590, 0.132, -0.157), 0.004, 0.007)

    k.box("mixer", "mixer", "grass", STEEL, 0.0, 0.079, -0.3115, 0.156, 0.051, 0.183)
    for i, x in enumerate((-0.112, -0.058, -0.004)):
        for j, (z, sw) in enumerate(((-0.243, "cherry"), (-0.281, "sunflower"), (-0.319, "cream"), (-0.357, "sky"))):
            if (i, j) == (2, 2):
                k.bar("bare-shaft", "mixer", "ink", KNOB, (x, 0.130, z), (x, 0.142, z), 0.006)
            else:
                button(k, "knob-%d-%d" % (i + 1, j + 1), "mixer", sw, KNOB, x, 0.130, z, 0.017, 0.022)
        k.bar("fader-slot-%d" % (i + 1), "mixer", "ink", STEEL, (x, 0.130, -0.386), (x, 0.130, -0.434), 0.005)
    k.box("fader-1", "mixer", "cherry", KNOB, -0.112, 0.141, -0.398, 0.017, 0.010, 0.010)
    k.box("fader-2", "mixer", "cherry", KNOB, -0.058, 0.141, -0.424, 0.017, 0.010, 0.010)
    k.box("fader-3", "mixer", "cherry", KNOB, -0.004, 0.141, -0.408, 0.017, 0.010, 0.010)
    for i, z in enumerate((-0.245, -0.302, -0.359)):
        button(k, "master-%d" % (i + 1), "mixer", "sunflower", KNOB, 0.090, 0.130, z, 0.025, 0.026)
    k.bead("rub-crossfader", "mixer", "cream", STEEL, (0.030, 0.130, -0.470), (0.085, 0.0035, 0.018))
    k.bar("crossfader-slot", "mixer", "ink", STEEL, (-0.020, 0.131, -0.470), (0.080, 0.131, -0.470), 0.005)
    button(k, "crossfader", "mixer", "cream", KNOB, 0.012, 0.133, -0.470, 0.021, 0.030)
    k.bar("phones-lead", "phones", "ink", CABLE, (-0.118, 0.136, -0.190), (-0.142, 0.134, -0.465), 0.005)
    for end, s in ENDS:
        k.egg("pad-" + end, "phones", "ink", LEATHER, "y", [(0.131, s * 0.075, 0.038, 0.038), (0.136, s * 0.075, 0.046, 0.046), (0.146, s * 0.075, 0.046, 0.046), (0.151, s * 0.075, 0.040, 0.040)], cz=-0.175)
        k.egg("shell-" + end, "phones", "sunflower", SHELL, "y", [(0.148, s * 0.075, 0.040, 0.040), (0.160, s * 0.075, 0.041, 0.041), (0.170, s * 0.075, 0.034, 0.034), (0.176, s * 0.075, 0.022, 0.022)], cz=-0.175)
    k.bend("band", "phones", "cherry", LEATHER, [(0.078, 0.152, -0.150, 0.008), (0.076, 0.152, -0.130, 0.010), (0.060, 0.152, -0.102, 0.012), (0.034, 0.152, -0.084, 0.0135), (0.0, 0.152, -0.077, 0.014), (-0.034, 0.152, -0.084, 0.0135), (-0.060, 0.152, -0.102, 0.012), (-0.076, 0.152, -0.130, 0.010), (-0.078, 0.152, -0.150, 0.008)], sagittal=False)

    sheet(k, "lid-top", "lid", "cherry", CASE, 0.1075, 0.28, 0.643, 0.0075, 0.228)
    sheet(k, "lid-lining", "lid", "shade", FOAM, 0.093, 0.28, 0.622, 0.009, 0.212)
    k.egg("lid-tape", "lid", "cream", TAPE, "x", [(0.262, 0.115, 0.002, 0.024), (0.275, 0.115, 0.003, 0.032), (0.420, 0.115, 0.003, 0.030), (0.436, 0.115, 0.002, 0.018)], exponent=5, cz=0.128)
    k.bead("lid-sticker", "lid", "grass", TAPE, (-0.185, 0.115, 0.158), (0.076, 0.003, 0.052))
    k.egg("lid-sticker-torn", "lid", "sky", TAPE, "x", [(0.045, 0.115, 0.002, 0.040), (0.060, 0.115, 0.003, 0.050), (0.120, 0.115, 0.003, 0.034), (0.150, 0.115, 0.002, 0.010)], exponent=4, cz=0.410)
    k.bar("lid-scratch-1", "lid", "cream", CASE, (-0.350, 0.114, 0.395), (-0.190, 0.114, 0.430), 0.004, 0.008)
    k.bar("lid-scratch-2", "lid", "cream", CASE, (-0.330, 0.114, 0.440), (-0.250, 0.114, 0.456), 0.006, 0.004)

    k.bar("axle", "stand", "ink", STAND, (0.0, 0.182, 0.240), (0.0, 0.182, 0.310), 0.009)
    k.wheel("lock-disc", "stand", "sky", STAND, (0.0, 0.182, 0.322), 0.052, 0.052, 0.009)
    k.egg("pull-knob", "stand", "cherry", KNOB, "z", [(0.210, 0.0, 0.013, 0.013), (0.217, 0.0, 0.021, 0.021), (0.232, 0.0, 0.020, 0.020), (0.240, 0.0, 0.011, 0.011)], cz=0.182)
    for x, s in CROSS:
        w = s * 0.0175
        k.own_rope(x + "-tube", x, "sunflower", STAND, (-0.465, 0.0, 0.0), (0.465, 0.0, 0.0), 0.015)
        k.own_rope(x + "-foot", x, "sunflower", STAND, (-0.480, s * 0.003, w - 0.135), (-0.480, s * 0.003, w + 0.135), 0.0135)
        k.own_rope(x + "-top", x, "sunflower", STAND, (0.480, s * -0.003, w - 0.060), (0.480, s * -0.003, w + 0.060), 0.0135)
        for end, t in ENDS:
            k.own_rope("%s-cap-%s" % (x, end), x, "ink", TREAD, (-0.480, s * 0.003, w + t * 0.140), (-0.480, s * 0.003, w + t * 0.160), 0.020)
            k.own_rope("%s-sleeve-%s" % (x, end), x, "ink", TREAD, (0.480, s * -0.003, w + t * 0.066), (0.480, s * -0.003, w + t * 0.161), 0.019)
    return (
        text("Two pop-eyed record decks grin out of a red coffin: every slipmat wears a rubbed face with a cherry nose, so a spinning platter somersaults its smile; beside it the red lid carries a yellow X of hoses in black socks.", "Zwei glupschäugige Plattenspieler grinsen aus einem roten Sarg: jede Filzmatte trägt ein abgeriebenes Gesicht mit Kirschnase, dreht der Teller, schlägt das Lächeln Purzelbäume; daneben trägt der rote Deckel ein gelbes X aus Schläuchen in schwarzen Socken."),
        text("Outer box true to size. Tonearm 20 mm instead of 10, channel knobs 34 instead of 16 mm, master knobs 50, start button 50, corner balls 56 instead of 40 mm; pen 0.06 (0.15 mm contour).", "Außenmaß maßhaltig. Tonarm 20 statt 10 mm, Kanalknöpfe 34 statt 16 mm, Summenknöpfe 50, Starttaste 50, Kugelecken 56 statt 40 mm; Stift 0,06 (0,15 mm Kontur)."),
        text("Cabinet and rubber base of each deck are one cream soap bar, the lead of each side is one noodle. Traces of use: the pale round crossfader knob on its worn patch, the bare shaft of the lost knob, the empty adapter seat, the lost eye on the left slipmat, bare paint at the start buttons, tape, stickers and scratches on the lid, dent, scuff and label on the front, one lid corner without its ball.", "Gehäuse und Gummiboden jedes Spielers sind ein cremefarbenes Seifenstück, das Kabel jeder Seite ist eine Nudel. Gebrauchsspuren: der helle runde Crossfaderknopf auf seiner abgewetzten Stelle, die blanke Achse des verlorenen Knopfes, der leere Adapterplatz, das verlorene Auge der linken Filzmatte, blanker Lack an den Starttasten, Klebeband, Aufkleber und Kratzer auf dem Deckel, Delle, Schramme und Etikett an der Front, eine Deckelecke ohne Kugel."),
        text("Deck feet, rear latches, lid latch wings, strobe dots, hinge sockets, lettering.", "Füße der Plattenspieler, hintere Verschlüsse, Flügel der Deckelverschlüsse, Stroboskoppunkte, Scharnieraufnahmen, Beschriftung."),
    )


def toy(k):
    k.pen = 0.05
    sheet(k, "case-floor", "case", "cherry", CASE, 0.014, -0.28, 0.636, 0.007, 0.222)
    sheet(k, "case-foam", "case", "shade", FOAM, 0.028, -0.28, 0.620, 0.009, 0.206)
    for side, s in SIDES:
        k.box("case-wall-" + side, "case", "cherry", CASE, 0.0, 0.064, -0.28 + s * 0.216, 0.636, 0.056, 0.014)
        k.box("case-rim-" + side, "case", "cream", RIM, 0.0, 0.122, -0.28 + s * 0.215, 0.642, 0.014, 0.017)
        k.box("lid-wall-" + side, "lid", "cherry", CASE, 0.0, 0.060, 0.28 + s * 0.216, 0.636, 0.046, 0.014)
        k.box("lid-rim-" + side, "lid", "cream", RIM, 0.0, 0.014, 0.28 + s * 0.215, 0.642, 0.014, 0.017)
    for end, s in ENDS:
        k.box("case-wall-" + end, "case", "cherry", CASE, s * 0.626, 0.064, -0.28, 0.014, 0.056, 0.222)
        k.box("case-rim-" + end, "case", "cream", RIM, s * 0.628, 0.122, -0.28, 0.017, 0.014, 0.230)
        k.box("lid-wall-" + end, "lid", "cherry", CASE, s * 0.626, 0.060, 0.28, 0.014, 0.046, 0.222)
        k.box("lid-rim-" + end, "lid", "cream", RIM, s * 0.628, 0.014, 0.28, 0.017, 0.014, 0.230)
        k.box("case-handle-" + end, "case", "sky", ZINC, s * 0.639, 0.066, -0.28, 0.008, 0.040, 0.090)
        k.box("case-latch-" + end, "case", "sky", ZINC, s * 0.400, 0.092, -0.508, 0.066, 0.036, 0.007)
        for side, t in SIDES:
            k.bead("case-corner-%s-%s" % (side, end), "case", "sky", ZINC, (s * 0.611, 0.036, -0.28 + t * 0.196), (0.037, 0.036, 0.037))
            if (side, end) != ("rear", "r"):
                k.bead("lid-corner-%s-%s" % (side, end), "lid", "sky", ZINC, (s * 0.611, 0.088, 0.28 + t * 0.196), (0.037, 0.036, 0.037))
    k.bead("case-sticker", "case", "grass", TAPE, (-0.200, 0.062, -0.5095), (0.090, 0.036, 0.004))
    k.box("case-label", "case", "cream", TAPE, 0.200, 0.066, -0.509, 0.072, 0.030, 0.004)
    k.bend("lead-l", "case", "ink", CABLE, [(-0.480, 0.052, -0.100, 0.013), (-0.280, 0.052, -0.112, 0.013), (-0.090, 0.052, -0.098, 0.013)], sagittal=False)
    k.bend("lead-r", "case", "ink", CABLE, [(0.480, 0.052, -0.100, 0.013), (0.290, 0.052, -0.108, 0.013), (0.090, 0.052, -0.098, 0.013)], sagittal=False)

    for (d, x), (_, a) in zip(DISCS, PIVOTS):
        deck, platter, arm = "deck-" + d, "platter-" + d, "arm-" + d
        k.box("cabinet-" + d, deck, "cream", DECK, x + 0.0405, 0.085, -0.318, 0.2230, 0.048, 0.1720)
        k.egg("disc-" + d, platter, "sky", PLATTER, "y", [(0.128, x, 0.158, 0.158), (0.135, x, 0.168, 0.168), (0.146, x, 0.168, 0.168), (0.152, x, 0.159, 0.159)], cz=-0.3105)
        k.egg("mat-" + d, platter, "ink", FELT, "y", [(0.148, x, 0.131, 0.131), (0.152, x, 0.133, 0.133), (0.157, x, 0.129, 0.129)], cz=-0.3105)
        smile(k, "mouth-" + d, platter, "cream", x, 0.155, -0.3105, 0.080, 0.013)
        k.bead("eye-%s-1" % d, platter, "cream", FELT, (x - 0.050, 0.156, -0.255), (0.025, 0.006, 0.034))
        k.egg("tower-" + d, deck, "sky", ARM, "y", [(0.126, a, 0.040, 0.040), (0.146, a, 0.040, 0.040), (0.156, a, 0.028, 0.028), (0.172, a, 0.026, 0.026)], cz=-0.2095)
        k.bar("tube-" + d, arm, "sky", ARM, (a, 0.190, -0.2095), (a, 0.190, -0.420), 0.016, 0.013)
        k.egg("counterweight-" + d, arm, "shade", ARM, "z", [(-0.204, a, 0.023, 0.020), (-0.194, a, 0.030, 0.024), (-0.160, a, 0.030, 0.024), (-0.150, a, 0.023, 0.020)], cz=0.188)
        k.box("headshell-" + d, arm, "sunflower", ARM, a, 0.190, -0.436, 0.024, 0.018, 0.038)
        button(k, "start-" + d, deck, "cherry", DECK, x - 0.144, 0.134, -0.4300, 0.033, 0.026)
    k.bead("eye-r-2", "platter-r", "cream", FELT, (0.4145, 0.156, -0.255), (0.025, 0.006, 0.034))
    button(k, "adapter", "deck-l", "sky", PLATTER, -0.5880, 0.133, -0.1860, 0.027, 0.016)
    k.bead("seat", "deck-r", "ink", DECK, (0.2220, 0.133, -0.1860), (0.025, 0.005, 0.025))

    k.box("mixer", "mixer", "grass", STEEL, 0.0, 0.078, -0.3115, 0.158, 0.052, 0.182)
    for i, x in enumerate((-0.110, -0.047, 0.016)):
        for j, (z, sw) in enumerate(((-0.262, "cherry"), (-0.325, "cream"))):
            if (i, j) == (2, 1):
                k.bead("bare-shaft", "mixer", "ink", KNOB, (x, 0.134, z), (0.013, 0.012, 0.013))
            else:
                button(k, "knob-%d-%d" % (i + 1, j + 1), "mixer", sw, KNOB, x, 0.130, z, 0.026, 0.026)
    k.box("fader-1", "mixer", "cherry", KNOB, -0.110, 0.140, -0.385, 0.025, 0.013, 0.016)
    k.box("fader-2", "mixer", "cherry", KNOB, -0.047, 0.140, -0.408, 0.025, 0.013, 0.016)
    k.box("fader-3", "mixer", "cherry", KNOB, 0.016, 0.140, -0.392, 0.025, 0.013, 0.016)
    button(k, "master-1", "mixer", "sunflower", KNOB, 0.102, 0.130, -0.272, 0.037, 0.030)
    button(k, "master-2", "mixer", "sunflower", KNOB, 0.102, 0.130, -0.362, 0.037, 0.030)
    k.bar("crossfader-slot", "mixer", "ink", STEEL, (-0.075, 0.130, -0.462), (0.100, 0.130, -0.462), 0.009)
    button(k, "crossfader", "mixer", "cream", KNOB, 0.018, 0.133, -0.462, 0.028, 0.032)
    for end, s in ENDS:
        k.egg("pad-" + end, "phones", "ink", LEATHER, "y", [(0.131, s * 0.076, 0.044, 0.044), (0.138, s * 0.076, 0.052, 0.052), (0.148, s * 0.076, 0.052, 0.052), (0.153, s * 0.076, 0.046, 0.046)], cz=-0.172)
        k.egg("shell-" + end, "phones", "sunflower", SHELL, "y", [(0.150, s * 0.076, 0.044, 0.044), (0.162, s * 0.076, 0.045, 0.045), (0.174, s * 0.076, 0.036, 0.036), (0.180, s * 0.076, 0.022, 0.022)], cz=-0.172)
    k.bend("band", "phones", "cherry", LEATHER, [(0.084, 0.154, -0.142, 0.013), (0.074, 0.154, -0.112, 0.015), (0.044, 0.154, -0.088, 0.018), (0.0, 0.154, -0.080, 0.019), (-0.044, 0.154, -0.088, 0.018), (-0.074, 0.154, -0.112, 0.015), (-0.084, 0.154, -0.142, 0.013)], sagittal=False)

    sheet(k, "lid-top", "lid", "cherry", CASE, 0.1055, 0.28, 0.641, 0.0095, 0.227)
    sheet(k, "lid-lining", "lid", "shade", FOAM, 0.089, 0.28, 0.614, 0.010, 0.204)
    k.egg("lid-tape", "lid", "cream", TAPE, "x", [(0.232, 0.115, 0.003, 0.028), (0.250, 0.115, 0.004, 0.038), (0.420, 0.115, 0.004, 0.036), (0.438, 0.115, 0.003, 0.022)], exponent=5, cz=0.132)
    k.bead("lid-sticker", "lid", "grass", TAPE, (-0.190, 0.115, 0.160), (0.088, 0.004, 0.058))
    k.bar("lid-scratch-1", "lid", "cream", CASE, (-0.330, 0.113, 0.405), (-0.150, 0.113, 0.432), 0.009, 0.015)

    k.wheel("lock-disc", "stand", "sky", STAND, (0.0, 0.182, 0.325), 0.056, 0.056, 0.013)
    k.bead("pull-knob", "stand", "cherry", KNOB, (0.0, 0.182, 0.226), (0.028, 0.028, 0.022))
    for x, s in CROSS:
        w = s * 0.0175
        k.own_rope(x + "-tube", x, "sunflower", STAND, (-0.460, 0.0, 0.0), (0.460, 0.0, 0.0), 0.019)
        k.own_rope(x + "-foot", x, "sunflower", STAND, (-0.478, s * 0.005, w - 0.085), (-0.478, s * 0.005, w + 0.085), 0.018)
        k.own_rope(x + "-top", x, "ink", TREAD, (0.478, s * -0.006, w - 0.157), (0.478, s * -0.006, w + 0.157), 0.022)
        for end, t in ENDS:
            k.own_rope("%s-cap-%s" % (x, end), x, "ink", TREAD, (-0.478, s * 0.006, w + t * 0.115), (-0.478, s * 0.006, w + t * 0.156), 0.023)
    return (
        text("The toy: two cream decks with grinning black discs, a green mixer with fat buttons between them, all in a red tray with a cream lip; the yellow X rides on the red lid.", "Das Spielzeug: zwei cremefarbene Spieler mit grinsenden schwarzen Scheiben, dazwischen ein grünes Pult mit dicken Knöpfen, alles in einer roten Wanne mit cremefarbener Lippe; das gelbe X reitet auf dem roten Deckel."),
        text("Tonearm 26 to 32 mm, knobs 52 mm, master knobs 74 mm, rim 34 mm, corner balls 74 mm, stand hoses 38 mm; pen 0.05 (0.125 mm contour).", "Tonarm 26 bis 32 mm, Knöpfe 52 mm, Summenknöpfe 74 mm, Randprofil 34 mm, Kugelecken 74 mm, Schläuche des Ständers 38 mm; Stift 0,05 (0,125 mm Kontur)."),
        text("Two knob rows for four, two master knobs for three, one black hose for bar and sleeves on top of each stand arm. Traces of use: the pale crossfader knob, the bare shaft, the empty adapter seat, the lost eye, the missing lid ball, tape, sticker and one scratch.", "Zwei Knopfreihen für vier, zwei Summenknöpfe für drei, ein schwarzer Schlauch für Querrohr und Hülsen oben an jedem Ständerarm. Gebrauchsspuren: der helle Crossfaderknopf, die blanke Achse, der leere Adapterplatz, das verlorene Auge, die fehlende Deckelkugel, Klebeband, Aufkleber und ein Kratzer."),
        text("Noses, cartridges, arm rests, target lights, pitch faders, fader slots, dividers, grips, lid latches, dent, scuff, torn sticker, headphone lead.", "Nasen, Tonabnehmer, Armstützen, Stiftlampen, Pitchregler, Faderschlitze, Trennwände, Griffe, Deckelverschlüsse, Delle, Schramme, abgerissener Aufkleber, Kopfhörerkabel."),
    )


def pictogram(k):
    k.pen = 0.04
    sheet(k, "case-floor", "case", "shade", FOAM, 0.026, -0.28, 0.620, 0.018, 0.208)
    for side, s in SIDES:
        k.box("case-wall-" + side, "case", "cherry", CASE, 0.0, 0.056, -0.28 + s * 0.206, 0.632, 0.048, 0.022)
        k.box("case-rim-" + side, "case", "cream", RIM, 0.0, 0.114, -0.28 + s * 0.204, 0.642, 0.022, 0.026)
        k.box("lid-wall-" + side, "lid", "cherry", CASE, 0.0, 0.056, 0.28 + s * 0.206, 0.637, 0.054, 0.022)
    for end, s in ENDS:
        k.box("case-wall-" + end, "case", "cherry", CASE, s * 0.614, 0.056, -0.28, 0.022, 0.048, 0.218)
        k.box("case-rim-" + end, "case", "cream", RIM, s * 0.619, 0.114, -0.28, 0.026, 0.022, 0.227)
        k.box("lid-wall-" + end, "lid", "cherry", CASE, s * 0.618, 0.056, 0.28, 0.022, 0.054, 0.222)
        for side, t in SIDES:
            k.bead("case-corner-%s-%s" % (side, end), "case", "sky", ZINC, (s * 0.598, 0.047, -0.28 + t * 0.183), (0.050, 0.047, 0.050))
            if (side, end) != ("rear", "r"):
                k.bead("lid-corner-%s-%s" % (side, end), "lid", "sky", ZINC, (s * 0.598, 0.078, 0.28 + t * 0.183), (0.050, 0.047, 0.050))
    k.bead("case-sticker", "case", "grass", TAPE, (-0.215, 0.050, -0.509), (0.125, 0.034, 0.005))
    k.bar("lead", "case", "ink", CABLE, (-0.480, 0.060, -0.112), (0.480, 0.060, -0.112), 0.018)

    for (d, x), (_, a) in zip(DISCS, PIVOTS):
        deck, platter, arm = "deck-" + d, "platter-" + d, "arm-" + d
        k.box("cabinet-" + d, deck, "cream", DECK, x + 0.0405, 0.085, -0.316, 0.2190, 0.050, 0.1680)
        k.egg("disc-" + d, platter, "sky", PLATTER, "y", [(0.128, x, 0.156, 0.156), (0.138, x, 0.170, 0.170), (0.150, x, 0.168, 0.168), (0.156, x, 0.158, 0.158)], cz=-0.3105)
        k.egg("mat-" + d, platter, "ink", FELT, "y", [(0.150, x, 0.120, 0.120), (0.156, x, 0.122, 0.122), (0.162, x, 0.116, 0.116)], cz=-0.3105)
        smile(k, "mouth-" + d, platter, "cream", x, 0.160, -0.3105, 0.060, 0.022, 192, 348)
        k.bead("eye-%s-1" % d, platter, "cream", FELT, (x - 0.046, 0.162, -0.262), (0.034, 0.010, 0.036))
        k.bar("tube-" + d, arm, "sky", ARM, (a + 0.006, 0.188, -0.200), (a + 0.006, 0.188, -0.392), 0.028, 0.024)
        k.box("counterweight-" + d, arm, "shade", ARM, a + 0.004, 0.188, -0.180, 0.044, 0.030, 0.028)
        k.box("headshell-" + d, arm, "sunflower", ARM, a + 0.004, 0.188, -0.430, 0.040, 0.030, 0.044)
    k.bead("eye-r-2", "platter-r", "cream", FELT, (0.4105, 0.162, -0.262), (0.034, 0.010, 0.036))

    k.box("mixer", "mixer", "grass", STEEL, 0.0, 0.080, -0.3115, 0.160, 0.054, 0.176)
    button(k, "knob-1", "mixer", "cherry", KNOB, -0.076, 0.132, -0.316, 0.056, 0.026)
    button(k, "knob-2", "mixer", "cherry", KNOB, 0.076, 0.132, -0.316, 0.056, 0.026)
    button(k, "crossfader", "mixer", "cream", KNOB, 0.020, 0.132, -0.426, 0.050, 0.034)
    for end, s in ENDS:
        k.egg("shell-" + end, "phones", "sunflower", SHELL, "y", [(0.130, s * 0.078, 0.048, 0.048), (0.142, s * 0.078, 0.056, 0.056), (0.166, s * 0.078, 0.052, 0.052), (0.180, s * 0.078, 0.032, 0.032)], cz=-0.192)
    k.bend("band", "phones", "cherry", LEATHER, [(0.092, 0.150, -0.160, 0.018), (0.080, 0.150, -0.126, 0.020), (0.046, 0.150, -0.105, 0.022), (0.0, 0.150, -0.098, 0.022), (-0.046, 0.150, -0.105, 0.022), (-0.080, 0.150, -0.126, 0.020), (-0.092, 0.150, -0.160, 0.018)], sagittal=False)

    sheet(k, "lid-top", "lid", "cherry", CASE, 0.103, 0.28, 0.637, 0.012, 0.226)
    sheet(k, "lid-lining", "lid", "shade", FOAM, 0.083, 0.28, 0.600, 0.010, 0.190)
    k.box("lid-tape", "lid", "cream", TAPE, 0.300, 0.115, 0.138, 0.120, 0.005, 0.046)
    k.bead("lid-sticker", "lid", "grass", TAPE, (-0.200, 0.115, 0.154), (0.110, 0.005, 0.066))

    k.wheel("lock-disc", "stand", "sky", STAND, (0.0, 0.182, 0.335), 0.064, 0.064, 0.022)
    for x, s in CROSS:
        w = s * 0.0175
        k.own_rope(x + "-tube", x, "sunflower", STAND, (-0.450, s * 0.006, 0.0), (0.450, s * -0.006, 0.0), 0.027)
        k.own_rope(x + "-foot", x, "sunflower", STAND, (-0.474, s * 0.012, w - 0.150), (-0.474, s * 0.012, w + 0.150), 0.029)
        k.own_rope(x + "-top", x, "ink", TREAD, (0.474, s * -0.013, w - 0.150), (0.474, s * -0.013, w + 0.150), 0.029)
    return (
        text("The pictogram: two black grins on cream cushions left and right of a green sweet box, in a red tray with a thick cream lip; the red lid beside it wears a yellow bow tie.", "Das Piktogramm: zwei schwarze Grinser auf cremefarbenen Kissen links und rechts einer grünen Bonbonschachtel, in einer roten Wanne mit dicker cremefarbener Lippe; der rote Deckel daneben trägt eine gelbe Fliege."),
        text("Tonearm 48 to 56 mm, headshell 80 mm, knobs 112 mm, ear cups 112 mm, rim 52 mm, corner balls 100 mm, stand hoses 54 mm; pen 0.04 (0.1 mm contour).", "Tonarm 48 bis 56 mm, Tonkopf 80 mm, Knöpfe 112 mm, Hörmuscheln 112 mm, Randprofil 52 mm, Kugelecken 100 mm, Schläuche des Ständers 54 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("Two knobs and the crossfader stand for all controls, one hose for both leads, one hose per stand bar, black on top. Traces of use: the pale crossfader knob, the lost eye, the missing lid ball, tape and stickers.", "Zwei Knöpfe und der Crossfader stehen für alle Regler, ein Schlauch für beide Kabel, ein Schlauch je Querrohr, oben schwarz. Gebrauchsspuren: der helle Crossfaderknopf, das verlorene Auge, die fehlende Deckelkugel, Klebeband und Aufkleber."),
        text("Start buttons, adapter and its seat, towers, fader caps, ear pads, handles, latches, lid rim, label, scratch, pull knob.", "Starttasten, Adapter und sein Platz, Lagertürme, Faderkappen, Ohrpolster, Griffe, Verschlüsse, Randprofil des Deckels, Etikett, Kratzer, Ziehknopf."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("tray", "case", "cherry", CASE, 0.0, 0.058, -0.28, 0.644, 0.054, 0.230)
    for end, s in ENDS:
        for side, t in SIDES:
            k.bead("case-corner-%s-%s" % (side, end), "case", "sky", ZINC, (s * 0.588, 0.062, -0.28 + t * 0.173), (0.065, 0.062, 0.065))
            if (side, end) != ("rear", "r"):
                k.bead("lid-corner-%s-%s" % (side, end), "lid", "sky", ZINC, (s * 0.588, 0.062, 0.28 + t * 0.173), (0.065, 0.062, 0.065))

    for (d, x), (_, a) in zip(DISCS, PIVOTS):
        deck, platter, arm = "deck-" + d, "platter-" + d, "arm-" + d
        k.box("cabinet-" + d, deck, "cream", DECK, x + 0.0405, 0.095, -0.308, 0.2150, 0.040, 0.1800)
        k.egg("mat-" + d, platter, "ink", FELT, "y", [(0.128, x - 0.012, 0.112, 0.112), (0.138, x - 0.012, 0.126, 0.126), (0.146, x - 0.012, 0.124, 0.124), (0.152, x - 0.012, 0.110, 0.110)], cz=-0.3105)
        k.bead("eye-%s-1" % d, platter, "cream", FELT, (x - 0.050, 0.152, -0.274), (0.062, 0.012, 0.062))
        k.bar("tube-" + d, arm, "sky", ARM, (a + 0.008, 0.180, -0.204), (a + 0.008, 0.180, -0.412), 0.042, 0.038)

    k.box("mixer", "mixer", "grass", STEEL, 0.0, 0.092, -0.308, 0.156, 0.044, 0.180)
    button(k, "crossfader", "mixer", "cream", KNOB, 0.010, 0.134, -0.400, 0.074, 0.026)
    k.box("shell", "phones", "sunflower", SHELL, 0.0, 0.148, -0.204, 0.125, 0.022, 0.064)

    k.box("lid", "lid", "cherry", CASE, 0.0, 0.0575, 0.28, 0.644, 0.0575, 0.230)
    k.bead("lid-sticker", "lid", "grass", TAPE, (-0.200, 0.114, 0.140), (0.140, 0.008, 0.075))

    k.wheel("lock-disc", "stand", "sky", STAND, (0.0, 0.182, 0.352), 0.066, 0.066, 0.040)
    for x, s in CROSS:
        w = s * 0.0175
        k.own_rope(x + "-tube", x, "sunflower", STAND, (-0.430, s * 0.022, 0.0), (0.430, s * -0.022, 0.0), 0.040)
        k.own_rope(x + "-foot", x, "sunflower", STAND, (-0.462, s * 0.021, w - 0.140), (-0.462, s * 0.021, w + 0.140), 0.036)
        k.own_rope(x + "-top", x, "ink", TREAD, (0.462, s * -0.021, w - 0.140), (0.462, s * -0.021, w + 0.140), 0.036)
    return (
        text("The confetti: two googly black eyes on cream in a red bar, a green stamp between them, a yellow bow on the red bar behind.", "Das Konfetti: zwei schwarze Glupschaugen auf Creme in einem roten Riegel, dazwischen eine grüne Marke, auf dem roten Riegel dahinter eine gelbe Schleife."),
        text("Tonearm 76 to 84 mm, glint of the eye 124 mm, crossfader knob 148 mm, corner balls 130 mm, stand hoses 80 mm; pen 0.04, the thinnest that prints (0.1 mm contour).", "Tonarm 76 bis 84 mm, Glanzpunkt des Auges 124 mm, Crossfaderknopf 148 mm, Kugelecken 130 mm, Schläuche des Ständers 80 mm; Stift 0,04, der dünnste druckbare (0,1 mm Kontur)."),
        text("Tray and lid are closed soap bars, each platter is one black disc whose cream glint shows the spin, the headphones are one yellow bar. Traces of use: the pale crossfader knob, the missing lid ball, the sticker.", "Wanne und Deckel sind geschlossene Seifenstücke, jeder Teller ist eine schwarze Scheibe, deren cremefarbener Glanzpunkt die Drehung zeigt, der Kopfhörer ist ein gelber Riegel. Gebrauchsspuren: der helle Crossfaderknopf, die fehlende Deckelkugel, der Aufkleber."),
        text("Smile, leads, platter rim, counterweight, headshell, knobs, headband, case rim, tape.", "Lächeln, Kabel, Tellerrand, Gegengewicht, Tonkopf, Knöpfe, Kopfbügel, Randprofil, Klebeband."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    nearest(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
