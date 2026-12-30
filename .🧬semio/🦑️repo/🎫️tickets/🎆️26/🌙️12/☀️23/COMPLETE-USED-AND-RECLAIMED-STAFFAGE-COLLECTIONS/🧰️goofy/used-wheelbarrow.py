"""🛒 Goofy used wheelbarrow: every number placed by hand (rest-pose metres: ahead, up, left; the wheel is ahead, the dent on the right, −left).

Usage: python3 used-wheelbarrow.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-wheelbarrow.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-wheelbarrow"
ZINC, PAINT, RUBBER, RIM, GRIP = "steel-tray-weathered", "steel-frame-painted", "tyre-rubber", "steel-rim-painted", "grip-pvc-taped"


def character(k):
    k.pen = 0.12
    k.wheel("tyre", "wheel", "ink", RUBBER, (0.45, 0.2, 0.0), 0.2, 0.2, 0.06)
    k.wheel("hub", "wheel", "sunflower", RIM, (0.45, 0.2, 0.0), 0.1, 0.1, 0.066)
    k.bead("valve", "wheel", "cream", RIM, (0.515, 0.232, -0.068), (0.02, 0.02, 0.006))
    k.bar("axle", "axle", "shade", PAINT, (0.45, 0.2, -0.125), (0.45, 0.2, 0.125), 0.018)
    k.bead("nut-r", "axle", "cream", PAINT, (0.45, 0.2, -0.137), (0.026, 0.026, 0.02))
    k.bead("nut-l", "axle", "cream", PAINT, (0.45, 0.2, 0.137), (0.026, 0.026, 0.02))
    k.egg("tray-body", "tray", "sky", ZINC, "y", [(0.35, 0.2525, 0.0525, 0.13), (0.39, 0.2225, 0.1325, 0.19), (0.43, 0.195, 0.215, 0.235), (0.47, 0.17, 0.29, 0.27), (0.53, 0.1925, 0.3475, 0.295), (0.60, 0.2225, 0.4075, 0.305), (0.655, 0.2475, 0.4525, 0.31)], exponent=4)
    k.egg("tray-rim", "tray", "cream", ZINC, "y", [(0.632, 0.2475, 0.4525, 0.31), (0.644, 0.2525, 0.4675, 0.335), (0.668, 0.2525, 0.4675, 0.335), (0.678, 0.2525, 0.455, 0.322)], exponent=4)
    k.egg("tray-well", "tray", "shade", ZINC, "y", [(0.679, 0.2525, 0.4125, 0.28), (0.684, 0.2525, 0.4125, 0.28)], exponent=4)
    k.bead("crust", "tray", "cherry", ZINC, (0.33, 0.687, 0.05), (0.11, 0.003, 0.085))
    k.bar("bent-lip", "tray", "cream", ZINC, (0.702, 0.660, -0.09), (0.714, 0.646, 0.07), 0.02)
    k.bead("dent", "tray", "shade", ZINC, (0.15, 0.585, -0.305), (0.075, 0.04, 0.008))
    k.bead("rust-run-1", "tray", "cherry", ZINC, (0.50, 0.60, -0.291), (0.028, 0.045, 0.007))
    k.bead("rust-run-2", "tray", "cherry", ZINC, (-0.02, 0.605, -0.299), (0.022, 0.036, 0.007))
    k.bend("handle-r", "chassis", "grass", PAINT, [(-0.62, 0.560, -0.285, 0.024), (-0.14, 0.445, -0.20, 0.024), (0.20, 0.322, -0.12, 0.024), (0.45, 0.2, -0.095, 0.024), (0.705, 0.255, -0.095, 0.024)])
    k.bend("handle-l", "chassis", "grass", PAINT, [(-0.62, 0.530, 0.30, 0.024), (-0.14, 0.445, 0.20, 0.024), (0.20, 0.322, 0.12, 0.024), (0.45, 0.2, 0.095, 0.024), (0.705, 0.255, 0.095, 0.024)])
    k.bar("bow-cross", "chassis", "grass", PAINT, (0.705, 0.255, -0.095), (0.705, 0.255, 0.095), 0.024)
    k.bend("leg-r", "chassis", "grass", PAINT, [(-0.13, 0.44, -0.205, 0.022), (-0.22, 0.022, -0.30, 0.022), (-0.06, 0.022, -0.30, 0.022), (0.06, 0.37, -0.155, 0.022)])
    k.bend("leg-l", "chassis", "grass", PAINT, [(-0.13, 0.44, 0.205, 0.022), (-0.22, 0.022, 0.30, 0.022), (-0.06, 0.022, 0.30, 0.022), (0.06, 0.37, 0.155, 0.022)])
    k.bar("strut-r", "chassis", "grass", PAINT, (0.70, 0.255, -0.095), (0.575, 0.56, -0.17), 0.02)
    k.bar("strut-l", "chassis", "grass", PAINT, (0.70, 0.255, 0.095), (0.575, 0.56, 0.17), 0.02)
    k.bar("brace-r", "chassis", "shade", PAINT, (-0.195, 0.14, -0.273), (-0.195, 0.10, 0.0), 0.016)
    k.bar("brace-l", "chassis", "shade", PAINT, (-0.195, 0.10, 0.0), (-0.195, 0.14, 0.273), 0.016)
    k.bar("grip-r", "chassis", "cherry", GRIP, (-0.60, 0.555, -0.285), (-0.70, 0.579, -0.29), 0.034)
    k.bar("grip-l", "chassis", "cherry", GRIP, (-0.60, 0.527, 0.30), (-0.70, 0.537, 0.30), 0.034)
    k.bead("tape-r", "chassis", "cream", GRIP, (-0.625, 0.561, -0.286), (0.018, 0.039, 0.039))
    k.bead("tape-l", "chassis", "cream", GRIP, (-0.655, 0.533, 0.30), (0.032, 0.041, 0.041))
    k.near["hub"]["e"] = 0.002
    k.near["tray-rim"].update(e=0.002, f=0.1)
    k.near["valve"]["e"] = 0.003
    return (
        text("The character: a deep blue tub with a pale rolled rim and a cocoa well, hanging as a wedge over one fat ink tyre with a yellow hub, on a fat green tube frame with two leg bows, a nose bow ahead of the tyre and two long handles with red grips.", "Die Figur: eine tiefe blaue Wanne mit hellem Rollrand und kakaobrauner Mulde, als Keil über einem dicken tintenschwarzen Reifen mit gelber Nabe, auf einem dicken grünen Rohrgestell mit zwei Beinbügeln, einem Nasenbügel vor dem Reifen und zwei langen Holmen mit roten Griffen."),
        text("Frame tubes 48 mm thick instead of 32 mm, legs 44 mm instead of 27 mm, struts 40 mm instead of 25 mm, brace rod 32 mm; tyre 120 mm wide instead of 100 mm, hub 200 mm across and 12 mm proud of the tyre; grips 68 mm thick, the tape wad on the left 82 mm; the rim roll 46 mm high and 25 mm wider than the tub. The outer box is the realistic one. The thin pen (0.3 mm contour) is set by hand so that the tubes keep their green.", "Gestellrohre 48 mm dick statt 32 mm, Beine 44 mm statt 27 mm, Streben 40 mm statt 25 mm, Spannstab 32 mm; Reifen 120 mm breit statt 100 mm, Nabe 200 mm gross und 12 mm über den Reifen vorstehend; Griffe 68 mm dick, der Klebebandwulst links 82 mm; der Rollrand 46 mm hoch und 25 mm breiter als die Wanne. Die Hülle ist die realistische. Der dünne Stift (0,3 mm Kontur) ist von Hand gesetzt, damit die Rohre ihr Grün behalten."),
        text("The hollow tray is a closed tub with a flat cocoa well on its rim; rim, tyre and hub are plain discs, each handle with its nose is one bent hose, each leg one bow. Traces of use: the rust crust on the floor of the well, the cocoa dent in the right wall, two rust runs under the rim, the bent front lip, the left handle bent down and out with its fat tape wad, a thin tape band on the right grip, the bowed brace rod.", "Die hohle Mulde ist eine geschlossene Wanne mit flacher kakaobrauner Mulde auf dem Rand; Felge, Reifen und Nabe sind schlichte Scheiben, jeder Holm mit Nase ist ein gebogener Schlauch, jedes Bein ein Bügel. Gebrauchsspuren: die Rostkruste am Muldenboden, die kakaobraune Delle in der rechten Wand, zwei Rostläufe unter dem Rand, die verbogene Vorderlippe, der nach unten und aussen gebogene linke Holm mit dickem Klebebandwulst, ein dünnes Band am rechten Griff, der durchgebogene Spannstab."),
        text("Brackets, bolts, tyre tread, rim circles, corner creases of the tray; the stipple of rust stays in the material.", "Laschen, Schrauben, Reifenprofil, Felgenkreise, Eckfalten der Mulde; die Rostsprenkel bleiben im Material."),
    )


def toy(k):
    k.pen = 0.08
    k.wheel("tyre", "wheel", "ink", RUBBER, (0.45, 0.2, 0.0), 0.2, 0.2, 0.064)
    k.wheel("hub", "wheel", "sunflower", RIM, (0.45, 0.2, 0.0), 0.105, 0.105, 0.071)
    k.bar("axle", "axle", "shade", PAINT, (0.45, 0.2, -0.13), (0.45, 0.2, 0.13), 0.024)
    k.egg("tray-body", "tray", "sky", ZINC, "y", [(0.35, 0.25, 0.06, 0.14), (0.40, 0.215, 0.15, 0.205), (0.47, 0.17, 0.29, 0.27), (0.53, 0.1925, 0.3475, 0.295), (0.60, 0.2225, 0.4075, 0.305), (0.655, 0.2475, 0.4525, 0.31)], exponent=4)
    k.egg("tray-rim", "tray", "cream", ZINC, "y", [(0.628, 0.2475, 0.4525, 0.31), (0.641, 0.2525, 0.4675, 0.335), (0.668, 0.2525, 0.4675, 0.335), (0.678, 0.2525, 0.455, 0.32)], exponent=4)
    k.egg("tray-well", "tray", "shade", ZINC, "y", [(0.679, 0.2525, 0.41, 0.275), (0.684, 0.2525, 0.41, 0.275)], exponent=4)
    k.bead("crust", "tray", "cherry", ZINC, (0.33, 0.687, 0.045), (0.12, 0.003, 0.09))
    k.bead("dent", "tray", "shade", ZINC, (0.15, 0.585, -0.305), (0.085, 0.042, 0.008))
    k.bend("handle-r", "chassis", "grass", PAINT, [(-0.61, 0.558, -0.283, 0.028), (-0.14, 0.44, -0.20, 0.028), (0.20, 0.318, -0.125, 0.028), (0.45, 0.2, -0.102, 0.028), (0.70, 0.255, -0.102, 0.028)])
    k.bend("handle-l", "chassis", "grass", PAINT, [(-0.61, 0.525, 0.297, 0.028), (-0.14, 0.44, 0.20, 0.028), (0.20, 0.318, 0.125, 0.028), (0.45, 0.2, 0.102, 0.028), (0.70, 0.255, 0.102, 0.028)])
    k.bar("bow-cross", "chassis", "grass", PAINT, (0.70, 0.255, -0.102), (0.70, 0.255, 0.102), 0.028)
    k.bend("leg-r", "chassis", "grass", PAINT, [(-0.13, 0.435, -0.205, 0.026), (-0.22, 0.026, -0.30, 0.026), (-0.06, 0.026, -0.30, 0.026), (0.06, 0.365, -0.155, 0.026)])
    k.bend("leg-l", "chassis", "grass", PAINT, [(-0.13, 0.435, 0.205, 0.026), (-0.22, 0.026, 0.30, 0.026), (-0.06, 0.026, 0.30, 0.026), (0.06, 0.365, 0.155, 0.026)])
    k.bar("strut-r", "chassis", "grass", PAINT, (0.70, 0.255, -0.102), (0.575, 0.56, -0.17), 0.024)
    k.bar("strut-l", "chassis", "grass", PAINT, (0.70, 0.255, 0.102), (0.575, 0.56, 0.17), 0.024)
    k.bar("grip-r", "chassis", "cherry", GRIP, (-0.60, 0.555, -0.283), (-0.695, 0.578, -0.288), 0.037)
    k.bar("grip-l", "chassis", "cherry", GRIP, (-0.60, 0.524, 0.297), (-0.695, 0.534, 0.297), 0.037)
    k.bead("tape-l", "chassis", "cream", GRIP, (-0.65, 0.53, 0.297), (0.036, 0.044, 0.044))
    k.near["hub"]["e"] = 0.002
    k.near["tray-rim"].update(e=0.002, f=0.1)
    return (
        text("The toy: the blue tub with pale rim and cocoa well over the fat ink tyre with yellow hub, the green frame with two leg bows, nose bow and struts, two handles with red grips.", "Das Spielzeug: die blaue Wanne mit hellem Rand und kakaobrauner Mulde über dem dicken tintenschwarzen Reifen mit gelber Nabe, das grüne Gestell mit zwei Beinbügeln, Nasenbügel und Streben, zwei Holme mit roten Griffen."),
        text("Tubes 56 mm thick (1.15 times the 1:50 tube), legs 52 mm, struts and axle 48 mm, tyre 128 mm wide, hub 210 mm, grips 74 mm, the tape wad 88 mm, so that every colour survives the 0.2 mm contour of the hand-set thin pen.", "Rohre 56 mm dick (1,15-mal das Rohr von 1:50), Beine 52 mm, Streben und Achse 48 mm, Reifen 128 mm breit, Nabe 210 mm, Griffe 74 mm, der Klebebandwulst 88 mm, damit jede Farbe die 0,2-mm-Kontur des von Hand gesetzten dünnen Stifts übersteht."),
        text("The tub has six sections instead of seven, the nuts are merged into the fattened axle. Traces of use: the rust crust in the well, the cocoa dent in the right wall, the left handle bent down and out with its fat tape wad.", "Die Wanne hat sechs statt sieben Schnitte, die Muttern sind mit der verdickten Achse verschmolzen. Gebrauchsspuren: die Rostkruste in der Mulde, die kakaobraune Delle in der rechten Wand, der nach unten und aussen gebogene linke Holm mit dickem Klebebandwulst."),
        text("Brace rod, nuts, valve, rust runs, bent lip, tape band on the right grip.", "Spannstab, Muttern, Ventil, Rostläufe, verbogene Lippe, Band am rechten Griff."),
    )


def pictogram(k):
    k.pen = 0.06
    k.wheel("tyre", "wheel", "ink", RUBBER, (0.45, 0.2, 0.0), 0.2, 0.2, 0.068)
    k.wheel("hub", "wheel", "sunflower", RIM, (0.45, 0.2, 0.0), 0.11, 0.11, 0.076)
    k.bar("axle", "axle", "shade", PAINT, (0.45, 0.2, -0.135), (0.45, 0.2, 0.135), 0.032)
    k.egg("tray-body", "tray", "sky", ZINC, "y", [(0.35, 0.25, 0.07, 0.15), (0.41, 0.21, 0.17, 0.22), (0.47, 0.17, 0.29, 0.27), (0.58, 0.215, 0.39, 0.30), (0.655, 0.2475, 0.45, 0.31)], exponent=4)
    k.egg("tray-rim", "tray", "cream", ZINC, "y", [(0.606, 0.2475, 0.44, 0.305), (0.622, 0.2525, 0.4675, 0.335), (0.667, 0.2525, 0.4675, 0.335), (0.678, 0.2525, 0.455, 0.32)], exponent=4)
    k.egg("tray-well", "tray", "shade", ZINC, "y", [(0.679, 0.2525, 0.395, 0.26), (0.684, 0.2525, 0.395, 0.26)], exponent=4)
    k.bead("crust", "tray", "cherry", ZINC, (0.32, 0.687, 0.04), (0.13, 0.003, 0.10))
    k.bend("handle-r", "chassis", "grass", PAINT, [(-0.60, 0.555, -0.278, 0.036), (-0.14, 0.432, -0.20, 0.036), (0.20, 0.31, -0.13, 0.036), (0.45, 0.2, -0.112, 0.036), (0.695, 0.262, -0.112, 0.036)])
    k.bend("handle-l", "chassis", "grass", PAINT, [(-0.60, 0.515, 0.29, 0.036), (-0.14, 0.432, 0.20, 0.036), (0.20, 0.31, 0.13, 0.036), (0.45, 0.2, 0.112, 0.036), (0.695, 0.262, 0.112, 0.036)])
    k.bar("bow-cross", "chassis", "grass", PAINT, (0.695, 0.262, -0.112), (0.695, 0.262, 0.112), 0.036)
    k.bar("leg-r", "chassis", "grass", PAINT, (-0.10, 0.42, -0.20), (-0.17, 0.036, -0.295), 0.036)
    k.bar("leg-l", "chassis", "grass", PAINT, (-0.10, 0.42, 0.20), (-0.17, 0.036, 0.295), 0.036)
    k.bar("grip-r", "chassis", "cherry", GRIP, (-0.60, 0.555, -0.278), (-0.685, 0.577, -0.283), 0.044)
    k.bar("grip-l", "chassis", "cherry", GRIP, (-0.60, 0.515, 0.29), (-0.685, 0.523, 0.29), 0.044)
    k.bead("tape-l", "chassis", "cream", GRIP, (-0.635, 0.519, 0.29), (0.04, 0.05, 0.05))
    k.near["hub"]["e"] = 0.002
    k.near["tray-rim"].update(e=0.002, f=0.1)
    return (
        text("The pictogram: the blue tub wedge with pale rim and cocoa well, the fat ink tyre with yellow hub, two green handles running into the nose bow, two green legs, two red grips.", "Das Piktogramm: der blaue Wannenkeil mit hellem Rand und kakaobrauner Mulde, der dicke tintenschwarze Reifen mit gelber Nabe, zwei grüne Holme bis in den Nasenbügel, zwei grüne Beine, zwei rote Griffe."),
        text("Tubes and legs 72 mm thick (1.5 times the 1:50 tube), axle 64 mm, tyre 136 mm wide, hub 220 mm, grips 88 mm, the tape wad 100 mm, the rim band 75 mm wide in plan; the hand-set thin pen draws a 0.15 mm contour.", "Rohre und Beine 72 mm dick (1,5-mal das Rohr von 1:50), Achse 64 mm, Reifen 136 mm breit, Nabe 220 mm, Griffe 88 mm, der Klebebandwulst 100 mm, das Randband im Grundriss 75 mm breit; der von Hand gesetzte dünne Stift zeichnet 0,15 mm Kontur."),
        text("The tub has five sections, each leg bow is one leaning post, the struts are merged into the fat handles. Traces of use: the rust crust in the well and the left handle bent down with its tape wad.", "Die Wanne hat fünf Schnitte, jeder Beinbügel ist ein schräger Pfosten, die Streben sind mit den dicken Holmen verschmolzen. Gebrauchsspuren: die Rostkruste in der Mulde und der nach unten gebogene linke Holm mit Klebebandwulst."),
        text("Struts, dent and every smaller part.", "Streben, Delle und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.wheel("tyre", "wheel", "ink", RUBBER, (0.45, 0.2, 0.0), 0.2, 0.2, 0.075)
    k.wheel("hub", "wheel", "sunflower", RIM, (0.45, 0.2, 0.0), 0.115, 0.115, 0.083)
    k.bar("axle", "axle", "shade", PAINT, (0.45, 0.2, -0.13), (0.45, 0.2, 0.13), 0.05)
    k.egg("tray-body", "tray", "sky", ZINC, "y", [(0.36, 0.24, 0.09, 0.17), (0.47, 0.17, 0.29, 0.27), (0.60, 0.2225, 0.40, 0.30), (0.65, 0.2475, 0.445, 0.305)], exponent=4)
    k.egg("tray-rim", "tray", "cream", ZINC, "y", [(0.562, 0.2475, 0.42, 0.295), (0.588, 0.2525, 0.4625, 0.335), (0.662, 0.2525, 0.4625, 0.335), (0.678, 0.2525, 0.45, 0.32)], exponent=4)
    k.egg("tray-well", "tray", "shade", ZINC, "y", [(0.679, 0.2525, 0.3575, 0.235), (0.684, 0.2525, 0.3575, 0.235)], exponent=4)
    k.bead("crust", "tray", "cherry", ZINC, (0.30, 0.687, 0.03), (0.15, 0.003, 0.115))
    k.bar("handle-r", "chassis", "grass", PAINT, (-0.57, 0.53, -0.265), (0.665, 0.27, -0.14), 0.055)
    k.bar("handle-l", "chassis", "grass", PAINT, (-0.57, 0.49, 0.275), (0.665, 0.27, 0.14), 0.055)
    k.bar("leg-r", "chassis", "grass", PAINT, (-0.10, 0.42, -0.21), (-0.16, 0.05, -0.285), 0.05)
    k.bar("leg-l", "chassis", "grass", PAINT, (-0.10, 0.42, 0.21), (-0.16, 0.05, 0.285), 0.05)
    k.bar("grip-r", "chassis", "cherry", GRIP, (-0.60, 0.539, -0.268), (-0.645, 0.552, -0.27), 0.065)
    k.bar("grip-l", "chassis", "cherry", GRIP, (-0.60, 0.499, 0.275), (-0.645, 0.50, 0.275), 0.065)
    k.near["hub"]["e"] = 0.002
    k.near["tray-rim"].update(e=0.002, f=0.1)
    return (
        text("The confetti: a blue tub wedge with a pale rim and a cocoa well with one red rust blot, an ink tyre with a yellow hub, two green handles with red ends and two green legs.", "Das Konfetti: ein blauer Wannenkeil mit hellem Rand und kakaobrauner Mulde mit einem roten Rostfleck, ein tintenschwarzer Reifen mit gelber Nabe, zwei grüne Holme mit roten Enden und zwei grüne Beine."),
        text("Handles 110 mm thick (2.3 times the 1:50 tube), legs and axle 100 mm, grips 130 mm, tyre 150 mm wide, hub 230 mm, the rim band 100 mm wide in plan and 116 mm high, the handles lifted to pass above the hub, the rust blot 0.30 by 0.23 m: every colour is at least twice the 0.1 mm contour of the thin pen.", "Holme 110 mm dick (2,3-mal das Rohr von 1:50), Beine und Achse 100 mm, Griffe 130 mm, Reifen 150 mm breit, Nabe 230 mm, das Randband im Grundriss 100 mm breit und 116 mm hoch, die Holme angehoben, damit sie über der Nabe laufen, der Rostfleck 0,30 mal 0,23 m: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("The tub has four sections, each handle is one straight hose from grip to nose, each leg one post, the nose bow is the two handle ends beside the tyre. Traces of use: the swollen rust crust in the well; the left handle still hangs 40 mm lower than the right.", "Die Wanne hat vier Schnitte, jeder Holm ist ein gerader Schlauch vom Griff zur Nase, jedes Bein ein Pfosten, der Nasenbügel sind die beiden Holmenden neben dem Reifen. Gebrauchsspuren: die geschwollene Rostkruste in der Mulde; der linke Holm hängt weiterhin 40 mm tiefer als der rechte."),
        text("Nose cross tube, tape wad and every smaller part.", "Nasenquerrohr, Klebebandwulst und alle kleineren Teile."),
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
