"""🔥 used-wall-hung-gas-boiler at 1:500: the casing box with flue adapter and connection block lashed on its pallet by one band (2.4 x 1.6 x 2.1 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}

SLUG = "used-wall-hung-gas-boiler"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    s.box("pallet-slab", "pallet", 0.58, "pallet-pine", "pallet", 0, 1.2, 0, 0.144, -0.4, 0.4)
    s.box("bearer-l", "pallet", 0.7, "spruce", "bearers", 0.4, 0.8, 0.144, 0.224, 0.1725, 0.2475)
    s.box("bearer-r", "pallet", 0.7, "spruce", "bearers", 0.4, 0.8, 0.144, 0.224, -0.2475, -0.1725)
    s.box("casing", "boiler", 0.86, "painted-steel-aged", ["casing", "controls", "bracket"], 0.008, 0.358, -0.68, 0.02, -0.22, 0.22)
    s.box("connections", "boiler", 0.5, "brass", ["connections", "condensate-trap"], 0.1155, 0.1905, -0.755, -0.68, -0.145, 0.145)
    s.box("adapter", "boiler", 0.8, "flue-aluminium", "flue-adapter", 0.1205, 0.2465, 0.02, 0.125, -0.063, 0.063, pen=0.2, views="ef")
    # plan: the adapter as its circle of 126 mm on the casing top (twelve typed corners), carried as a prism along the bone normal
    s.raw("plan", "adapter", "boiler", 0.8, "flue-aluminium", "flue-adapter", {"kind": "poly", "points": [[0.2465, 0], [0.23806, 0.0315], [0.215, 0.05456], [0.1835, 0.063], [0.152, 0.05456], [0.12894, 0.0315], [0.1205, 0], [0.12894, -0.0315], [0.152, -0.05456], [0.1835, -0.063], [0.215, -0.05456], [0.23806, -0.0315]], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": 0.02, "z1": 0.125}}, 1.029, pen=0.2)
    for id, length, v0, v1 in (("strap-back-foot", 0.148, 0, 0.002), ("strap-back-leg", 0.733, 0, 0.002), ("strap-back-top", 0.185, 0, 0.002), ("strap-front-foot", 0.148, -0.002, 0), ("strap-front-leg", 0.737, -0.002, 0), ("strap-front-top", 0.175, -0.002, 0)):
        s.box(id, id, 0.35, "polyester-webbing", "straps", 0, length, v0, v1, -0.05, 0.05, pen=0.2)
    return s.rep(kit.decisions(
        silhouette=("Side elevation 2.4 x 2.1 mm: the pallet slab, the upright casing on two bearers with the flue adapter as a 126 mm stub on top and the connection block below, one strap line from the pallet edges over the casing; front 1.6 x 2.1 mm: the casing above the slab with the strap as a centre band; plan: the casing rectangle with the small adapter circle on the pallet, the band across.", "Seitenansicht 2,4 x 2,1 mm: die Palettenplatte, das stehende Gehäuse auf zwei Lagerhölzern mit dem Abgasadapter als 126-mm-Stutzen obenauf und dem Anschlussblock darunter, eine Gurtlinie von den Palettenkanten über das Gehäuse; Vorderansicht 1,6 x 2,1 mm: das Gehäuse über der Platte mit dem Gurt als Mittelband; Draufsicht: das Gehäuserechteck mit dem Adapterkreis auf der Palette, das Band quer darüber."),
        retained=("Pallet, bearers, casing, flue adapter, connection row and the lashing with its six strap bones, so it still opens in the poses.", "Palette, Lagerhölzer, Gehäuse, Abgasadapter, Anschlussreihe und die Verzurrung mit ihren sechs Gurtknochen, damit sie sich in den Posen weiter öffnet."),
        merged=("Deck, blocks and skids are one 144 mm slab; casing and control fascia are one box; the two straps are one 100 mm band on the centre line; the connections are one block.", "Deck, Klötze und Kufen sind eine 144-mm-Platte; Gehäuse und Bedienblende sind ein Quader; die zwei Gurte sind ein 100-mm-Band auf der Mittellinie; die Anschlüsse sind ein Block."),
        omitted=("Mounting rail, condensate trap, hooks, ratchets, display and the flue opening.", "Montageschiene, Kondensatsiphon, Haken, Ratschen, Anzeige und die Abgasöffnung."),
        thinElements=("In plan the band leaves a 13 mm sliver of the adapter on each side, printed through the 0.2 mm pen of the shape; the 2 mm strap sheets keep their true thickness and print as lines of the 0.2 mm pen of the shape; bearers and connection block are 75 mm as in the body.", "In der Draufsicht lässt das Band beidseits einen 13-mm-Streifen des Adapters frei, gedruckt über den 0,2-mm-Stift der Form; die 2-mm-Gurtbänder behalten ihre wahre Stärke und drucken als Linien des 0,2-mm-Stift der Forms; Lagerhölzer und Anschlussblock sind wie im Körper 75 mm stark."),
        hatching=("None.", "Keine."),
        styles=("The white casing is the lightest tone, the flue adapter slightly darker, brass mid grey, the webbing dark; body pen 0.13 mm, ground 0.18 mm, thin parts 0.2 mm.", "Das weiße Gehäuse ist der hellste Ton, der Abgasadapter etwas dunkler, Messing mittelgrau, das Gurtband dunkel; Körperstift 0,13 mm, Boden 0,18 mm, dünne Teile 0,2 mm."),
        overlays=("Casing, controls and mounting bracket are one merged shape, connections and condensate trap one block; adapter, straps, bearers and pallet keep their own.", "Gehäuse, Bedienung und Montageschiene sind eine verschmolzene Form, Anschlüsse und Kondensatsiphon ein Block; Adapter, Gurte, Lagerhölzer und Palette behalten eigene.")))
kit.run(SLUG, real, {"goofy": 0.04, "futuristic": 0.08, "retro": 0.002})
