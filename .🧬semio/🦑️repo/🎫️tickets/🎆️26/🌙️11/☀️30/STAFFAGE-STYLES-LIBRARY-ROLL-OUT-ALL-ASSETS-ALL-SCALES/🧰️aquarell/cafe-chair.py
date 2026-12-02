"""🪑 Café chair in aquarell at 1:100, 1:200 and 1:500: ultramarine brush lines for the steel tubes, pale burnt-sienna boards with a full sienna touch, painted with an ever bigger brush. Every number is placed by hand."""
from board import *

PATH = "🛋️furniture/cafe-chair"
TUBE, WOOD, DEEP, COOL = "ultramarine", "burnt-sienna-pale", "burnt-sienna", "shadow-blue"
STEEL, BEECH = "steel-tube", "beech-timber"


def chair_100():
    s = Sheet(PATH, 100)
    s.pencil(E_, "stretcher", "stretcher", [(0.03, 0.15), (0.24, 0.146), (0.445, 0.151)], 1)
    s.wash(E_, "leg-rear", "leg-rear", [(-0.013, 0.0), (0.017, 0.0), (0.05, 0.23), (0.077, 0.445), (0.045, 0.447), (0.018, 0.23)], TUBE, 0.5, 2, curve=False)
    s.wash(E_, "leg-front", "leg-front", [(0.44, 0.0), (0.47, 0.0), (0.462, 0.22), (0.452, 0.448), (0.42, 0.447), (0.432, 0.22)], TUBE, 0.5, 2, curve=False)
    s.wash(E_, "post", "back", [(0.045, 0.445), (0.077, 0.445), (0.05, 0.66), (0.02, 0.872), (0.004, 0.88), (-0.012, 0.872), (0.018, 0.66)], TUBE, 0.5, 2.5, curve=False)
    s.wash(E_, "apron", "seat", [(0.062, 0.388), (0.25, 0.395), (0.438, 0.4), (0.44, 0.445), (0.06, 0.44)], TUBE, 0.5, 3, curve=False)
    s.wash(E_, "seat", "seat", [(0.045, 0.438), (0.26, 0.444), (0.474, 0.45), (0.475, 0.47), (0.26, 0.466), (0.046, 0.46)], WOOD, 0.85, 3.5, curve=False)
    s.wash(E_, "backrest", "back", [(0.03, 0.705), (0.06, 0.708), (0.048, 0.79), (0.036, 0.87), (0.008, 0.868), (0.02, 0.788)], WOOD, 0.85, 3.6, curve=False)

    s.wash(F_, "post-r", "back", [(-0.208, 0.445), (-0.178, 0.445), (-0.179, 0.66), (-0.178, 0.874), (-0.193, 0.881), (-0.208, 0.874), (-0.207, 0.66)], TUBE, 0.5, 1.5, curve=False)
    s.wash(F_, "post-l", "back", [(0.178, 0.445), (0.208, 0.445), (0.207, 0.65), (0.208, 0.873), (0.194, 0.881), (0.179, 0.874), (0.178, 0.65)], TUBE, 0.5, 1.5, curve=False)
    s.wash(F_, "rail", "back", [(-0.202, 0.584), (0.0, 0.58), (0.201, 0.585), (0.2, 0.64), (0.0, 0.643), (-0.203, 0.638)], WOOD, 0.85, 2, curve=False)
    s.wash(F_, "backrest", "back", [(-0.207, 0.705), (0.0, 0.7), (0.207, 0.706), (0.206, 0.79), (0.207, 0.87), (0.0, 0.876), (-0.207, 0.869), (-0.206, 0.79)], WOOD, 0.85, 2, curve=False)
    s.glaze(F_, "backrest-shade", "back", [(0.03, 0.714, K), (0.196, 0.716, K), (0.197, 0.862, K), (0.06, 0.86), (0.0, 0.8)], DEEP, 0.65, 2.05)
    s.glaze(F_, "backrest-cool", "back", [(0.08, 0.716), (0.194, 0.718, K), (0.195, 0.755), (0.12, 0.752)], COOL, 0.75, 2.06)
    s.wash(F_, "apron", "seat", [(-0.2, 0.388), (0.2, 0.39), (0.201, 0.446), (-0.2, 0.445)], TUBE, 0.5, 3, curve=False)
    s.wash(F_, "seat", "seat", [(-0.215, 0.44), (0.0, 0.437), (0.215, 0.441), (0.213, 0.47), (0.0, 0.472), (-0.214, 0.469)], WOOD, 0.85, 3.5, curve=False)
    s.wash(F_, "leg-front-r", "leg-front", [(-0.218, 0.0), (-0.188, 0.0), (-0.185, 0.22), (-0.182, 0.445), (-0.212, 0.446), (-0.215, 0.22)], TUBE, 0.5, 4, curve=False)
    s.wash(F_, "leg-front-l", "leg-front", [(0.188, 0.0), (0.218, 0.0), (0.215, 0.23), (0.212, 0.445), (0.182, 0.446), (0.185, 0.23)], TUBE, 0.5, 4, curve=False)

    s.ground(P_, "ground-wash", "ground", [(0.03, -0.25), (0.3, -0.3), (0.55, -0.26), (0.6, 0.0), (0.55, 0.16), (0.49, -0.02), (0.45, -0.21), (0.2, -0.232)])
    s.wash(P_, "seat", "seat", [(0.047, -0.19), (0.25, -0.203), (0.455, -0.213), (0.474, -0.19), (0.475, 0.0), (0.474, 0.19), (0.455, 0.213), (0.25, 0.205), (0.046, 0.191), (0.044, 0.0)], WOOD, 0.85, 3.5, curve=False)
    s.glaze(P_, "seat-shade", "seat", [(0.22, -0.19), (0.45, -0.2, K), (0.465, -0.18), (0.464, 0.15), (0.43, 0.17), (0.41, 0.0), (0.33, -0.1)], DEEP, 0.65, 3.55)
    s.glaze(P_, "seat-cool", "seat", [(0.34, -0.19), (0.45, -0.192, K), (0.46, -0.06), (0.42, -0.13)], COOL, 0.75, 3.56)
    s.pencil(P_, "grain", "seat", [(0.16, 0.06), (0.28, 0.068), (0.4, 0.058)], 3.6)
    s.wash(P_, "rail", "back", [(0.044, -0.2), (0.036, 0.0), (0.043, 0.2), (0.066, 0.199), (0.06, 0.0), (0.067, -0.199)], WOOD, 0.85, 3.6, curve=False)
    s.wash(P_, "backrest", "back", [(-0.006, -0.207), (-0.013, 0.0), (-0.005, 0.207), (0.03, 0.206), (0.022, 0.0), (0.031, -0.206)], WOOD, 0.85, 3.7, curve=False)
    s.wash(P_, "post-r", "back", [(-0.012, -0.208), (0.016, -0.209), (0.017, -0.18), (-0.011, -0.179)], TUBE, 0.5, 3.8, curve=False)
    s.wash(P_, "post-l", "back", [(-0.011, 0.179), (0.017, 0.18), (0.016, 0.209), (-0.012, 0.208)], TUBE, 0.5, 3.8, curve=False)

    body = []
    for side, k in (("l", 1), ("r", -1)):
        body += [
            stroke(f"leg-rear-{side}", "leg-rear", STEEL, TUBE, (0.015, 0, 0.2 * k), (0.449, 0, 0.186 * k), 0.015, 0.015, tone=0.3),
            stroke(f"leg-front-{side}", "leg-front", STEEL, TUBE, (0.015, 0, 0.203 * k), (0.448, 0, 0.19 * k), 0.015, 0.015, tone=0.3),
            stroke(f"post-{side}", "back", STEEL, TUBE, (0.0, 0, 0.186 * k), (0.426, 0.002, 0.193 * k), 0.015, 0.015, tone=0.3),
            stroke(f"stretcher-{side}", "stretcher", STEEL, "graphite", (0, 0, 0.196 * k), (0.428, 0, 0.2 * k), 0.008, 0.008, role="detail", tone=0.35),
        ]
    body += [
        slab("apron", "seat", BEECH, TUBE, (0.39, 0.05, 0.37), (0.2, -0.037, 0), round=0.012, tone=0.35),
        soft("seat", "seat", BEECH, WOOD, [(0.0, -0.001, 0, 0.008, 0.18, 4), (0.03, -0.001, 0, 0.014, 0.2, 5), (0.25, 0, 0, 0.015, 0.21, 5), (0.41, -0.001, 0, 0.014, 0.213, 5), (0.43, -0.001, 0, 0.007, 0.19, 4)], tone=0.65),
        soft("seat-shade", "seat", BEECH, DEEP, [(0.14, -0.008, -0.02, 0.006, 0.13, 4), (0.2, -0.009, -0.024, 0.012, 0.17, 5), (0.32, -0.009, -0.024, 0.013, 0.186, 5), (0.415, -0.009, -0.024, 0.012, 0.19, 5), (0.434, -0.009, -0.024, 0.006, 0.17, 4)], role="texture", tone=0.45),
        blob("seat-cool", "seat", BEECH, COOL, (0.39, 0.006, -0.16), (0.04, 0.012, 0.04), role="texture", tone=0.4),
        soft("backrest", "back", BEECH, WOOD, [(0.343, -0.024, -0.207, 0.06, 0.006, 3), (0.343, -0.02, -0.19, 0.082, 0.013, 4), (0.345, -0.006, 0, 0.086, 0.015, 5), (0.342, -0.02, 0.19, 0.082, 0.013, 4), (0.342, -0.024, 0.207, 0.06, 0.006, 3)], limb=False, tone=0.65),
        soft("backrest-shade", "back", BEECH, DEEP, [(0.325, -0.008, 0.0, 0.05, 0.006, 3), (0.322, -0.014, 0.1, 0.068, 0.014, 5), (0.32, -0.026, 0.19, 0.066, 0.013, 4), (0.32, -0.03, 0.208, 0.045, 0.006, 3)], limb=False, role="texture", tone=0.45),
        blob("backrest-cool", "back", BEECH, COOL, (0.275, -0.03, 0.15), (0.022, 0.01, 0.05), role="texture", tone=0.4),
        soft("rail", "back", BEECH, WOOD, [(0.167, -0.024, -0.203, 0.02, 0.006, 3), (0.167, -0.02, -0.19, 0.028, 0.012, 4), (0.168, -0.005, 0, 0.03, 0.014, 5), (0.166, -0.02, 0.19, 0.028, 0.012, 4), (0.166, -0.024, 0.203, 0.02, 0.006, 3)], limb=False, tone=0.65),
    ]
    s.body(body)
    s.decisions = {
        "essence": text("The chair at half the size: each steel tube is one ultramarine brush line of the smallest width, seat and backrest are pale burnt-sienna boards with a single full sienna wash and one cool touch on the shadow side of the view that shows them flat. The ultramarine puddle stays in plan.", "Der Stuhl in halber Größe: jedes Stahlrohr ist ein Ultramarin-Pinselstrich in der kleinsten Breite, Sitz und Lehne sind Bretter in heller gebrannter Siena mit einer einzigen vollen Siena-Lavierung und einem kühlen Tupfer auf der Schattenseite jener Ansicht, die sie flach zeigt. Die Ultramarin-Pfütze bleibt im Grundriss."),
        "proportions": text("Seat height 0.45 m, overall 0.88 m high, 0.49 m long and 0.43 m wide. Tubes and board edges are painted 30 mm wide (0.3 mm on paper) instead of 25 and 15 to 18 mm.", "Sitzhöhe 0,45 m, Gesamthöhe 0,88 m, Länge 0,49 m und Breite 0,43 m. Rohre und Brettkanten sind 30 mm breit gemalt (0,3 mm auf dem Papier) statt 25 und 15 bis 18 mm."),
        "simplified": text("The stretcher is a pencil line; the rear legs hide behind the front legs in the front view and the front legs under the seat in plan; the rail merges into the post in the side view; one grain stroke is left in plan.", "Der Steg ist eine Bleistiftlinie; die Hinterbeine verschwinden in der Vorderansicht hinter den Vorderbeinen und die Vorderbeine im Grundriss unter dem Sitz; die Querleiste geht in der Seitenansicht im Pfosten auf; im Grundriss bleibt ein Maserungsstrich."),
        "omitted": text("Second washes of seat and backrest edge-on, shade of the rail, grain of the backrest, glides, post caps, seat notches, screws.", "Zweite Lavierungen von Sitz und Lehne in Kantenansicht, Schatten der Querleiste, Maserung der Lehne, Gleiter, Pfostenkappen, Sitzausklinkungen, Schrauben."),
    }
    s.volume_decisions = {
        "essence": text("Sixteen soft bodies: six ultramarine tube strokes, two thin graphite stretchers, one pillow block for the apron, pillow boards for seat, backrest and rail; the sienna second wash of the seat stands proud at its front and right, that of the backrest on its left, each with a small cool blob.", "Sechzehn weiche Körper: sechs Ultramarin-Rohrstriche, zwei dünne Graphitstege, ein Kissenblock für die Zarge, Kissenbretter für Sitz, Lehne und Querleiste; die zweite Siena-Lavierung des Sitzes steht vorn und rechts vor, jene der Lehne links, jede mit einem kleinen kühlen Tupfer."),
        "proportions": text("As the 1:100 drawing: tubes 30 mm, boards 28 to 30 mm thick, second washes proud by 6 to 10 mm.", "Wie die Zeichnung 1:100: Rohre 30 mm, Bretter 28 bis 30 mm dick, zweite Lavierungen stehen 6 bis 10 mm vor."),
        "simplified": text("Tubes are plain capsules without bow; the four apron rails are one block.", "Rohre sind schlichte Kapseln ohne Bogen; die vier Zargen sind ein Block."),
        "omitted": text("Grain strokes, shade of the rail, glides, caps; the ground puddle (paint on the paper).", "Maserungsstriche, Schatten der Querleiste, Gleiter, Kappen; die Bodenpfütze (Farbe auf dem Papier)."),
    }
    s.write()


def chair_200():
    s = Sheet(PATH, 200)
    s.wash(E_, "leg-rear", "leg-rear", [(-0.012, 0.0), (0.038, 0.0), (0.068, 0.23), (0.092, 0.445), (0.04, 0.447), (0.012, 0.23)], TUBE, 0.5, 2, curve=False)
    s.wash(E_, "leg-front", "leg-front", [(0.426, 0.0), (0.476, 0.0), (0.468, 0.22), (0.46, 0.448), (0.41, 0.447), (0.418, 0.22)], TUBE, 0.5, 2, curve=False)
    s.wash(E_, "post", "back", [(0.04, 0.445), (0.092, 0.445), (0.06, 0.67), (0.034, 0.876), (-0.012, 0.872), (0.012, 0.66)], TUBE, 0.5, 2.5, curve=False)
    s.wash(E_, "seat", "seat", [(0.05, 0.39), (0.26, 0.396), (0.474, 0.402), (0.476, 0.468), (0.26, 0.464), (0.048, 0.458)], WOOD, 0.85, 3.5, curve=False)
    s.glaze(E_, "seat-shade", "seat", [(0.1, 0.396), (0.3, 0.402), (0.468, 0.408, K), (0.468, 0.435), (0.28, 0.43)], DEEP, 0.65, 3.55)
    s.wash(E_, "backrest", "back", [(0.022, 0.7), (0.074, 0.706), (0.056, 0.79), (0.044, 0.874), (-0.006, 0.868), (0.008, 0.786)], WOOD, 0.85, 3.6, curve=False)

    s.wash(F_, "post-r", "back", [(-0.214, 0.445), (-0.166, 0.445), (-0.168, 0.876), (-0.214, 0.874)], TUBE, 0.5, 1.5, curve=False)
    s.wash(F_, "post-l", "back", [(0.166, 0.445), (0.214, 0.445), (0.214, 0.875), (0.168, 0.876)], TUBE, 0.5, 1.5, curve=False)
    s.wash(F_, "rail", "back", [(-0.2, 0.58), (0.2, 0.582), (0.2, 0.642), (-0.2, 0.64)], WOOD, 0.85, 2, curve=False)
    s.wash(F_, "backrest", "back", [(-0.212, 0.7), (0.0, 0.696), (0.212, 0.702), (0.21, 0.874), (0.0, 0.878), (-0.212, 0.872)], WOOD, 0.85, 2, curve=False)
    s.glaze(F_, "backrest-shade", "back", [(0.02, 0.71), (0.2, 0.712, K), (0.2, 0.864, K), (0.07, 0.86), (-0.01, 0.79)], DEEP, 0.65, 2.05)
    s.wash(F_, "seat", "seat", [(-0.216, 0.39), (0.216, 0.392), (0.214, 0.468), (0.0, 0.47), (-0.215, 0.466)], WOOD, 0.85, 3.5, curve=False)
    s.wash(F_, "leg-front-r", "leg-front", [(-0.218, 0.0), (-0.168, 0.0), (-0.166, 0.445), (-0.214, 0.446)], TUBE, 0.5, 4, curve=False)
    s.wash(F_, "leg-front-l", "leg-front", [(0.168, 0.0), (0.218, 0.0), (0.214, 0.446), (0.166, 0.445)], TUBE, 0.5, 4, curve=False)

    s.ground(P_, "ground-wash", "ground", [(0.05, -0.25), (0.35, -0.31), (0.58, -0.22), (0.58, 0.12), (0.5, -0.05), (0.42, -0.22)])
    s.wash(P_, "seat", "seat", [(0.046, -0.19), (0.25, -0.205), (0.455, -0.213), (0.475, 0.0), (0.455, 0.213), (0.25, 0.206), (0.046, 0.19)], WOOD, 0.85, 3.5, curve=False)
    s.glaze(P_, "seat-shade", "seat", [(0.24, -0.19), (0.45, -0.198, K), (0.464, 0.1), (0.42, 0.05), (0.36, -0.1)], DEEP, 0.65, 3.55)
    s.wash(P_, "backrest", "back", [(-0.012, -0.21), (-0.013, 0.0), (-0.011, 0.21), (0.04, 0.208), (0.032, 0.0), (0.041, -0.208)], WOOD, 0.85, 3.7, curve=False)

    body = []
    for side, k in (("l", 1), ("r", -1)):
        body += [
            stroke(f"leg-rear-{side}", "leg-rear", STEEL, TUBE, (0.027, -0.012, 0.19 * k), (0.449, -0.012, 0.184 * k), 0.024, 0.024, tone=0.3),
            stroke(f"leg-front-{side}", "leg-front", STEEL, TUBE, (0.026, 0.003, 0.193 * k), (0.448, 0.003, 0.186 * k), 0.024, 0.024, tone=0.3),
            stroke(f"post-{side}", "back", STEEL, TUBE, (0.0, -0.012, 0.186 * k), (0.418, -0.01, 0.19 * k), 0.024, 0.024, tone=0.3),
        ]
    body += [
        soft("seat", "seat", BEECH, WOOD, [(0.0, -0.025, 0, 0.02, 0.18, 4), (0.04, -0.025, 0, 0.036, 0.2, 5), (0.25, -0.024, 0, 0.038, 0.21, 5), (0.41, -0.025, 0, 0.036, 0.213, 5), (0.431, -0.025, 0, 0.018, 0.19, 4)], tone=0.65),
        soft("seat-shade", "seat", BEECH, DEEP, [(0.16, -0.046, -0.02, 0.012, 0.13, 4), (0.24, -0.05, -0.024, 0.026, 0.17, 5), (0.412, -0.05, -0.024, 0.026, 0.192, 5), (0.434, -0.05, -0.024, 0.012, 0.17, 4)], role="texture", tone=0.45),
        soft("backrest", "back", BEECH, WOOD, [(0.343, -0.026, -0.208, 0.06, 0.012, 3), (0.343, -0.02, -0.19, 0.084, 0.022, 4), (0.345, -0.006, 0, 0.088, 0.025, 5), (0.342, -0.02, 0.19, 0.084, 0.022, 4), (0.342, -0.026, 0.208, 0.06, 0.012, 3)], limb=False, tone=0.65),
        soft("backrest-shade", "back", BEECH, DEEP, [(0.32, -0.012, 0.02, 0.04, 0.012, 3), (0.318, -0.022, 0.1, 0.066, 0.024, 5), (0.318, -0.034, 0.19, 0.064, 0.022, 4), (0.318, -0.04, 0.209, 0.044, 0.01, 3)], limb=False, role="texture", tone=0.45),
        soft("rail", "back", BEECH, WOOD, [(0.167, -0.024, -0.2, 0.02, 0.01, 3), (0.168, -0.006, 0, 0.03, 0.022, 5), (0.166, -0.024, 0.2, 0.02, 0.01, 3)], limb=False, tone=0.65),
    ]
    s.body(body)
    s.decisions = {
        "essence": text("A quarter of the size: the frame is six short ultramarine strokes of a bigger brush, the seat with its apron one warm pale sienna band, the backrest one board; a single touch of full burnt sienna per view sits on the shadow side. The puddle stays in plan.", "Ein Viertel der Größe: das Gestell besteht aus sechs kurzen Ultramarinstrichen eines größeren Pinsels, der Sitz samt Zarge ist ein warmes Band in heller Siena, die Lehne ein Brett; ein einziger Tupfer voller gebrannter Siena je Ansicht sitzt auf der Schattenseite. Die Pfütze bleibt im Grundriss."),
        "proportions": text("Seat height 0.45 m, 0.88 m high, 0.49 m long, 0.43 m wide; tubes and board edges are painted about 50 mm wide (0.25 mm on paper), the seat band 75 mm.", "Sitzhöhe 0,45 m, 0,88 m hoch, 0,49 m lang, 0,43 m breit; Rohre und Brettkanten sind etwa 50 mm breit gemalt (0,25 mm auf dem Papier), das Sitzband 75 mm."),
        "simplified": text("Seat board and apron are one wash in the colour of the wood; posts and backrest are one shape in plan; one second wash per view.", "Sitzbrett und Zarge sind eine Lavierung in der Farbe des Holzes; Pfosten und Lehne sind im Grundriss eine Form; eine zweite Lavierung je Ansicht."),
        "omitted": text("Stretchers, rear legs in the front view, front legs and rail in plan, cool touches, grain, glides and caps.", "Stege, Hinterbeine in der Vorderansicht, Vorderbeine und Querleiste im Grundriss, kühle Tupfer, Maserung, Gleiter und Kappen."),
    }
    s.volume_decisions = {
        "essence": text("Eleven soft bodies: six thick ultramarine tube strokes, a seat pillow that takes the apron in, the backrest pillow and the rail; one sienna body proud under the front right of the seat and one on the left of the backrest.", "Elf weiche Körper: sechs dicke Ultramarin-Rohrstriche, ein Sitzkissen, das die Zarge aufnimmt, das Lehnenkissen und die Querleiste; ein Siena-Körper steht vorn rechts unter dem Sitz vor und einer links an der Lehne."),
        "proportions": text("As the 1:200 drawing: tubes 48 mm, seat pillow 76 mm, boards 50 mm thick; second washes proud by 10 to 15 mm.", "Wie die Zeichnung 1:200: Rohre 48 mm, Sitzkissen 76 mm, Bretter 50 mm dick; zweite Lavierungen stehen 10 bis 15 mm vor."),
        "simplified": text("Seat and apron are one loft; tubes are capsules.", "Sitz und Zarge sind ein Loft; Rohre sind Kapseln."),
        "omitted": text("Stretchers, cool blobs, grain; the ground puddle (paint on the paper).", "Stege, kühle Tupfer, Maserung; die Bodenpfütze (Farbe auf dem Papier)."),
    }
    s.write()


def chair_500():
    s = Sheet(PATH, 500)
    s.wash(E_, "frame", "ground", [(-0.013, 0.0), (0.07, 0.0), (0.1, 0.38), (0.4, 0.385), (0.405, 0.0), (0.477, 0.0), (0.477, 0.47), (0.1, 0.462), (0.07, 0.87), (-0.012, 0.878), (0.0, 0.45)], TUBE, 0.5, 2, curve=False)
    s.glaze(E_, "backrest", "back", [(0.0, 0.69), (0.085, 0.7), (0.07, 0.868), (-0.01, 0.874)], DEEP, 0.65, 3.6)

    s.wash(F_, "frame", "ground", [(-0.218, 0.0), (-0.14, 0.0), (-0.135, 0.38), (0.135, 0.382), (0.14, 0.0), (0.218, 0.0), (0.216, 0.878), (-0.216, 0.875)], TUBE, 0.5, 1.5, curve=False, holes=([(-0.13, 0.48), (0.13, 0.482), (0.13, 0.68), (-0.13, 0.678)],))
    s.wash(F_, "backrest", "back", [(-0.216, 0.69), (0.216, 0.692), (0.215, 0.878), (-0.216, 0.875)], WOOD, 0.85, 2, curve=False)
    s.glaze(F_, "drop", "back", [(0.0, 0.7), (0.205, 0.702, K), (0.205, 0.866, K), (0.06, 0.86)], DEEP, 0.65, 2.05)

    s.ground(P_, "ground-wash", "ground", [(0.1, -0.26), (0.45, -0.3), (0.6, -0.1), (0.52, 0.1), (0.46, -0.2)])
    s.wash(P_, "seat", "seat", [(0.04, -0.2), (0.45, -0.213), (0.477, 0.0), (0.45, 0.213), (0.04, 0.2)], WOOD, 0.85, 3.5, curve=False)
    s.glaze(P_, "drop", "seat", [(0.26, -0.19), (0.45, -0.198, K), (0.465, 0.02), (0.38, -0.06)], DEEP, 0.65, 3.55)
    s.wash(P_, "back", "back", [(-0.013, -0.215), (0.075, -0.213), (0.07, 0.213), (-0.013, 0.215)], TUBE, 0.5, 3.7, curve=False)

    body = []
    for side, k in (("l", 1), ("r", -1)):
        body += [
            stroke(f"rear-{side}", "ground", STEEL, TUBE, (0.03, 0.042, 0.176 * k), (0.029, 0.838, 0.176 * k), 0.042, 0.042, tone=0.3),
            stroke(f"front-{side}", "ground", STEEL, TUBE, (0.435, 0.042, 0.176 * k), (0.434, 0.4, 0.176 * k), 0.042, 0.042, tone=0.3),
        ]
    body += [
        slab("seat", "seat", BEECH, WOOD, (0.42, 0.08, 0.43), (0.21, -0.026, 0), round=0.03, tone=0.65),
        slab("backrest", "back", BEECH, DEEP, (0.18, 0.06, 0.43), (0.345, -0.01, 0), round=0.025, role="texture", tone=0.45),
    ]
    s.body(body)
    s.decisions = {
        "essence": text("The chair as a sign, under 2 mm on the paper: the whole steel frame is one ultramarine wash in the shape of the chair, with one touch of burnt sienna for the wood of the back; in plan a pale sienna seat with one drop and the blue bar of the back. The ultramarine dash on the ground stays in plan.", "Der Stuhl als Zeichen, unter 2 mm auf dem Papier: das ganze Stahlgestell ist eine Ultramarin-Lavierung in der Form des Stuhls, mit einem Tupfer gebrannter Siena für das Holz der Lehne; im Grundriss ein Sitz in heller Siena mit einem Tropfen und dem blauen Balken der Lehne. Der Ultramarin-Strich am Boden bleibt im Grundriss."),
        "proportions": text("0.49 m long, 0.43 m wide, 0.88 m high, seat at 0.47 m; legs and posts are painted 80 mm wide (0.16 mm on paper).", "0,49 m lang, 0,43 m breit, 0,88 m hoch, Sitz auf 0,47 m; Beine und Pfosten sind 80 mm breit gemalt (0,16 mm auf dem Papier)."),
        "simplified": text("Legs, posts, apron and seat are one silhouette wash per elevation (the opening between seat and backrest is reserved paper in the front view); rail and backrest are one board.", "Beine, Pfosten, Zarge und Sitz sind je Ansicht eine Umrisslavierung (die Öffnung zwischen Sitz und Lehne ist in der Vorderansicht freigelassenes Papier); Querleiste und Lehne sind ein Brett."),
        "omitted": text("Stretchers, rail, every pencil line, cool touches, the pale first wash of the wood in the side view.", "Stege, Querleiste, jede Bleistiftlinie, kühle Tupfer, die helle erste Lavierung des Holzes in der Seitenansicht."),
    }
    s.volume_decisions = {
        "essence": text("Six bodies: four thick ultramarine strokes (two from the floor to the top of the back, two front legs), a soft pale sienna seat block and the backrest as the touch of full sienna.", "Sechs Körper: vier dicke Ultramarinstriche (zwei vom Boden bis zur Lehnenoberkante, zwei Vorderbeine), ein weicher Sitzblock in heller Siena und die Lehne als Tupfer voller Siena."),
        "proportions": text("As the 1:500 drawing: strokes 84 mm thick, seat block 80 mm, backrest 60 mm.", "Wie die Zeichnung 1:500: Striche 84 mm dick, Sitzblock 80 mm, Lehne 60 mm."),
        "simplified": text("Rear leg and post are one straight stroke without the rake; seat and apron one block.", "Hinterbein und Pfosten sind ein gerader Strich ohne Neigung; Sitz und Zarge ein Block."),
        "omitted": text("Stretchers, rail, shades; the ground dash (paint on the paper).", "Stege, Querleiste, Schatten; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


chair_100()
chair_200()
chair_500()
