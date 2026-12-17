"""♨️ used-towel-radiator at 1:500: the A-frame rack as two end plates with ridge, sills and edge strips, the leaning ladder as two uprights and five rail bars, the valve block (1.8 x 1.7 x 2.6 mm on paper)."""
import importlib.util, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}

SLUG = "used-towel-radiator"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    steel, chrome = "painted-steel", "chrome-steel"
    a_frame = [(-0.45, 0), (0.45, 0), (0.45, 0.075), (0.26, 0.075), (0.0375, 1.3), (-0.0375, 1.3), (-0.26, 0.075), (-0.45, 0.075)]
    opening = [(-0.15, 0.1), (0.15, 0.1), (0, 0.95)]
    s.part("end-frame-l", "rack", 0.45, steel, "rack", a_frame, 0.345, 0.42, holes=[opening])
    s.part("end-frame-r", "rack", 0.45, steel, "rack", a_frame, -0.42, -0.345, holes=[opening])
    s.box("ridge", "rack", 0.45, steel, "rack", -0.0375, 0.0375, 1.225, 1.3, -0.345, 0.345, pen=0.2)
    s.box("sill-front", "rack", 0.62, "softwood", "sills", 0.2, 0.275, 0, 0.2, -0.18, 0.18)
    s.box("sill-back", "rack", 0.62, "softwood", "sills", -0.275, -0.2, 0, 0.2, -0.18, 0.18)
    s.box("edge-strip-front", "rack", 0.15, "epdm", "edge-strips", 0.0515, 0.1265, 0.7625, 0.8375, -0.345, 0.345, pen=0.2)
    s.box("edge-strip-back", "rack", 0.15, "epdm", "edge-strips", -0.1265, -0.0515, 0.7625, 0.8375, -0.345, 0.345, pen=0.2)
    s.box("upright-left", "radiator", 0.86, chrome, "upright-flow", -0.015, 0.015, -0.05, 1.15, 0.215, 0.25, pen=0.2)
    s.box("upright-right", "radiator", 0.86, chrome, ["upright-return", "brackets"], -0.015, 0.015, -0.05, 1.15, -0.25, -0.215, pen=0.2)
    bar = lambda v: [(0.0375, v + 0.0305), (0.0155, v + 0.0525), (-0.0155, v + 0.0525), (-0.0375, v + 0.0305), (-0.0375, v - 0.0005), (-0.0155, v - 0.0225), (0.0155, v - 0.0225), (0.0375, v - 0.0005)]
    s.part("rails", "rails", 0.82, chrome, "rails", bar(0), -0.215, 0.215, pen=0.2, rings=[bar(0.26925), bar(0.5385), bar(0.80775), bar(1.077)])
    s.box("valve-body", "radiator", 0.78, "chrome-brass", "valve", -0.0525, 0.0225, -0.125, -0.05, 0.212, 0.287)
    return s.rep(kit.decisions(
        silhouette=("Side elevation 1.8 x 2.6 mm: the A outline of the rack end with its triangular opening, a sill block at each foot, the ladder leaning in it as one 0.06 mm upright with five rail bars; front 1.7 x 2.6 mm: two end plates, ridge, sill and edge strip between them, the two uprights joined by five bars; plan: the two end plates with ridge, strips and sills across.", "Seitenansicht 1,8 x 2,6 mm: der A-Umriss des Bockendes mit seiner dreieckigen Öffnung, je ein Schwellenblock am Fuß, darin die angelehnte Leiter als ein 0,06 mm starker Holm mit fünf Sprossenbalken; Vorderansicht 1,7 x 2,6 mm: zwei Endplatten, dazwischen First, Schwelle und Kantenleiste, die zwei Holme mit fünf Balken verbunden; Draufsicht: die zwei Endplatten mit First, Leisten und Schwellen quer."),
        retained=("The A-frame with its opening, the lean of the ladder, the two uprights at their true section, the rhythm of the rails, the valve at the foot of the flow upright.", "Der A-Bock mit seiner Öffnung, die Neigung der Leiter, die zwei Holme im wahren Querschnitt, der Rhythmus der Sprossen, das Ventil am Fuß des Vorlaufholms."),
        merged=("Foot bar and both legs of a rack end are one plate; the eighteen rails are typified as five 75 mm bars in one shape (the envelope row of the body); the valve is one block.", "Fußholm und beide Beine eines Bockendes sind eine Platte; die achtzehn Sprossen sind zu fünf 75-mm-Balken in einer Form typisiert (die Hüllreihe des Körpers); das Ventil ist ein Block."),
        omitted=("Brackets, cross tubes, the thermostat head, caps and the rail pitch of 55 mm.", "Konsolen, Querrohre, der Thermostatkopf, Kappen und der Sprossenabstand von 55 mm."),
        thinElements=("The uprights stay 30 x 35 mm and ridge, edge strips and rails show partly as slivers behind the nearer parts: they print through the 0.2 mm pen of the shape; rails, ridge, strips and frame plates are thickened to 75 mm as in the body.", "Die Holme bleiben 30 x 35 mm und First, Kantenleisten und Sprossen zeigen sich teils nur als Streifen hinter den näheren Teilen: sie drucken über den 0,2-mm-Stift der Form; Sprossen, First, Leisten und Rahmenplatten sind wie im Körper auf 75 mm verdickt."),
        hatching=("None.", "Keine."),
        styles=("Chrome parts are the lightest tones, the rack mid grey, the EPDM strips darkest; body pen 0.13 mm, ground 0.18 mm, thin parts 0.2 mm.", "Chromteile sind die hellsten Töne, der Bock mittelgrau, die EPDM-Leisten am dunkelsten; Körperstift 0,13 mm, Boden 0,18 mm, dünne Teile 0,2 mm."),
        overlays=("Rack, sills, edge strips, the two uprights, rails and valve each keep their own shapes; the brackets are merged into the return upright they sit on.", "Bock, Schwellen, Kantenleisten, die zwei Holme, Sprossen und Ventil behalten je eigene Formen; die Konsolen sind in den Rücklaufholm verschmolzen, auf dem sie sitzen.")))
kit.run(SLUG, real, {"goofy": 0.04, "futuristic": 0.08, "retro": 0.0018})
