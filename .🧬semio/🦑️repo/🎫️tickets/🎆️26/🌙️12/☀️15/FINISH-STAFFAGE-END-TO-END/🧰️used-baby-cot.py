"""🛏️ used-baby-cot at 1:500: two ladder sides, two end frames, the bar rows as slabs, base tray, mattress and four castor blocks (2.6 x 1.4 x 1.8 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}

SLUG = "used-baby-cot"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    beech = "beech-lacquered-aged"
    posts = [(0, 0.07), (0.04, 0.07), (0.04, 0.88), (0, 0.88)]
    ladder = [[(1.25, 0.07), (1.29, 0.07), (1.29, 0.88), (1.25, 0.88)], [(0.04, 0.815), (1.25, 0.815), (1.25, 0.86), (0.04, 0.86)], [(0.04, 0.145), (1.25, 0.145), (1.25, 0.18), (0.04, 0.18)]]
    bar = [(0, 0.07), (1.29, 0.07), (1.29, 0.88), (0, 0.88)]  # a ladder seen edge-on is one bar
    s.part("side-l", "frame", 0.52, beech, "beech-frame", posts, 0.305, 0.345, rings=ladder, edge=bar)
    s.part("side-r", "frame", 0.52, beech, "beech-frame", posts, -0.345, -0.305, rings=ladder, edge=bar)
    for id, u in (("end-head", 0.006), ("end-foot", 1.256)):
        s.part(id, "frame", 0.55, beech, "beech-frame", [(u, 0.805), (u + 0.028, 0.805), (u + 0.028, 0.86), (u, 0.86)], -0.305, 0.305, rings=[[(u, 0.145), (u + 0.028, 0.145), (u + 0.028, 0.18), (u, 0.18)]])
    s.box("row-l", "bars-left", 0.6, beech, "beech-frame", 0.015, 0.65, -1.15312, -0.05687, 0.315, 0.335, pen=0.2)
    s.box("row-r-head", "bars-right", 0.6, beech, "beech-frame", 0.015, 0.65, -0.46125, -0.05687, -0.335, -0.315, pen=0.2)
    s.box("row-r-foot", "bars-right", 0.6, beech, "beech-frame", 0.015, 0.65, -1.15312, -0.74875, -0.335, -0.315, pen=0.2)
    s.box("row-slip", "slip-bars", 0.62, beech, "beech-frame", 0.01, 0.645, -0.086875, 0.086875, -0.335, -0.315, pen=0.2)
    s.box("row-head", "bars-head", 0.6, beech, "beech-frame", 0.015, 0.64, -0.01, 0.01, -0.24625, 0.24625, pen=0.2)
    s.box("row-foot", "bars-foot", 0.6, beech, "beech-frame", 0.015, 0.64, -0.01, 0.01, -0.24625, 0.24625, pen=0.2)
    s.box("base-tray", "base", 0.55, "beech-slat", "slatted-base", 0.0025, 1.1975, 0, 0.052, -0.2975, 0.2975)
    for id, u, w in (("bracket-head-l", -0.005, 0.27), ("bracket-head-r", -0.005, -0.32), ("bracket-foot-l", 1.17, 0.27), ("bracket-foot-r", 1.17, -0.32)):
        s.box(id, "base", 0.35, "steel-zinc", "brackets", u, u + 0.035, 0.005, 0.035, w, w + 0.05, pen=0.2)
    s.box("mattress", "mattress", 0.85, "mattress-cover", "mattress", 0, 1.2, 0, 0.1, -0.3, 0.3)
    for id, w, tone, mat in (("castor-hl", 0.325, 0.3, "castor-polyamide"), ("castor-hr", -0.325, 0.3, "castor-polyamide"), ("castor-fl", 0.325, 0.3, "castor-polyamide"), ("castor-fr", -0.325, 0.12, "castor-polyamide-black")):
        s.box(id, id, tone, mat, "castors", 0, 0.07, -0.02, 0.02, w - 0.02, w + 0.02)
    return s.rep(kit.decisions(
        silhouette=("The cot at 2.6 x 1.8 mm: each long side one ladder of two posts and two rails with the bar rows as grey fields in it, the slip field apart on the right side, the mattress on its tray behind, a castor block under each post; front: an end frame with its bar field between the posts; plan: the frame rectangle around the mattress.", "Das Bett mit 2,6 x 1,8 mm: jede Längsseite eine Leiter aus zwei Pfosten und zwei Holmen mit den Sprossenreihen als graue Felder darin, das Schlupffeld auf der rechten Seite für sich, dahinter die Matratze auf ihrer Wanne, unter jedem Pfosten ein Rollenblock; Vorderansicht: ein Endrahmen mit seinem Sprossenfeld zwischen den Pfosten; Draufsicht: das Rahmenrechteck um die Matratze."),
        retained=("Posts, rails, the bar fields with the slip gap, base and mattress height with the four base brackets, the four castors.", "Pfosten, Holme, die Sprossenfelder mit der Schlupflücke, Rost- und Matratzenhöhe mit den vier Rosthaltern, die vier Rollen."),
        merged=("Each side is one shape of posts and rails; every bar row is one field of the row's true extent, as the envelope slabs of the body; each end frame is one shape of its two rails; a castor is one block.", "Jede Seite ist eine Form aus Pfosten und Holmen; jede Sprossenreihe ist ein Feld über die wahre Ausdehnung der Reihe, wie die Hüllplatten des Körpers; jeder Endrahmen ist eine Form seiner zwei Holme; eine Rolle ist ein Block."),
        omitted=("Single bars, slats, wheels and all rounding.", "Einzelne Sprossen, Leisten, Räder und alle Rundungen."),
        thinElements=("The 20 mm bars at 57 mm gaps cannot print (0.04 and 0.11 mm): the rows are drawn as fields; rails of 35 to 55 mm, the 30 mm brackets and the 20 mm fields seen edge-on print through the 0.2 mm pen of the shape.", "Die 20-mm-Sprossen mit 57 mm Abstand sind nicht druckbar (0,04 und 0,11 mm): die Reihen sind als Felder gezeichnet; Holme von 35 bis 55 mm, die 30-mm-Halter und die 20-mm-Felder in Kantenansicht drucken über den 0,2-mm-Stift der Form."),
        hatching=("None.", "Keine."),
        styles=("The mattress is the lightest tone, bar fields lighter than posts and rails, castors dark, the replaced castor black; body pen 0.18 mm, ground 0.25 mm, thin parts 0.2 mm.", "Die Matratze ist der hellste Ton, Sprossenfelder heller als Pfosten und Holme, Rollen dunkel, die ersetzte Rolle schwarz; Körperstift 0,18 mm, Boden 0,25 mm, dünne Teile 0,2 mm."),
        overlays=("All frame and bar shapes share the beech frame region; base tray, brackets, mattress and castors keep their own.", "Alle Rahmen- und Sprossenformen teilen die Region Buchenrahmen; Rostwanne, Halter, Matratze und Rollen behalten eigene.")))
# the validator demands it (volumes-feature): the structural member of the mattress was 60 mm thick, below the 75 mm feature of 1:500
kit.put_volume(SLUG, 500, "member-mattress", "size", [1.1, 0.06, 0.5], [1.1, 0.075, 0.5])
kit.put_volume(SLUG, 500, "member-mattress", "translation", [0.6, 0.03, 0], [0.6, 0.0375, 0])
kit.run(SLUG, real, {"goofy": 0.028, "futuristic": 0.08, "retro": 0.009})
