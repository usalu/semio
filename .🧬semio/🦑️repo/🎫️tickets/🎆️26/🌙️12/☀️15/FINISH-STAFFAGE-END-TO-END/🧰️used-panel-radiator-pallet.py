"""♨️ used-panel-radiator-pallet at 1:500: the pallet slab with two battens, two rack portals, the radiator stack as one box and the single radiator beside it (2.4 x 1.6 x 1.6 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}

SLUG = "used-panel-radiator-pallet"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    s.box("pallet-slab", "pallet", 0.63, "softwood", "pallet", 0, 1.2, -0.133, 0.011, -0.4, 0.4, pen=0.2)
    s.box("batten-head", "pallet", 0.7, "softwood", "pallet", 0.18, 0.26, 0.011, 0.091, -0.4, 0.4)
    s.box("batten-foot", "pallet", 0.7, "softwood", "pallet", 0.86, 0.94, 0.011, 0.091, -0.4, 0.4)
    portal = "M 0.011 -0.4 L 0.667 -0.4 L 0.667 0.4 L 0.011 0.4 Z M 0.086 -0.325 L 0.592 -0.325 L 0.592 0.325 L 0.086 0.325 Z"
    for id, u in (("rack-head", 0), ("rack-foot", 1.125)):
        s.box(id, "pallet", 0.3, "rack-steel", "rack", u, u + 0.075, 0.011, 0.667, -0.4, 0.4, pen=0.2, views="ep")
        s.raw("front", id, "pallet", 0.3, "rack-steel", "rack", {"kind": "path", "d": portal, "solid": {"kind": "extruded", "sweep": "u", "z0": u, "z1": u + 0.075}}, u + 0.075, pen=0.2)
    s.box("stack", "stack", 0.86, "painted-steel", ["stack", "straps"], 0, 1, -0.3, 0.3, -0.3, 0.4)
    s.box("radiator", "radiator", 0.86, "painted-steel", ["radiator", "convector"], 0, 1, -0.3, 0.3, -0.4015, -0.3015)
    s.box("brackets", "radiator", 0.7, "painted-steel", "brackets", 0.2, 0.8, -0.27, -0.11, -0.4365, -0.4015, pen=0.2)
    s.box("valve-head", "radiator", 0.9, "abs-plastic", ["thermostat-head", "valve"], 1, 1.09, 0.2025, 0.2775, -0.389, -0.314)
    return s.rep(kit.decisions(
        silhouette=("Side elevation 2.4 x 1.6 mm: the pallet slab, the radiator face 2 x 1.2 mm on two battens between the two rack posts, the valve head beside its top corner; front 1.6 x 1.6 mm: the rack portal with the stack and the single radiator seen end-on in it; plan: the stack and the radiator as two bands between the portals.", "Seitenansicht 2,4 x 1,6 mm: die Palettenplatte, die Heizkörperfläche 2 x 1,2 mm auf zwei Kanthölzern zwischen den zwei Gestellpfosten, der Ventilkopf neben ihrer oberen Ecke; Vorderansicht 1,6 x 1,6 mm: das Gestellportal mit dem Stapel und dem einzelnen Heizkörper in Stirnansicht darin; Draufsicht: Stapel und Heizkörper als zwei Bänder zwischen den Portalen."),
        retained=("Pallet, battens, the two portals, the stack, the single radiator that lifts out, the valve head.", "Palette, Kanthölzer, die zwei Portale, der Stapel, der einzelne Heizkörper, der sich herausheben lässt, der Ventilkopf."),
        merged=("Deck and nine feet are one 144 mm slab; the seven stacked radiators are one box; each rack end is one portal; the two welded brackets are one 35 mm bar on the outer face of the single radiator; valve and thermostat head are one 75 mm block.", "Deck und neun Füße sind eine 144-mm-Platte; die sieben gestapelten Heizkörper sind ein Quader; jedes Gestellende ist ein Portal; die zwei angeschweißten Konsolen sind ein 35-mm-Balken auf der Außenseite des einzelnen Heizkörpers; Ventil und Thermostatkopf sind ein 75-mm-Block."),
        omitted=("Straps, caps, nipples, the convector fins and the panel profile.", "Bänder, Kappen, Nippel, die Konvektorlamellen und das Plattenprofil."),
        thinElements=("The 100 mm radiator is 0.2 mm wide in front and plan and prints at its true width; the 35 mm bracket bar and the slivers of portal and pallet left beside the stack in plan print through the 0.2 mm pen of the shape; the 30 mm rack tubes are 75 mm portals and the 22 mm deck is part of the slab, as in the body.", "Der 100-mm-Heizkörper ist in Vorderansicht und Draufsicht 0,2 mm breit und druckt in seiner wahren Breite; der 35-mm-Konsolenbalken und die in der Draufsicht neben dem Stapel sichtbaren Streifen von Portal und Palette drucken über den 0,2-mm-Stift der Form; die 30-mm-Gestellrohre sind 75-mm-Portale und das 22-mm-Deck ist Teil der Platte, wie im Körper."),
        hatching=("None.", "Keine."),
        styles=("White radiators are the lightest tone, softwood mid grey, the rack steel dark; body pen 0.13 mm, ground 0.18 mm.", "Weiße Heizkörper sind der hellste Ton, Nadelholz mittelgrau, der Gestellstahl dunkel; Körperstift 0,13 mm, Boden 0,18 mm."),
        overlays=("The radiator shape carries radiator and convector merged, the bracket bar the brackets, the stack shape stack and straps, the head block thermostat head and valve; rack and pallet keep their own.", "Die Heizkörperform trägt Heizkörper und Konvektor verschmolzen, der Konsolenbalken die Konsolen, die Stapelform Stapel und Bänder, der Kopfblock Thermostatkopf und Ventil; Gestell und Palette behalten eigene.")))
kit.run(SLUG, real, {"goofy": 0.04, "futuristic": 0.08, "retro": 0.002})
