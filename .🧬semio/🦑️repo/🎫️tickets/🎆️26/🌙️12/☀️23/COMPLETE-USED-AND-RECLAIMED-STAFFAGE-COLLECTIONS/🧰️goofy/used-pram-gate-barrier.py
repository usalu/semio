"""🚧 Goofy used park entrance barrier: every number placed by hand (rest-pose metres: ahead along the path, up from the path surface, left across it; a bow is typed once by its distance from the outer post and mirrored for bow B).

Usage: python3 used-pram-gate-barrier.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-pram-gate-barrier.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-pram-gate-barrier"
WHITE, RED, ZINC, RUST, GALV, CONCRETE, GRAVEL = "steel-white-coated", "steel-red-banded", "steel-scuffed-zinc", "steel-rusted", "steel-galvanised-weathered", "concrete-c20", "gravel-water-bound"
BOWS = (("a", -0.78, 1), ("b", 0.78, -1))


def tube(k, id, bone, swatch, material, points, start=None, stop=None, guide=(1.0, 0.0, 0.0)):
    """🌭 A round hose of twenty sides along (ahead, up, left, radius): fine enough that the 3D contour draws its outline and no facets; `guide` keeps the rings from twisting."""
    unit = lambda v: tuple(c / math.sqrt(sum(d * d for d in v)) for c in v)
    dot = lambda a, b: sum(a[i] * b[i] for i in range(3))
    sections, vertices, last = [], [], len(points) - 1
    for i, p in enumerate(points):
        a, b = points[max(i - 1, 0)], points[min(i + 1, last)]
        t = unit(start if i == 0 and start else stop if i == last and stop else tuple(b[c] - a[c] for c in range(3)))
        e = unit(tuple(guide[c] - dot(guide, t) * t[c] for c in range(3)))
        f = (t[1] * e[2] - t[2] * e[1], t[2] * e[0] - t[0] * e[2], t[0] * e[1] - t[1] * e[0])
        sections.append({"at": k.point(bone, p[:3]), "rx": round(p[3], 4), "ry": round(p[3], 4), "rotation": k.rotation(bone, e, f)})
        for side in range(20):
            c, d = p[3] * math.cos(math.pi * side / 10), p[3] * math.sin(math.pi * side / 10)
            vertices.append(k.point(bone, tuple(p[n] + e[n] * c + f[n] * d for n in range(3))))
    vertices += [k.point(bone, points[0][:3]), k.point(bone, points[-1][:3])]
    triangles = []
    for side in range(20):
        after = (side + 1) % 20
        triangles += [[20 * last + 20, after, side], [20 * last + 21, 20 * last + side, 20 * last + after]]
        for ring in range(0, 20 * last, 20):
            triangles += [[ring + side, ring + after, ring + 20 + after], [ring + side, ring + 20 + after, ring + 20 + side]]
    k.solid(id, "polyhedron", bone, swatch, material, "body", {"vertices": vertices, "triangles": triangles})
    k._both(id, bone, swatch, material, "body", sections, tuple(sum(p[c] for p in points) / len(points) for c in range(3)), None, solid=False)


def stand(k, id, bone, swatch, material, x, z, low, high, r):
    """🥫 An upright band of tube with drawn-in ends."""
    tube(k, id, bone, swatch, material, [(x, low, z, r * 0.86), (x, low + 0.014, z, r), (x, high - 0.014, z, r), (x, high, z, r * 0.86)])


def lie(k, id, bone, swatch, material, x, y, start, end, r):
    """🌭 A band of tube lying across the path with drawn-in ends."""
    a, b = sorted((start, end))
    tube(k, id, bone, swatch, material, [(x, y, a, r * 0.86), (x, y, a + 0.014, r), (x, y, b - 0.014, r), (x, y, b, r * 0.86)])


def rod(k, id, bone, swatch, material, x, y, start, end, r):
    """➖ A thin rail lying across the path with round ends."""
    a, b = sorted((start, end))
    tube(k, id, bone, swatch, material, [(x, y, a - 0.85 * r, r * 0.5), (x, y, a - 0.5 * r, r * 0.85), (x, y, a, r), (x, y, b, r), (x, y, b + 0.5 * r, r * 0.85), (x, y, b + 0.85 * r, r * 0.5)])


def fine(k, pen, *ids):
    """🪶 Gives small parts a thinner contour than the tubes in the three views."""
    for id in ids:
        for view in "efp":
            k.flat[(view, id)][0]["penMm"] = pen


def footings(k, outer, inner, hole):
    """🧊 The four concrete blocks with the open mouth of their sleeve as an ink dot."""
    for name, x, s in BOWS:
        for end, z in (("outer", -s * outer), ("inner", -s * inner)):
            k.box("footing-%s-%s" % (name, end), "ground", "shade", CONCRETE, x, -0.247, z, 0.15, 0.253, 0.15)
            k.near["footing-%s-%s" % (name, end)].update(e=0.01, f=0.01, p=0.248)
            k.bead("hole-%s-%s" % (name, end), "ground", "ink", GALV, (x, 0.012, z), (hole, 0.004, hole))


def character(k):
    k.pen = 0.14
    k.box("path", "path", "shade", GRAVEL, 0.0, -0.05, 0.0, 1.6, 0.05, 1.5)
    k.egg("worn", "path", "cream", GRAVEL, "z", [(-0.88, 1.20, 0.05, 0.004), (-0.82, 1.10, 0.30, 0.004), (-0.72, 0.98, 0.50, 0.004), (-0.58, 0.90, 0.62, 0.004), (-0.42, 0.74, 0.64, 0.004), (-0.26, 0.44, 0.50, 0.004), (-0.12, 0.20, 0.40, 0.004), (0.0, 0.0, 0.36, 0.004), (0.12, -0.20, 0.40, 0.004), (0.26, -0.44, 0.50, 0.004), (0.42, -0.74, 0.64, 0.004), (0.58, -0.90, 0.62, 0.004), (0.72, -0.98, 0.50, 0.004), (0.82, -1.10, 0.30, 0.004), (0.88, -1.20, 0.05, 0.004)], cz=0.004)
    k.bead("gum", "path", "cherry", GRAVEL, (1.15, 0.006, 0.95), (0.050, 0.005, 0.045))
    footings(k, 1.46, 0.05, 0.036)
    for name, x, s in BOWS:
        z = lambda u: s * (u - 1.46)
        outer, inner, rail = "bow-%s-post-outer" % name, "bow-%s-post-inner" % name, "bow-%s-rail" % name
        k.bead("sleeve-%s-outer" % name, "ground", "sky", GALV, (x, 0.008, z(0.0)), (0.066, 0.004, 0.066))
        k.bead("sleeve-%s-inner" % name, "ground", "sky", GALV, (x, 0.008, z(1.41)), (0.066, 0.004, 0.066))
        stand(k, "spigot-%s-outer" % name, outer, "sky", GALV, x, z(0.0), -0.37 - 0.028, -0.03 + 0.028, 0.028)
        stand(k, "spigot-%s-inner" % name, inner, "sky", GALV, x, z(1.41), -0.37 - 0.028, -0.03 + 0.028, 0.028)
        stand(k, "foot-%s-outer" % name, outer, "cherry", RUST, x, z(0.0), 0.0, 0.09, 0.050)
        stand(k, "white-low-%s-outer" % name, outer, "cream", WHITE, x, z(0.0), 0.09, 0.40, 0.040)
        stand(k, "red-%s-outer" % name, outer, "cherry", RED, x, z(0.0), 0.40, 0.56, 0.045)
        stand(k, "white-high-%s-outer" % name, outer, "cream", WHITE, x, z(0.0), 0.56, 0.76, 0.040)
        k.box("lug-%s" % name, outer, "sky", ZINC, x, 0.300, z(-0.055), 0.019, 0.034, 0.020)
        tube(k, "shackle-%s" % name, outer, "ink", GALV, [(x - 0.028, 0.180, z(-0.070), 0.007), (x - 0.028, 0.255, z(-0.070), 0.007), (x - 0.020, 0.277, z(-0.070), 0.007), (x, 0.288, z(-0.070), 0.007), (x + 0.020, 0.277, z(-0.070), 0.007), (x + 0.028, 0.255, z(-0.070), 0.007), (x + 0.028, 0.180, z(-0.070), 0.007)], guide=(0.0, 0.0, 1.0))
        k.box("padlock-%s" % name, outer, "sunflower", GALV, x, 0.155, z(-0.070), 0.044, 0.045, 0.022)
        fine(k, 0.08, "lug-%s" % name, "shackle-%s" % name, "padlock-%s" % name)
        stand(k, "foot-%s-inner" % name, inner, "cherry", RUST, x, z(1.41), 0.0, 0.09, 0.050)
        stand(k, "scuff-%s-inner" % name, inner, "sky", ZINC, x, z(1.41), 0.09, 0.33, 0.040)
        stand(k, "white-low-%s-inner" % name, inner, "cream", WHITE, x, z(1.41), 0.33, 0.40, 0.040)
        stand(k, "red-%s-inner" % name, inner, "cherry", RED, x, z(1.41), 0.40, 0.56, 0.045)
        stand(k, "white-high-%s-inner" % name, inner, "cream", WHITE, x, z(1.41), 0.56, 0.76, 0.040)
        tube(k, "bend-%s-outer" % name, rail, "cream", WHITE, [(x, 0.76, z(0.0), 0.040), (x, 0.837, z(0.015), 0.040), (x, 0.901, z(0.059), 0.040), (x, 0.945, z(0.124), 0.040), (x, 0.96, z(0.20), 0.040)], (0.0, 1.0, 0.0), (0.0, 0.0, s))
        lie(k, "rail-%s-1" % name, rail, "cherry", RED, x, 0.96, z(0.20), z(0.40), 0.045)
        lie(k, "rail-%s-2" % name, rail, "cream", WHITE, x, 0.96, z(0.40), z(0.60), 0.040)
        lie(k, "rail-%s-3" % name, rail, "cherry", RED, x, 0.96, z(0.60), z(0.81), 0.045)
        lie(k, "rail-%s-4" % name, rail, "cream", WHITE, x, 0.96, z(0.81), z(1.01), 0.040)
        lie(k, "rail-%s-5" % name, rail, "cherry", RED, x, 0.96, z(1.01), z(1.21), 0.045)
        tube(k, "bend-%s-inner" % name, rail, "sky", ZINC, [(x, 0.96, z(1.21), 0.040), (x, 0.945, z(1.286), 0.040), (x, 0.901, z(1.351), 0.040), (x, 0.837, z(1.395), 0.040), (x, 0.76, z(1.41), 0.040)], (0.0, 0.0, s), (0.0, -1.0, 0.0))
    tube(k, "knee-a", "bow-a-knee", "cream", WHITE, [(-0.78, 0.50, -1.42, 0.028), (-0.725, 0.50, -1.10, 0.028), (-0.69, 0.50, -0.78, 0.028), (-0.725, 0.50, -0.45, 0.028), (-0.78, 0.50, -0.09, 0.028)])
    rod(k, "knee-b", "bow-b-knee", "cream", WHITE, 0.78, 0.50, 0.09, 1.42, 0.028)
    k.bead("rust-run-b", "bow-b-post-inner", "cherry", RUST, (0.78, 0.66, 0.008), (0.022, 0.050, 0.004))
    for id, low, high, first, last in (("pedal-scratch-1", 0.135, 0.175, -40, 25), ("pedal-scratch-2", 0.200, 0.245, 0, 80), ("pedal-scratch-3", 0.290, 0.275, -30, 15), ("pedal-scratch-4", 0.140, 0.165, 65, 110)):
        turns = [math.radians(first + (last - first) * t / 3) for t in range(4)]
        tube(k, id, "bow-b-post-inner", "ink", ZINC, [(0.78 + 0.041 * math.sin(a), low + (high - low) * t / 3, 0.05 - 0.041 * math.cos(a), r) for t, (a, r) in enumerate(zip(turns, (0.003, 0.006, 0.006, 0.003)))], guide=(0.0, 1.0, 0.0))
        fine(k, 0.04, id)
    for id, low, high, first, last in (("handlebar-scratch-1", 24, 44, -28, 22), ("handlebar-scratch-2", 58, 72, 24, -20), ("handlebar-scratch-3", 14, 30, 62, 100)):
        turns = [(math.radians(low + (high - low) * t / 3), math.radians(first + (last - first) * t / 3)) for t in range(4)]
        tube(k, id, "bow-b-rail", "ink", ZINC, [(0.78 + 0.041 * math.cos(b), 0.76 + (0.20 + 0.041 * math.sin(b)) * math.cos(a), 0.25 - (0.20 + 0.041 * math.sin(b)) * math.sin(a), r) for (a, b), r in zip(turns, (0.003, 0.006, 0.006, 0.003))])
        fine(k, 0.04, id)
    k.bead("sticker-b", "bow-b-rail", "sunflower", WHITE, (0.820, 0.96, 0.96), (0.004, 0.034, 0.060))
    fine(k, 0.05, "sticker-b")
    return (
        text("The character: two fat sausage hoops in cream with swollen cherry bands, standing offset across a cocoa gravel path, each closing one half, with a thin knee rail, cherry rust feet and a sky blue free end where the bikes rub; a cream worn line snakes as an S round the two free ends.", "Die Figur: zwei dicke Wurstbügel in Creme mit geschwollenen kirschroten Binden, versetzt quer über einem kakaobraunen Kiesweg, jeder schliesst eine Hälfte, mit dünnem Knieholm, kirschroten Rostfüssen und himmelblauem freiem Ende, wo die Velos scheuern; eine cremeweisse Trampelspur schlängelt sich als S um die beiden freien Enden."),
        text("Tube 80 mm instead of 60 mm (the top stays at 1.00 m, the bow 1.50 m long), red bands 90 mm, rust feet 100 mm, bends with 200 mm instead of 150 mm radius, knee rail 56 mm instead of 42 mm and bent 90 mm instead of 25 mm on bow A, padlock 88 mm wide; the pen is set to 0.14 mm (0.35 mm contour) because the tubes are only 1.6 mm wide on paper, 0.08 mm on lug and padlock, 0.05 mm on the sticker and 0.04 mm on the scratches.", "Rohr 80 mm statt 60 mm (die Oberkante bleibt auf 1,00 m, der Bügel 1,50 m lang), rote Binden 90 mm, Rostfüsse 100 mm, Bögen mit 200 mm statt 150 mm Radius, Knieholm 56 mm statt 42 mm und an Bügel A um 90 mm statt 25 mm verbogen, Vorhängeschloss 88 mm breit; der Stift ist auf 0,14 mm gesetzt (0,35 mm Kontur), weil die Rohre auf dem Papier nur 1,6 mm breit sind, 0,08 mm an Lasche und Schloss, 0,05 mm am Kleber und 0,04 mm an den Kratzern."),
        text("Every colour band is its own short sausage with drawn-in ends, each bend one hose of five sections, the path a soap bar, the foundations soap bars standing 6 mm proud so that their collars show in the gravel, each sleeve a sky ring with an ink mouth under its post, the worn line a flat cream S of fifteen sections instead of a 25 mm hollow, on each outer post a sky lug with a sunflower padlock on an ink shackle. Traces of use: the sky zinc of the free-end bend and lower free-end post of both bows, the bent knee rail of bow A, four cherry rust feet, the worn line, four ink pedal scratches and a cherry rust run on the free-end post of bow B, three ink handlebar scratches on its sky bend, a sunflower sticker on its rail, a cherry chewing gum on the path.", "Jede Farbbinde ist eine eigene kurze Wurst mit eingezogenen Enden, jeder Bogen ein Schlauch aus fünf Schnitten, der Weg ein Seifenstück, die Fundamente Seifenstücke, die 6 mm vorstehen, damit ihre Kragen im Kies sichtbar sind, jede Hülse ein himmelblauer Ring mit Tintenmund unter ihrem Pfosten, die Trampelspur ein flaches cremeweisses S aus fünfzehn Schnitten statt einer 25 mm tiefen Mulde, an jedem äusseren Pfosten eine himmelblaue Lasche mit sonnengelbem Vorhängeschloss an einem Tintenbügel. Gebrauchsspuren: das himmelblaue Zink am Bogen und am unteren Pfosten des freien Endes beider Bügel, der verbogene Knieholm von Bügel A, vier kirschrote Rostfüsse, die Trampelspur, vier Pedalkratzer in Tinte und ein kirschroter Rostläufer am freien Pfosten von Bügel B, drei Lenkerkratzer in Tinte an seinem himmelblauen Bogen, ein sonnengelber Kleber an seinem Holm, ein kirschroter Kaugummi auf dem Weg."),
        text("Weld seams, the tube wall, the grain of the gravel.", "Schweissnähte, die Rohrwand, das Korn des Kieses."),
    )


def toy(k):
    k.pen = 0.08
    k.box("path", "path", "shade", GRAVEL, 0.0, -0.05, 0.0, 1.6, 0.05, 1.5)
    k.egg("worn", "path", "cream", GRAVEL, "z", [(-0.88, 1.18, 0.06, 0.004), (-0.80, 1.06, 0.36, 0.004), (-0.66, 0.94, 0.58, 0.004), (-0.46, 0.78, 0.66, 0.004), (-0.24, 0.40, 0.50, 0.004), (0.0, 0.0, 0.38, 0.004), (0.24, -0.40, 0.50, 0.004), (0.46, -0.78, 0.66, 0.004), (0.66, -0.94, 0.58, 0.004), (0.80, -1.06, 0.36, 0.004), (0.88, -1.18, 0.06, 0.004)], cz=0.004)
    footings(k, 1.46, 0.05, 0.040)
    for name, x, s in BOWS:
        z = lambda u: s * (u - 1.46)
        outer, inner, rail = "bow-%s-post-outer" % name, "bow-%s-post-inner" % name, "bow-%s-rail" % name
        stand(k, "spigot-%s-outer" % name, outer, "sky", GALV, x, z(0.0), -0.36 - 0.030, -0.04 + 0.030, 0.030)
        stand(k, "spigot-%s-inner" % name, inner, "sky", GALV, x, z(1.41), -0.36 - 0.030, -0.04 + 0.030, 0.030)
        stand(k, "foot-%s-outer" % name, outer, "cherry", RUST, x, z(0.0), 0.0, 0.11, 0.058)
        stand(k, "white-low-%s-outer" % name, outer, "cream", WHITE, x, z(0.0), 0.11, 0.40, 0.046)
        stand(k, "red-%s-outer" % name, outer, "cherry", RED, x, z(0.0), 0.40, 0.58, 0.052)
        stand(k, "white-high-%s-outer" % name, outer, "cream", WHITE, x, z(0.0), 0.58, 0.76, 0.046)
        stand(k, "foot-%s-inner" % name, inner, "cherry", RUST, x, z(1.41), 0.0, 0.11, 0.058)
        stand(k, "scuff-%s-inner" % name, inner, "sky", ZINC, x, z(1.41), 0.11, 0.40, 0.046)
        stand(k, "red-%s-inner" % name, inner, "cherry", RED, x, z(1.41), 0.40, 0.58, 0.052)
        stand(k, "white-high-%s-inner" % name, inner, "cream", WHITE, x, z(1.41), 0.58, 0.76, 0.046)
        tube(k, "bend-%s-outer" % name, rail, "cream", WHITE, [(x, 0.76, z(0.0), 0.046), (x, 0.837, z(0.015), 0.046), (x, 0.901, z(0.059), 0.046), (x, 0.945, z(0.123), 0.046), (x, 0.96, z(0.20), 0.046)], (0.0, 1.0, 0.0), (0.0, 0.0, s))
        lie(k, "rail-%s-1" % name, rail, "cherry", RED, x, 0.96, z(0.20), z(0.50), 0.052)
        lie(k, "rail-%s-2" % name, rail, "cream", WHITE, x, 0.96, z(0.50), z(0.91), 0.046)
        lie(k, "rail-%s-3" % name, rail, "cherry", RED, x, 0.96, z(0.91), z(1.21), 0.052)
        tube(k, "bend-%s-inner" % name, rail, "sky", ZINC, [(x, 0.96, z(1.21), 0.046), (x, 0.945, z(1.287), 0.046), (x, 0.901, z(1.351), 0.046), (x, 0.837, z(1.395), 0.046), (x, 0.76, z(1.41), 0.046)], (0.0, 0.0, s), (0.0, -1.0, 0.0))
    tube(k, "knee-a", "bow-a-knee", "cream", WHITE, [(-0.78, 0.50, -1.42, 0.030), (-0.68, 0.50, -0.76, 0.030), (-0.78, 0.50, -0.09, 0.030)])
    rod(k, "knee-b", "bow-b-knee", "cream", WHITE, 0.78, 0.50, 0.09, 1.42, 0.030)
    return (
        text("The toy: two fat cream hoops with cherry bands offset across a cocoa path, a thin knee rail in each, cherry feet, a sky blue free end, and the cream S of the worn line round the two free ends.", "Das Spielzeug: zwei dicke cremeweisse Bügel mit kirschroten Binden, versetzt über einem kakaobraunen Weg, je ein dünner Knieholm, kirschrote Füsse, ein himmelblaues freies Ende und das cremeweisse S der Trampelspur um die beiden freien Enden."),
        text("Tube 92 mm, red bands 104 mm, rust feet 116 mm thick and 110 mm high, bends with 200 mm radius, knee rail 60 mm and bent 100 mm on bow A; the pen is set to 0.08 mm (0.2 mm contour) on every shape so that the 0.9 mm tubes keep a colour core.", "Rohr 92 mm, rote Binden 104 mm, Rostfüsse 116 mm dick und 110 mm hoch, Bögen mit 200 mm Radius, Knieholm 60 mm und an Bügel A um 100 mm verbogen; der Stift ist an jeder Form auf 0,08 mm gesetzt (0,2 mm Kontur), damit die 0,9 mm breiten Rohre einen Farbkern behalten."),
        text("The top rail has three bands instead of five, a post three bands above its foot, a bend five sections, the worn line eleven, the bent knee rail three; the sleeve is only its ink mouth. Traces of use: the sky zinc of the free ends, the bent knee rail of bow A, the cherry rust feet, the worn line.", "Der Holm hat drei statt fünf Binden, ein Pfosten drei Binden über dem Fuss, ein Bogen fünf Schnitte, die Trampelspur elf, der verbogene Knieholm drei; die Hülse ist nur noch ihr Tintenmund. Gebrauchsspuren: das himmelblaue Zink der freien Enden, der verbogene Knieholm von Bügel A, die kirschroten Rostfüsse, die Trampelspur."),
        text("Lock lugs with their padlocks, pedal and handlebar scratches, sleeve rims, rust run, sticker, chewing gum, the short white band above the scuff and everything omitted at 1:50.", "Schlosslaschen mit ihren Schlössern, Pedal- und Lenkerkratzer, Hülsenränder, Rostläufer, Kleber, Kaugummi, die kurze weisse Binde über der Scheuerstelle und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    k.box("path", "path", "shade", GRAVEL, 0.0, -0.05, 0.0, 1.6, 0.05, 1.5)
    k.egg("worn", "path", "cream", GRAVEL, "z", [(-0.88, 1.16, 0.08, 0.004), (-0.76, 1.00, 0.46, 0.004), (-0.52, 0.84, 0.68, 0.004), (-0.24, 0.40, 0.52, 0.004), (0.0, 0.0, 0.42, 0.004), (0.24, -0.40, 0.52, 0.004), (0.52, -0.84, 0.68, 0.004), (0.76, -1.00, 0.46, 0.004), (0.88, -1.16, 0.08, 0.004)], cz=0.004)
    footings(k, 1.45, 0.06, 0.045)
    for name, x, s in BOWS:
        z = lambda u: s * (u - 1.45)
        outer, inner, rail = "bow-%s-post-outer" % name, "bow-%s-post-inner" % name, "bow-%s-rail" % name
        stand(k, "white-%s-outer" % name, outer, "cream", WHITE, x, z(0.0), 0.0, 0.42, 0.055)
        stand(k, "red-%s-outer" % name, outer, "cherry", RED, x, z(0.0), 0.42, 0.72, 0.062)
        stand(k, "scuff-%s-inner" % name, inner, "sky", ZINC, x, z(1.39), 0.0, 0.42, 0.055)
        stand(k, "white-%s-inner" % name, inner, "cream", WHITE, x, z(1.39), 0.42, 0.72, 0.055)
        tube(k, "bend-%s-outer" % name, rail, "cream", WHITE, [(x, 0.72, z(0.0), 0.055), (x, 0.808, z(0.018), 0.055), (x, 0.883, z(0.067), 0.055), (x, 0.932, z(0.142), 0.055), (x, 0.95, z(0.23), 0.055)], (0.0, 1.0, 0.0), (0.0, 0.0, s))
        lie(k, "rail-%s" % name, rail, "cherry", RED, x, 0.95, z(0.23), z(1.16), 0.062)
        tube(k, "bend-%s-inner" % name, rail, "sky", ZINC, [(x, 0.95, z(1.16), 0.055), (x, 0.932, z(1.248), 0.055), (x, 0.883, z(1.323), 0.055), (x, 0.808, z(1.372), 0.055), (x, 0.72, z(1.39), 0.055)], (0.0, 0.0, s), (0.0, -1.0, 0.0))
        rod(k, "knee-%s" % name, "bow-%s-knee" % name, "cream", WHITE, x, 0.50, z(0.07), z(1.32), 0.038)
    return (
        text("The pictogram: two fat hoops offset across a cocoa path, each with a cream and cherry outer leg, a cherry top, a sky blue free end and a knee rail, and the cream S of the worn line between them.", "Das Piktogramm: zwei dicke Bügel versetzt über einem kakaobraunen Weg, jeder mit cremeweiss-kirschrotem äusserem Bein, kirschrotem Holm, himmelblauem freiem Ende und einem Knieholm, dazwischen das cremeweisse S der Trampelspur."),
        text("Tube 110 mm (1.8 times), the red parts 124 mm, bends with 230 mm radius, knee rail 76 mm; the pen is set to 0.06 mm (0.15 mm contour) on every shape: a tube is 0.55 mm wide on paper.", "Rohr 110 mm (1,8-fach), die roten Teile 124 mm, Bögen mit 230 mm Radius, Knieholm 76 mm; der Stift ist an jeder Form auf 0,06 mm gesetzt (0,15 mm Kontur): ein Rohr ist auf dem Papier 0,55 mm breit."),
        text("The banding is one colour per member: outer post cream below and cherry above, top rail cherry, outer bend cream; the worn line has nine sections. Traces of use: the sky zinc of the free-end bend and the lower free-end post, the worn line.", "Die Bänderung ist eine Farbe je Glied: äusserer Pfosten unten cremeweiss und oben kirschrot, Holm kirschrot, äusserer Bogen cremeweiss; die Trampelspur hat neun Schnitte. Gebrauchsspuren: das himmelblaue Zink am Bogen und am unteren Pfosten des freien Endes, die Trampelspur."),
        text("Spigots, rust feet, the bend of the knee rail of bow A, single bands and every smaller part.", "Zapfen, Rostfüsse, die Verbiegung des Knieholms von Bügel A, einzelne Binden und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("path", "path", "shade", GRAVEL, 0.0, -0.06, 0.0, 1.6, 0.06, 1.5)
    k.egg("worn", "path", "cream", GRAVEL, "z", [(-0.90, 1.14, 0.10, 0.004), (-0.76, 0.98, 0.50, 0.004), (-0.50, 0.84, 0.72, 0.004), (-0.24, 0.40, 0.56, 0.004), (0.0, 0.0, 0.46, 0.004), (0.24, -0.40, 0.56, 0.004), (0.50, -0.84, 0.72, 0.004), (0.76, -0.98, 0.50, 0.004), (0.90, -1.14, 0.10, 0.004)], cz=0.004)
    footings(k, 1.44, 0.07, 0.050)
    for name, x, s in BOWS:
        z = lambda u: s * (u - 1.44)
        stand(k, "post-%s-outer" % name, "bow-%s-post-outer" % name, "cream", WHITE, x, z(0.0), 0.0, 0.66, 0.065)
        stand(k, "post-%s-inner" % name, "bow-%s-post-inner" % name, "sky", ZINC, x, z(1.37), 0.0, 0.66, 0.065)
        tube(k, "hoop-%s" % name, "bow-%s-rail" % name, "cherry", RED, [(x, 0.66, z(0.0), 0.070), (x, 0.763, z(0.021), 0.070), (x, 0.851, z(0.082), 0.070), (x, 0.909, z(0.173), 0.070), (x, 0.93, z(0.28), 0.070), (x, 0.93, z(1.09), 0.070), (x, 0.909, z(1.197), 0.070), (x, 0.851, z(1.288), 0.070), (x, 0.763, z(1.349), 0.070), (x, 0.66, z(1.37), 0.070)], (0.0, 1.0, 0.0), (0.0, -1.0, 0.0))
        rod(k, "knee-%s" % name, "bow-%s-knee" % name, "cream", WHITE, x, 0.45, z(0.09), z(1.28), 0.050)
    return (
        text("The confetti: two cherry hoops on a cream and a sky blue leg, offset across a cocoa path, with the cream S of the worn line between them.", "Das Konfetti: zwei kirschrote Bügel auf einem cremeweissen und einem himmelblauen Bein, versetzt über einem kakaobraunen Weg, dazwischen das cremeweisse S der Trampelspur."),
        text("Posts 130 mm and hoop 140 mm against the 120 mm of the realistic drawing of this scale (its print minimum), knee rail 100 mm, bends with 280 mm radius, path 120 mm thick instead of 100 mm; the pen is 0.04 mm (0.1 mm contour) on every shape, so every colour measures at least twice the contour.", "Pfosten 130 mm und Bügel 140 mm gegenüber den 120 mm der realistischen Zeichnung dieses Massstabs (ihr Druckminimum), Knieholm 100 mm, Bögen mit 280 mm Radius, Weg 120 mm statt 100 mm dick; der Stift ist an jeder Form 0,04 mm (0,1 mm Kontur), jede Farbe misst so mindestens das Doppelte der Kontur."),
        text("A bow is four parts, one on each of its bones: outer post cream, free-end post sky, both bends and the top rail one cherry hose of ten sections, the knee rail one cream hose. Traces of use: the sky free-end post, the worn line.", "Ein Bügel besteht aus vier Teilen, je einem an jedem seiner Knochen: äusserer Pfosten cremeweiss, freier Pfosten himmelblau, beide Bögen und der Holm ein kirschroter Schlauch aus zehn Schnitten, der Knieholm ein cremeweisser Schlauch. Gebrauchsspuren: der himmelblaue freie Pfosten, die Trampelspur."),
        text("The white of the bends, the red band of the posts and every smaller part.", "Das Weiss der Bögen, die rote Binde der Pfosten und alle kleineren Teile."),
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
