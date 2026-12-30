"""🔌 Goofy used e-bike charging pillar: every number placed by hand (rest-pose metres: ahead to the doors, up, left; the hinges are on the left, the locks on the right).

Usage: python3 used-ebike-charging-pillar.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-ebike-charging-pillar.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-ebike-charging-pillar"
STAINLESS, GALV, PANE, POLYMER, CONCRETE = "stainless", "steel-galv", "polycarbonate", "polymer", "concrete"
DOORS = (("service-door", 0.180), ("locker-door-1", 0.460), ("locker-door-2", 0.700), ("locker-door-3", 0.940), ("locker-door-4", 1.180))


def cap(k, rows):
    """🧢 The monopitch cap: rows of (ahead, centre height, half height, half width) from the back to the deep front fascia."""
    k.egg("roof", "pillar", "sky", STAINLESS, "x", rows, exponent=5)
    k.near["roof"].update(f=0.3)


def character(k):
    k.pen = 0.14
    k.box("foundation", "footing", "shade", CONCRETE, 0.0, -0.300, 0.0, 0.250, 0.300, 0.300)
    k.box("base-plate", "pillar", "sky", STAINLESS, 0.0, 0.018, 0.0, 0.150, 0.018, 0.230)
    for i, (x, z) in enumerate(((-0.090, -0.207), (0.090, -0.207), (-0.090, 0.207), (0.090, 0.207))):
        k.bead("anchor-nut-%d" % (i + 1), "pillar", "ink", STAINLESS, (x, 0.042, z), (0.018, 0.014, 0.018))
    k.box("shell", "pillar", "sky", STAINLESS, -0.005, 0.760, 0.0, 0.135, 0.745, 0.190)
    cap(k, [(-0.200, 1.512, 0.010, 0.190), (-0.185, 1.512, 0.018, 0.215), (0.000, 1.522, 0.030, 0.225), (0.160, 1.527, 0.046, 0.225), (0.200, 1.527, 0.046, 0.215), (0.215, 1.527, 0.030, 0.190)])
    k.box("display-bezel", "pillar", "ink", STAINLESS, 0.132, 1.405, 0.0, 0.004, 0.090, 0.140)
    k.box("display-pane", "pillar", "cream", PANE, 0.137, 1.405, 0.0, 0.003, 0.075, 0.120)
    k.bead("display-row-1", "pillar", "shade", PANE, (0.140, 1.453, -0.020), (0.003, 0.016, 0.080))
    k.bead("display-row-2", "pillar", "shade", PANE, (0.140, 1.405, 0.030), (0.003, 0.016, 0.050))
    k.bead("display-row-3", "pillar", "shade", PANE, (0.140, 1.357, -0.010), (0.003, 0.016, 0.065))
    for i, (bone, y) in enumerate(DOORS):
        half = 0.152 if i == 0 else 0.112
        k.box("opening-%d" % i, "pillar", "shade", STAINLESS, 0.130, y, -0.002, 0.003, half - 0.022, 0.146)
        if i:
            k.bead("socket-%d" % i, "pillar", "ink", POLYMER, (0.133, y - 0.020, 0.0), (0.0025, 0.036, 0.036))
        else:
            k.box("distribution-board", "pillar", "cream", POLYMER, 0.133, y - 0.020, 0.0, 0.0025, 0.085, 0.100)
        galv = i == 3
        k.box(bone, bone, "shade" if galv else "cream", GALV if galv else STAINLESS, 0.152, y, -0.002, 0.016, half, 0.166)
        k.bar(bone + "-hinge", bone, "ink", GALV if galv else STAINLESS, (0.150, y - half + 0.035, 0.176), (0.150, y + half - 0.035, 0.176), 0.011)
        if not galv:
            k.bead(bone + "-lock", bone, "ink", STAINLESS, (0.170, y, -0.135), (0.008, 0.020, 0.020))
    k.bead("key-wear-1", "locker-door-1", "shade", STAINLESS, (0.168, 0.460, -0.135), (0.004, 0.045, 0.045))
    k.bead("key-wear-2", "locker-door-2", "shade", STAINLESS, (0.168, 0.705, -0.130), (0.004, 0.050, 0.042))
    k.bead("key-wear-4", "locker-door-4", "shade", STAINLESS, (0.168, 1.175, -0.135), (0.004, 0.042, 0.048))
    k.bar("locker-door-3-hasp", "locker-door-3", "sky", GALV, (0.172, 0.945, -0.160), (0.172, 0.945, -0.095), 0.018)
    k.bead("padlock-shackle", "locker-door-3", "ink", GALV, (0.176, 0.922, -0.130), (0.008, 0.030, 0.028))
    k.box("padlock", "locker-door-3", "sunflower", GALV, 0.180, 0.890, -0.130, 0.014, 0.032, 0.036)
    k.bar("tag-1", "service-door", "ink", STAINLESS, (0.170, 0.285, 0.100), (0.170, 0.230, 0.000), 0.011)
    k.bar("tag-2", "service-door", "ink", STAINLESS, (0.170, 0.230, 0.000), (0.170, 0.278, -0.040), 0.011)
    k.bar("tag-3", "service-door", "ink", STAINLESS, (0.170, 0.278, -0.040), (0.170, 0.236, -0.090), 0.011)
    k.bead("tyre-scuff", "service-door", "shade", STAINLESS, (0.168, 0.090, 0.000), (0.004, 0.028, 0.100))
    k.bar("handlebar-scuff-1", "pillar", "cream", STAINLESS, (-0.070, 1.000, -0.184), (0.050, 1.020, -0.184), 0.016)
    k.bar("handlebar-scuff-2", "pillar", "cream", STAINLESS, (-0.040, 0.950, -0.184), (0.070, 0.962, -0.184), 0.016)
    k.bar("pedal-scratch-1", "pillar", "cream", STAINLESS, (-0.030, 0.272, -0.184), (0.060, 0.288, -0.184), 0.016)
    k.bar("pedal-scratch-2", "pillar", "cream", STAINLESS, (0.000, 0.226, -0.184), (0.080, 0.232, -0.184), 0.016)
    k.bead("sticker-rest", "pillar", "grass", STAINLESS, (-0.030, 1.240, -0.190), (0.055, 0.040, 0.004))
    k.bar("dirt-run-1", "pillar", "shade", STAINLESS, (-0.080, 1.480, -0.186), (-0.085, 1.330, -0.186), 0.020, 0.009)
    k.bar("dirt-run-2", "pillar", "shade", STAINLESS, (0.045, 1.480, -0.186), (0.048, 1.395, -0.186), 0.018, 0.009)
    return (
        text("The character: a slender blue soap bar under a fat cap that rises to a deep front fascia, a stack of one tall and four equal cream doors below a hazy display, one of the doors cocoa with a yellow padlock; the foundation block is buried below.", "Die Figur: ein schlankes blaues Seifenstück unter einer dicken Haube, die zur tiefen Frontblende ansteigt, ein Stapel aus einer hohen und vier gleichen cremeweissen Türen unter einem trüben Display, eine der Türen kakaobraun mit gelbem Vorhängeschloss; der Fundamentblock steckt im Boden."),
        text("Casing 0.38 m wide and 0.27 m deep instead of 0.36 and 0.26 m, cap 0.45 m wide and 0.42 m deep with a 92 mm fascia instead of 0.39 × 0.31 m with 55 mm, rising 45 mm instead of 30 mm; doors 32 mm thick instead of 18 mm, lock plates 40 mm instead of 26 mm, padlock 72 × 64 mm with its shackle 100 mm high, display 0.24 × 0.15 m instead of 0.14 × 0.10 m, base plate 36 mm instead of 10 mm, nuts 36 mm instead of 18 mm. The thin pen (0.35 mm contour) is stated on every shape.", "Gehäuse 0,38 m breit und 0,27 m tief statt 0,36 und 0,26 m, Haube 0,45 m breit und 0,42 m tief mit 92-mm-Blende statt 0,39 × 0,31 m mit 55 mm, Anstieg 45 mm statt 30 mm; Türen 32 mm dick statt 18 mm, Schlossschilder 40 mm statt 26 mm, Vorhängeschloss 72 × 64 mm, mit Bügel 100 mm hoch, Display 0,24 × 0,15 m statt 0,14 × 0,10 m, Fussplatte 36 mm statt 10 mm, Muttern 36 mm statt 18 mm. Der dünne Stift (0,35 mm Kontur) steht an jeder Form."),
        text("The casing is one closed soap bar; behind every door lies a cocoa opening with a black socket (the cream distribution board behind the service door), so an open door shows its locker. The stainless doors are cream so that they separate from the blue casing. Traces of use: the cocoa galvanised replacement door with hasp and yellow padlock, cocoa key wear round three locks, the broad ink marker tag and the cocoa tyre scuff on the service door, cream handlebar scuffs at 1.0 m and pedal scratches at 0.25 m on the side, a green sticker rest, two cocoa dirt runs under the cap, the hazy cream display with three faded rows.", "Das Gehäuse ist ein geschlossenes Seifenstück; hinter jeder Tür liegt eine kakaobraune Öffnung mit schwarzer Steckdose (hinter der Servicetür der cremeweisse Verteiler), eine offene Tür zeigt also ihr Fach. Die Edelstahltüren sind cremeweiss, damit sie sich vom blauen Gehäuse lösen. Gebrauchsspuren: die kakaobraune verzinkte Ersatztür mit Überfalle und gelbem Vorhängeschloss, kakaobrauner Schlüsselabrieb um drei Schlösser, der breite Tinten-Filzstiftschriftzug und die kakaobraune Reifenspur auf der Servicetür, cremeweisse Lenkerschrammen auf 1,0 m und Pedalkratzer auf 0,25 m an der Seite, ein grüner Aufkleberrest, zwei kakaobraune Schmutzläufer unter der Haube, das trübe cremeweisse Display mit drei verblassten Zeilen."),
        text("Shelves, anchor rods, front frame as a separate sheet, display bezel edge, screws.", "Fachböden, Ankerstangen, Frontrahmen als eigenes Blech, Displayrahmenkante, Schrauben."),
    )


def toy(k):
    k.pen = 0.10
    k.box("foundation", "footing", "shade", CONCRETE, 0.0, -0.300, 0.0, 0.250, 0.300, 0.300)
    k.box("base-plate", "pillar", "sky", STAINLESS, 0.0, 0.025, 0.0, 0.155, 0.025, 0.235)
    k.box("shell", "pillar", "sky", STAINLESS, -0.005, 0.770, 0.0, 0.137, 0.730, 0.190)
    cap(k, [(-0.200, 1.512, 0.012, 0.190), (-0.180, 1.513, 0.022, 0.220), (0.000, 1.522, 0.032, 0.230), (0.190, 1.527, 0.047, 0.230), (0.220, 1.527, 0.030, 0.195)])
    k.box("display-bezel", "pillar", "ink", STAINLESS, 0.134, 1.395, 0.0, 0.004, 0.090, 0.140)
    k.box("display-pane", "pillar", "cream", PANE, 0.139, 1.395, 0.0, 0.003, 0.070, 0.115)
    k.bead("display-row-1", "pillar", "shade", PANE, (0.142, 1.425, -0.010), (0.003, 0.025, 0.090))
    k.bead("display-row-2", "pillar", "shade", PANE, (0.142, 1.365, 0.020), (0.003, 0.025, 0.060))
    for i, (bone, y) in enumerate(DOORS):
        half = 0.152 if i == 0 else 0.112
        k.box("opening-%d" % i, "pillar", "shade", STAINLESS, 0.132, y, -0.002, 0.003, half - 0.020, 0.145)
        galv = i == 3
        k.box(bone, bone, "shade" if galv else "cream", GALV if galv else STAINLESS, 0.157, y, -0.002, 0.017, half, 0.166)
        if not galv:
            k.bead(bone + "-lock", bone, "ink", STAINLESS, (0.176, y, -0.132), (0.008, 0.026, 0.026))
    k.bead("key-wear-2", "locker-door-2", "shade", STAINLESS, (0.174, 0.700, -0.132), (0.004, 0.055, 0.050))
    k.bead("padlock-shackle", "locker-door-3", "ink", GALV, (0.182, 0.935, -0.125), (0.008, 0.036, 0.034))
    k.box("padlock", "locker-door-3", "sunflower", GALV, 0.186, 0.895, -0.125, 0.014, 0.038, 0.045)
    k.bar("tag-1", "service-door", "ink", STAINLESS, (0.176, 0.285, 0.100), (0.176, 0.225, -0.010), 0.014)
    k.bar("tag-2", "service-door", "ink", STAINLESS, (0.176, 0.225, -0.010), (0.176, 0.275, -0.080), 0.014)
    k.bead("tyre-scuff", "service-door", "shade", STAINLESS, (0.174, 0.085, 0.000), (0.004, 0.032, 0.105))
    k.bar("handlebar-scuff-1", "pillar", "cream", STAINLESS, (-0.070, 1.000, -0.176), (0.055, 1.025, -0.176), 0.025)
    k.bar("pedal-scratch-1", "pillar", "cream", STAINLESS, (-0.020, 0.265, -0.176), (0.070, 0.280, -0.176), 0.025)
    k.bead("sticker-rest", "pillar", "grass", STAINLESS, (-0.030, 1.250, -0.190), (0.060, 0.045, 0.004))
    k.bar("dirt-run-1", "pillar", "shade", STAINLESS, (-0.080, 1.480, -0.182), (-0.085, 1.330, -0.182), 0.026, 0.012)
    return (
        text("The toy: the blue pillar under its fat cap, five cream doors with black locks under the hazy display, the cocoa door with the yellow padlock, the foundation below.", "Das Spielzeug: die blaue Säule unter ihrer dicken Haube, fünf cremeweisse Türen mit schwarzen Schlössern unter dem trüben Display, die kakaobraune Tür mit dem gelben Vorhängeschloss, darunter das Fundament."),
        text("Doors 34 mm thick, lock plates 52 mm (1.3 times the 1:50 lock), padlock 90 × 76 mm, base plate 50 mm, cap fascia 94 mm, scuffs 50 mm wide, so that every colour survives the 0.25 mm contour of the pen set by hand.", "Türen 34 mm dick, Schlossschilder 52 mm (1,3-mal das Schloss von 1:50), Vorhängeschloss 90 × 76 mm, Fussplatte 50 mm, Haubenblende 94 mm, Schrammen 50 mm breit, damit jede Farbe die 0,25-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Hinges merged into the doors, hasp into the padlock, nuts into the base plate; two display rows stand for three, the tag is two strokes. Traces of use: the cocoa replacement door with the yellow padlock, key wear round one lock, marker tag and tyre scuff on the service door, one handlebar scuff and one pedal scratch on the side, the green sticker rest, one dirt run under the cap, the hazy display.", "Bänder mit den Türen verschmolzen, Überfalle mit dem Vorhängeschloss, Muttern mit der Fussplatte; zwei Displayzeilen stehen für drei, der Schriftzug ist zwei Striche. Gebrauchsspuren: die kakaobraune Ersatztür mit gelbem Vorhängeschloss, Schlüsselabrieb um ein Schloss, Filzstiftschriftzug und Reifenspur auf der Servicetür, eine Lenkerschramme und ein Pedalkratzer an der Seite, der grüne Aufkleberrest, ein Schmutzläufer unter der Haube, das trübe Display."),
        text("Sockets, distribution board, hinges, nuts, hasp, two key-wear rings, second scuffs and dirt run.", "Steckdosen, Verteiler, Bänder, Muttern, Überfalle, zwei Abriebringe, zweite Schrammen und zweiter Schmutzläufer."),
    )


def pictogram(k):
    k.pen = 0.07
    k.box("foundation", "footing", "shade", CONCRETE, 0.0, -0.300, 0.0, 0.250, 0.300, 0.300)
    k.box("shell", "pillar", "sky", STAINLESS, -0.005, 0.750, 0.0, 0.140, 0.745, 0.192)
    cap(k, [(-0.205, 1.500, 0.014, 0.190), (-0.170, 1.503, 0.028, 0.235), (0.050, 1.508, 0.040, 0.245), (0.200, 1.512, 0.048, 0.235), (0.230, 1.512, 0.030, 0.200)])
    k.box("display-bezel", "pillar", "ink", STAINLESS, 0.137, 1.380, 0.0, 0.004, 0.080, 0.140)
    k.box("display-pane", "pillar", "cream", PANE, 0.142, 1.380, 0.0, 0.003, 0.055, 0.110)
    for i, (bone, y) in enumerate(DOORS):
        half = 0.150 if i == 0 else 0.110
        k.box("opening-%d" % i, "pillar", "shade", STAINLESS, 0.135, y, -0.002, 0.003, half - 0.018, 0.142)
        galv = i == 3
        k.box(bone, bone, "shade" if galv else "cream", GALV if galv else STAINLESS, 0.160, y, -0.002, 0.018, half, 0.166)
    k.box("padlock", "locker-door-3", "sunflower", GALV, 0.190, 0.915, -0.110, 0.012, 0.045, 0.050)
    k.bar("tag-1", "service-door", "ink", STAINLESS, (0.180, 0.270, 0.085), (0.180, 0.210, -0.060), 0.020)
    k.bead("tyre-scuff", "service-door", "shade", STAINLESS, (0.178, 0.085, 0.000), (0.004, 0.040, 0.110))
    k.bar("handlebar-scuff-1", "pillar", "cream", STAINLESS, (-0.065, 1.000, -0.172), (0.055, 1.030, -0.172), 0.035)
    k.bar("pedal-scratch-1", "pillar", "cream", STAINLESS, (-0.020, 0.262, -0.172), (0.065, 0.282, -0.172), 0.035)
    k.bead("sticker-rest", "pillar", "grass", STAINLESS, (-0.030, 1.250, -0.192), (0.070, 0.055, 0.005))
    k.bar("dirt-run-1", "pillar", "shade", STAINLESS, (-0.080, 1.460, -0.172), (-0.085, 1.330, -0.172), 0.035, 0.020)
    return (
        text("The pictogram: a blue pillar under a fat cap with five cream door bubbles, one of them cocoa with a yellow padlock, a cream display in a black frame and the foundation below.", "Das Piktogramm: eine blaue Säule unter dicker Haube mit fünf cremeweissen Türblasen, eine davon kakaobraun mit gelbem Vorhängeschloss, ein cremeweisses Display im schwarzen Rahmen und darunter das Fundament."),
        text("Doors 36 mm thick, padlock 100 × 90 mm (1.4 times the 1:50 padlock), cap fascia 96 mm and 0.49 m wide, marker stroke 40 mm, scuff and dirt run 70 mm wide, sticker rest 140 mm, so that every colour survives the 0.175 mm contour of the pen set by hand.", "Türen 36 mm dick, Vorhängeschloss 100 × 90 mm (1,4-mal das Schloss von 1:50), Haubenblende 96 mm und 0,49 m breit, Filzstiftstrich 40 mm, Schramme und Schmutzläufer 70 mm breit, Aufkleberrest 140 mm, damit jede Farbe die 0,175-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Base plate merged into the casing, shackle into the padlock, display rows into the pane; every door keeps its bone and its cocoa opening. Traces of use: the cocoa replacement door with the yellow padlock, one marker stroke and the tyre scuff on the service door, one handlebar scuff, one pedal scratch, the green sticker rest and one dirt run on the side.", "Fussplatte mit dem Gehäuse verschmolzen, Bügel mit dem Vorhängeschloss, Displayzeilen mit der Scheibe; jede Tür behält ihren Knochen und ihre kakaobraune Öffnung. Gebrauchsspuren: die kakaobraune Ersatztür mit gelbem Vorhängeschloss, ein Filzstiftstrich und die Reifenspur auf der Servicetür, eine Lenkerschramme, ein Pedalkratzer, der grüne Aufkleberrest und ein Schmutzläufer an der Seite."),
        text("Locks, key wear, display rows, base plate and every smaller part.", "Schlösser, Schlüsselabrieb, Displayzeilen, Fussplatte und alle kleineren Teile."),
    )


def confetti(k):
    k.box("foundation", "footing", "shade", CONCRETE, 0.0, -0.300, 0.0, 0.250, 0.300, 0.300)
    k.box("shell", "pillar", "sky", STAINLESS, -0.005, 0.745, 0.0, 0.150, 0.745, 0.195)
    cap(k, [(-0.210, 1.500, 0.030, 0.200), (-0.100, 1.503, 0.050, 0.260), (0.150, 1.500, 0.060, 0.260), (0.235, 1.500, 0.040, 0.200)])
    k.box("display-pane", "pillar", "cream", PANE, 0.150, 1.370, 0.0, 0.006, 0.060, 0.120)
    for i, (bone, y) in enumerate(DOORS):
        half = 0.148 if i == 0 else 0.108
        k.box("opening-%d" % i, "pillar", "shade", STAINLESS, 0.145, y, -0.002, 0.004, half - 0.015, 0.145)
        galv = i == 3
        k.box(bone, bone, "shade" if galv else "cream", GALV if galv else STAINLESS, 0.172, y, -0.002, 0.022, half, 0.168)
    k.box("padlock", "locker-door-3", "sunflower", GALV, 0.206, 0.940, -0.075, 0.014, 0.070, 0.075)
    return (
        text("The confetti: a blue stick under a fat blue cap on its buried block, five cream door dots with one cocoa door and its yellow padlock, a cream display.", "Das Konfetti: ein blauer Stab unter dicker blauer Haube auf seinem vergrabenen Block, fünf cremeweisse Türpunkte mit einer kakaobraunen Tür und ihrem gelben Vorhängeschloss, ein cremeweisses Display."),
        text("Casing 0.39 m wide and 0.30 m deep, cap 0.52 m wide and 120 mm high, doors 44 mm thick, padlock 150 × 140 mm (twice the 1:50 padlock), display 0.24 × 0.12 m: every colour is at least twice the 0.1 mm contour of the thin pen.", "Gehäuse 0,39 m breit und 0,30 m tief, Haube 0,52 m breit und 120 mm hoch, Türen 44 mm dick, Vorhängeschloss 150 × 140 mm (doppeltes Schloss von 1:50), Display 0,24 × 0,12 m: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("The display is the bare pane; unlike the realistic 1:500, every door keeps a leaf on its own bone over a cocoa opening, so an open door still shows. Trace of use: the cocoa replacement door with its yellow padlock.", "Das Display ist die blosse Scheibe; anders als im realistischen 1:500 behält jede Tür ein Blatt auf ihrem Knochen über einer kakaobraunen Öffnung, eine offene Tür bleibt also sichtbar. Gebrauchsspur: die kakaobraune Ersatztür mit ihrem gelben Vorhängeschloss."),
        text("Display frame, marker tag, scuffs, sticker rest, dirt run and every smaller part.", "Displayrahmen, Filzstiftschriftzug, Schrammen, Aufkleberrest, Schmutzläufer und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
