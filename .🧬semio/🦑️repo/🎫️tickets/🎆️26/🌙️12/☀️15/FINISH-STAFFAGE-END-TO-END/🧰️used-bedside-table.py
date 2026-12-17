"""🛏️ used-bedside-table at 1:500: the cabinet as one frame block with the open shelf, four posts and the folded blanket (0.7 x 0.9 x 1.1 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}

SLUG = "used-bedside-table"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    veneer = "teak-veneer-chipboard"
    s.box("blanket", "blanket", 0.45, "moving-blanket", "blanket", 0, 0.6666, 0, 0.018, -0.375, 0.375, pen=0.2)
    for id, u in (("leg-rear", 0.0025), ("leg-front", 0.2525)):
        s.box(id + "-l", "carcass", 0.55, "beech-stained", "legs", u, u + 0.075, -0.55, -0.35, 0.118, 0.193)
        s.box(id + "-r", "carcass", 0.55, "beech-stained", "legs", u, u + 0.075, -0.55, -0.35, -0.193, -0.118)
    s.box("back", "carcass", 0.35, "hardboard", "back-panel", 0, 0.003, -0.35, 0, -0.215, 0.215, pen=0.2)
    s.box("cabinet", "carcass", 0.7, veneer, ["carcass", "top", "drawer"], 0.003, 0.33, -0.35, 0, -0.215, 0.215, views="ep")
    # front: the frame with the open shelf as a through opening, the back sheet seen in it
    s.raw("front", "cabinet", "carcass", 0.7, veneer, ["carcass", "top", "drawer"], {"kind": "path", "d": "M -0.35 -0.215 L 0 -0.215 L 0 0.215 L -0.35 0.215 Z M -0.334 -0.199 L -0.145 -0.199 L -0.145 0.199 L -0.334 0.199 Z", "solid": {"kind": "extruded", "sweep": "u", "z0": 0.003, "z1": 0.33}}, 0.155)
    return s.rep(kit.decisions(
        silhouette=("A 0.7 x 0.9 mm cabinet block, 0.7 mm above the blanket on four posts; front: the frame with the open shelf as one dark opening under the 145 mm drawer band; plan: the top rectangle on the 1.3 x 1.5 mm blanket.", "Ein Korpusblock von 0,7 x 0,9 mm, 0,7 mm über der Decke auf vier Pfosten; Vorderansicht: der Rahmen mit dem offenen Fach als einer dunklen Öffnung unter dem 145-mm-Schubladenband; Draufsicht: das Plattenrechteck auf der 1,3 x 1,5 mm großen Decke."),
        retained=("The cabinet outline, the open shelf, the leg zone and the blanket.", "Der Korpusumriss, das offene Fach, die Beinzone und die Decke."),
        merged=("Top, carcass and drawer are one cabinet shape (the drawer no longer slides out at this scale); each leg is a 75 mm post.", "Platte, Korpus und Schublade sind eine Korpusform (die Schublade fährt in diesem Maßstab nicht mehr aus); jedes Bein ist ein 75-mm-Pfosten."),
        omitted=("Top band, drawer joint, knob, leg taper and the blanket folds.", "Plattenband, Schubladenfuge, Knopf, Beinverjüngung und die Deckenfalten."),
        thinElements=("The 18 mm blanket and the 3 mm back sheet keep their true thickness and print through the 0.2 mm pen of the shape; the 22 to 39 mm legs are thickened to 75 mm posts as in the body.", "Die 18-mm-Decke und die 3-mm-Rückwand behalten ihre wahre Stärke und drucken über den 0,2-mm-Stift der Form; die 22 bis 39 mm starken Beine sind wie im Körper zu 75-mm-Pfosten verdickt."),
        hatching=("None.", "Keine."),
        styles=("Light veneer, darker legs, the back sheet darkest; body pen 0.18 mm, ground 0.25 mm, thin parts 0.2 mm.", "Helles Furnier, dunklere Beine, die Rückwand am dunkelsten; Körperstift 0,18 mm, Boden 0,25 mm, dünne Teile 0,2 mm."),
        overlays=("Carcass, top and drawer are one merged shape; legs, back panel and blanket keep their own shapes.", "Korpus, Platte und Schublade sind eine verschmolzene Form; Beine, Rückwand und Decke behalten eigene Formen.")))
kit.run(SLUG, real, {"goofy": 0.028, "futuristic": 0.08, "retro": 0.006})
