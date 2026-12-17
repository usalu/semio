"""🐴 used-spring-rocker at 1:500: footing, spring, the two animal panels with seat, handle and footrest (realistic) and the five styled sheets. Run: python3 🧰️used-spring-rocker.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-spring-rocker"
ANIMAL = [[-0.22, 0], [0.22, 0], [0.3, 0.06], [0.36, 0.26], [0.47, 0.28], [0.5, 0.335], [0.29, 0.455], [0.27, 0.5], [0.13, 0.22], [-0.13, 0.21], [-0.45, 0.24], [-0.34, 0.17], [-0.3, 0.06]]


def bar(cx, cy, rad=0.0375):
    k = round(rad * 0.7071, 4)
    return [[cx + rad, cy], [cx + k, cy + k], [cx, cy + rad], [cx - k, cy + k], [cx - rad, cy], [cx - k, cy - k], [cx, cy - rad], [cx + k, cy - k]]


def real():
    red = {"region": "panels-hdpe", "material": "hdpe-red-faded"}
    green = {"region": "grips-hdpe", "material": "hdpe-green-faded"}
    parts = [
        (E("footing", "footing", 0.86, [[0, -0.25], [0.4, -0.25], [0.4, 0.25], [0, 0.25]], -0.25, 0.25, regions=["footing-concrete", "plates-steel"], material="concrete-c20-25"), (1.0, 1.0, 1.0)),
        (R("spring", "spring-1", 0.27, [[-0.018, 0], [-0.018, 0.1], [0.302, 0.1], [0.302, 0]], region="spring-steel", material="spring-steel-painted"), (2.0, 2.0, 2.0)),
        (E("panel-left", "body", 0.56, ANIMAL, 0.08, 0.099, **red), (2.5, 2.6, 3.0)),
        (E("seat", "body", 0.42, [[-0.15, 0], [0.15, 0], [0.15, 0.21], [-0.15, 0.21]], -0.08, 0.08, regions=["seat-hdpe", "tubes-steel"], material="hdpe-blue-faded"), (2.6, 2.5, 2.5)),
        (E("panel-right", "body", 0.5, ANIMAL, -0.099, -0.08, **red), (2.7, 2.61, 3.01)),
        (E("footrest", "body", 0.32, bar(0.13, 0.025), -0.2, 0.2, **green), (3.0, 2.55, 2.3)),
        (E("handle", "body", 0.32, bar(0.27, 0.34), -0.2, 0.2, **green), (3.1, 2.58, 2.7)),
    ]
    decisions = {
        "silhouette": text("An animal on a spring, 1.9 mm long and 2.4 mm high on paper with its footing: the two side panels with the animal outline (950 mm long, 500 mm high, 19 mm thick, 160 mm apart), the seat block between them, handle and footrest as two bars of 75 mm across both panels, the spring as one cylinder of 200 mm and the concrete footing of 500 mm below the ground line, the true views of the 1:500 body. Panels, seat and bars are swept profiles on the body bone, so the animal rocks in the three views.",
                           "Ein Tier auf einer Feder, auf Papier mit Fundament 1,9 mm lang und 2,4 mm hoch: die zwei Seitenplatten mit dem Tierumriss (950 mm lang, 500 mm hoch, 19 mm dick, 160 mm auseinander), der Sitzblock dazwischen, Griff und Fussraste als zwei Stangen von 75 mm quer durch beide Platten, die Feder als ein Zylinder von 200 mm und das Betonfundament von 500 mm unter der Bodenlinie, die wahren Ansichten des 1:500-Körpers. Platten, Sitz und Stangen sind gezogene Profile am Körperknochen, das Tier wippt deshalb in den drei Ansichten."),
        "retained": text("Footing, spring, both panels, seat, handle and footrest.", "Fundament, Feder, beide Platten, Sitz, Griff und Fussraste."),
        "merged": text("The coil is its envelope cylinder on the lowest spring bone; base plate, clamp plates and frame tubes join the footing and the seat; the animal outline loses one of its fourteen points.", "Die Wendel ist ihr Hüllzylinder am untersten Federknochen; Grundplatte, Klemmplatten und Rahmenrohre gehen in Fundament und Sitz auf; der Tierumriss verliert einen seiner vierzehn Punkte."),
        "omitted": text("The turns of the spring, the plates, the bolts, the eye and the tubes.", "Die Windungen der Feder, die Platten, die Schrauben, das Auge und die Rohre."),
        "thinElements": text("Nothing is thickened: the 19 mm panels are 0.04 mm on paper in front view and plan and are carried by the body pen of 0.2 mm (0.24 mm with their own thickness).", "Nichts ist verdickt: die 19 mm dicken Platten messen in Vorderansicht und Draufsicht 0,04 mm auf Papier und werden vom Körperstift von 0,2 mm getragen (mit ihrer eigenen Dicke 0,24 mm)."),
        "hatching": text("None.", "Keine."),
        "styles": text("Footing 0.86, spring 0.27, panels 0.56 and 0.5, seat 0.42, bars 0.32; one body pen of 0.2 mm.", "Fundament 0,86, Feder 0,27, Platten 0,56 und 0,5, Sitz 0,42, Stangen 0,32; ein Körperstift von 0,2 mm."),
        "overlays": text("Footing with plates, spring, panels, seat with tubes and grips carry the seven regions.", "Fundament mit Platten, Feder, Platten, Sitz mit Rohren und Griffe tragen die sieben Regionen."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.04, retro=0.005)


run(real, styles)
