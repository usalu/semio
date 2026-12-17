"""🪑 used-high-chair at 1:500: two leaning side frames on runners, backrest band, seat, footplate and tray as 75 mm bars on the foam tile (1.2 x 1.6 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}

SLUG = "used-high-chair"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    beech, ply = "beech-lacquered", "beech-plywood"
    s.box("tile", "mat", 0.42, "eva-foam", "mat", 0.006, 0.606, 0, 0.012, -0.294, 0.306, pen=0.2)
    for side, w0, w1 in (("l", 0.157, 0.232), ("r", -0.232, -0.157)):
        s.box("runner-" + side, "runner-" + side, 0.68, beech, "frame", 0, 0.49, -0.008, 0.067, w0, w1)
        s.part("upright-" + side, "upright-" + side, 0.74, beech, "frame", [(0.04, -0.038), (0.8181, -0.038), (0.8457, 0.038), (0.04, 0.038)], w0, w1)
    s.box("backrest-band", "backrest", 0.72, beech, "frame", -0.008, 0.228, -0.045, 0.03, -0.157, 0.157)
    s.box("stretcher", "stretcher", 0.66, beech, "frame", -0.025, 0.05, -0.0375, 0.0375, -0.157, 0.157)
    s.box("seat-plate", "seat", 0.62, ply, "seat-plate", 0, 0.2, -0.057, 0.018, -0.157, 0.157)
    s.box("footplate", "footplate", 0.6, ply, "footplate", 0, 0.22, -0.057, 0.018, -0.157, 0.157)
    s.box("tray", "bow", 0.9, "polypropylene", ["tray", "bow"], 0, 0.33, -0.015, 0.06, -0.19, 0.19)
    return s.rep(kit.decisions(
        silhouette=("The chair at 1.2 x 1.6 mm: the leaning upright on its runner, the backrest band behind, seat, footplate and the tray bar ahead, the 1.2 mm tile under it; front: two side frames with the plates between; plan: the tray and the plates between the runners on the square tile.", "Der Stuhl mit 1,2 x 1,6 mm: der geneigte Holm auf seiner Kufe, dahinter das Lehnenband, Sitz, Fußplatte und der Tablettbalken vorn, darunter die 1,2 mm große Fliese; Vorderansicht: zwei Seitenwangen mit den Platten dazwischen; Draufsicht: Tablett und Platten zwischen den Kufen auf der quadratischen Fliese."),
        retained=("The lean of the side frames with their level top cut, the runners, the stepped seat and footplate, the tray and the tile.", "Die Neigung der Seitenwangen mit ihrem waagrechten Kopfschnitt, die Kufen, Sitz und Fußplatte in ihrer Stufung, das Tablett und die Fliese."),
        merged=("Bow and tray are one bar of their common extent; the two backrest slats are one band.", "Bügel und Tablett sind ein Balken ihrer gemeinsamen Ausdehnung; die zwei Lehnenleisten sind ein Band."),
        omitted=("Grooves, pin holes, the tray rim, the bow arms and all rounding.", "Nuten, Stiftlöcher, der Tablettrand, die Bügelarme und alle Rundungen."),
        thinElements=("Frames, plates and bars are thickened to 75 mm as in the body; the 12 mm tile keeps its true thickness and prints through the 0.2 mm pen of the shape.", "Wangen, Platten und Balken sind wie im Körper auf 75 mm verdickt; die 12-mm-Fliese behält ihre wahre Stärke und druckt über den 0,2-mm-Stift der Form."),
        hatching=("None.", "Keine."),
        styles=("The white tray is the lightest tone, the plates darker than the frames, the tile darkest; body pen 0.18 mm, ground 0.25 mm, thin parts 0.2 mm.", "Das weiße Tablett ist der hellste Ton, die Platten dunkler als die Wangen, die Fliese am dunkelsten; Körperstift 0,18 mm, Boden 0,25 mm, dünne Teile 0,2 mm."),
        overlays=("Frame parts share the frame region; bow and tray are one merged shape; seat plate, footplate and mat keep their own.", "Die Rahmenteile teilen die Region Rahmen; Bügel und Tablett sind eine verschmolzene Form; Sitzplatte, Fußplatte und Matte behalten eigene.")))
kit.run(SLUG, real, {"goofy": 0.026, "futuristic": 0.08, "retro": 0.009}, aquarell={"ground": kit.aquarell_pool(SLUG, "ground", 0, 0, 0.27, 0.25, 0.165)})
