"""⛓️ Goofy used chain post fence: every number placed by hand in the frame of its bone (posts: metres up from the footing base, towards the row start, left; ground at 0.50, eyes at 1.20, top at 1.40; chain pieces: metres along the piece).

Usage: python3 used-chain-post-fence.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-chain-post-fence.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-chain-post-fence"
IRON, OLD, GALV, CONCRETE = "cast-iron", "chain-old", "chain-galv", "concrete"
POSTS = (1, 2, 3, 4)
PIECES = [(1, 0.124)] + [(j, 0.13) for j in range(2, 13)] + [(13, 0.059)]
CHAINS = ((1, "shade", OLD), (2, "sky", GALV), (3, "shade", OLD))


def footing(k, i):
    """🧊 The concrete block of one post: a soap bar 0.30 m square from the base to the lawn."""
    k.own("footing-%d" % i, "post-%d" % i, "shade", CONCRETE, [(0.0, 0.0, 0.146, 0.146), (0.07, 0.0, 0.15, 0.15), (0.43, 0.0, 0.15, 0.15), (0.5, 0.0, 0.146, 0.146)], exponent=7)


def sausages(k, radius, rusty, lift):
    """🌭 One hose per chain piece from joint to joint, set off by `lift` towards the upper side of the piece so that the fat hose of an unhooked chain lies on the lawn; the pieces named in `rusty` are cherry."""
    for n, swatch, material in CHAINS:
        for j, length in PIECES:
            k.own_rope("chain-%d-%02d" % (n, j), "chain-%d-%02d" % (n, j), "cherry" if (n, j) in rusty else swatch, material, (0.0, lift, 0.0), (length, lift, 0.0), radius)


def character(k):
    k.pen = 0.14
    for i in POSTS:
        post = "post-%d" % i
        footing(k, i)
        k.own("plinth-%d" % i, post, "grass", IRON, [(0.47, 0.0, 0.070, 0.070), (0.50, 0.0, 0.088, 0.088), (0.56, 0.0, 0.092, 0.092), (0.61, 0.0, 0.086, 0.086), (0.64, 0.0, 0.066, 0.066), (0.68, 0.0, 0.050, 0.050)])
        k.own("shaft-%d" % i, post, "grass", IRON, [(0.66, 0.0, 0.050, 0.050), (1.15, 0.0, 0.040, 0.040)])
        k.own_bead("eye-%d-a" % i, post, "shade", OLD, (1.2, 0.075, 0.0), (0.030, 0.032, 0.016))
        k.own_bead("eye-%d-b" % i, post, "shade", OLD, (1.2, -0.075, 0.0), (0.030, 0.032, 0.016))
        k.own_bead("collar-%d" % i, post, "grass", IRON, (1.2, 0.0, 0.0), (0.050, 0.056, 0.056))
    k.own_bead("moss-1", "post-1", "grass", CONCRETE, (0.5, 0.040, -0.030), (0.030, 0.100, 0.110))
    k.own_bead("moss-2", "post-2", "grass", CONCRETE, (0.5, -0.035, 0.020), (0.028, 0.105, 0.115))
    k.own_bead("moss-3", "post-3", "grass", CONCRETE, (0.5, 0.020, -0.040), (0.032, 0.115, 0.100))
    k.own_bead("moss-4", "post-4", "grass", CONCRETE, (0.5, -0.045, -0.025), (0.028, 0.095, 0.110))
    k.own("stub-1", "post-1", "grass", IRON, [(1.24, 0.0, 0.042, 0.042), (1.30, 0.0, 0.034, 0.034)])
    k.own_bead("break-1", "post-1", "cherry", IRON, (1.305, 0.004, 0.0), (0.020, 0.042, 0.038))
    k.own("rust-cuff-1", "post-1", "cherry", IRON, [(1.04, 0.0, 0.043, 0.043), (1.06, 0.0, 0.048, 0.048), (1.12, 0.0, 0.046, 0.046), (1.14, 0.0, 0.041, 0.041)])
    k.own("rust-cuff-3", "post-3", "cherry", IRON, [(1.00, 0.0, 0.044, 0.044), (1.03, 0.0, 0.049, 0.049), (1.12, 0.0, 0.046, 0.046), (1.14, 0.0, 0.041, 0.041)])
    k.own_bead("scuff-2", "post-2", "cream", IRON, (0.575, 0.0, -0.088), (0.022, 0.035, 0.007))
    k.own_bead("scuff-4", "post-4", "cream", IRON, (0.560, 0.008, -0.089), (0.026, 0.032, 0.007))
    for i, along, across in ((2, 1.325, 0.0), (3, 1.318, 0.006), (4, 1.330, -0.005)):
        k.own_bead("ball-%d" % i, "post-%d" % i, "grass", IRON, (1.32, 0.0, 0.0), (0.080, 0.080, 0.080))
        k.own_bead("lichen-%d" % i, "post-%d" % i, "sunflower", IRON, (along, across, -0.079), (0.022, 0.022, 0.006))
    for n, swatch, material in CHAINS:
        for j, length in PIECES:
            piece = "chain-%d-%02d" % (n, j)
            first = j == 1
            k.own_rope("link-%d-%02d-a" % (n, j), piece, "ink", material, (0.016 if first else 0.022, 0.010, 0.0), (0.054 if first else 0.060, 0.010, 0.0), 0.013)
            if j < 13:
                k.own_bead("link-%d-%02d-b" % (n, j), piece, "cherry" if (n, j) in ((1, 4), (1, 9), (3, 3), (3, 9)) else swatch, material, (0.094 if first else 0.100, 0.010, 0.0), (0.040, 0.030, 0.030))
    return (
        text("The character: four slim green posts with a fat foot, a collar with two cocoa eyes and a big ball on top, standing on cocoa footing blocks in the ground, and three swags of bead chain between them, two cocoa ones and a bright blue one in the middle; two posts lean, the first has lost its ball.", "Die Figur: vier schlanke grüne Pfosten mit dickem Fuss, einem Kragen mit zwei kakaobraunen Ösen und einer grossen Kugel obenauf, auf kakaobraunen Fundamentklötzen im Boden, dazwischen drei Girlanden aus Perlenkette, zwei kakaobraune und in der Mitte eine hellblaue; zwei Pfosten stehen schief, der erste hat seine Kugel verloren."),
        text("Balls 160 mm instead of 100 mm (the top of the post stays at 0.90 m), shafts 100 to 80 mm instead of 84 to 68 mm, plinths 184 mm instead of 150 mm, eyes 64 mm beads instead of 54 mm rings; every second chain link is a 80 by 60 mm bead instead of a 65 by 38 mm link of 10 mm bar, the links between them are 26 mm ink hoses. The pen is set to 0.14 mm (0.35 mm contour) on every shape: the row is 5.4 m long but its parts are 0.04 to 0.15 m thick.", "Kugeln 160 mm statt 100 mm (die Pfostenspitze bleibt auf 0,90 m), Schäfte 100 bis 80 mm statt 84 bis 68 mm, Sockel 184 mm statt 150 mm, Ösen 64-mm-Perlen statt 54-mm-Ringe; jedes zweite Kettenglied ist eine Perle von 80 mal 60 mm statt eines Glieds von 65 mal 38 mm aus 10-mm-Rundstahl, die Glieder dazwischen sind 26 mm dicke Tintenschläuche. Der Stift ist an jeder Form auf 0,14 mm gesetzt (0,35 mm Kontur): die Reihe ist 5,4 m lang, ihre Teile sind aber nur 0,04 bis 0,15 m dick."),
        text("The stepped plinth is one round foot, collar, neck and eye bars are a collar ball with two eye beads, the links seen edge-on are ink hoses, the links seen face-on round beads; the three swags keep their depths because every piece hangs on its own bone. Traces of use: posts 2 and 4 lean with their footings, post 1 ends in a neck stub with a cherry break instead of a ball, the blue replacement chain hangs between two cocoa ones, two cherry rust beads in each old chain, cherry rust cuffs under the eyes of posts 1 and 3, cream mower scuffs on the plinths of posts 2 and 4, a green moss cushion on every footing, a yellow lichen dot on each of the three balls.", "Der gestufte Sockel ist ein runder Fuss, Kragen, Hals und Ösenstege sind eine Kragenkugel mit zwei Ösenperlen, die von der Kante gesehenen Glieder sind Tintenschläuche, die von vorn gesehenen runde Perlen; die drei Girlanden behalten ihre Tiefe, weil jedes Stück an seinem eigenen Knochen hängt. Gebrauchsspuren: Pfosten 2 und 4 stehen mit ihren Fundamenten schief, Pfosten 1 endet in einem Halsstumpf mit kirschrotem Bruch statt einer Kugel, die blaue Ersatzkette hängt zwischen zwei kakaobraunen, je zwei kirschrote Rostperlen in den alten Ketten, kirschrote Rostmanschetten unter den Ösen der Pfosten 1 und 3, cremeweisse Mäherschrammen an den Sockeln der Pfosten 2 und 4, ein grünes Moospolster auf jedem Fundament, ein gelber Flechtenpunkt auf jeder der drei Kugeln."),
        text("Roots inside the footings, casting seams, the steps of the plinth, weld seams of the links, lawn.", "Wurzeln in den Fundamenten, Gussnähte, die Stufen des Sockels, Schweissnähte der Glieder, Rasen."),
    )


def toy(k):
    k.pen = 0.10
    for i in POSTS:
        post = "post-%d" % i
        footing(k, i)
        k.own("plinth-%d" % i, post, "grass", IRON, [(0.47, 0.0, 0.075, 0.075), (0.51, 0.0, 0.095, 0.095), (0.60, 0.0, 0.090, 0.090), (0.65, 0.0, 0.062, 0.062), (0.69, 0.0, 0.052, 0.052)])
        k.own("shaft-%d" % i, post, "grass", IRON, [(0.67, 0.0, 0.052, 0.052), (1.15, 0.0, 0.044, 0.044)])
        k.own_rope("eye-%d-a" % i, post, "shade", OLD, (1.2, -0.080, 0.0), (1.2, 0.080, 0.0), 0.030)
        k.own_bead("collar-%d" % i, post, "grass", IRON, (1.2, 0.0, 0.0), (0.052, 0.060, 0.060))
    k.own_bead("moss-1", "post-1", "grass", CONCRETE, (0.5, 0.035, -0.025), (0.035, 0.105, 0.115))
    k.own_bead("moss-3", "post-3", "grass", CONCRETE, (0.5, 0.015, -0.030), (0.035, 0.118, 0.108))
    k.own("stub-1", "post-1", "grass", IRON, [(1.24, 0.0, 0.046, 0.046), (1.295, 0.0, 0.040, 0.040)])
    k.own_bead("break-1", "post-1", "cherry", IRON, (1.300, 0.004, 0.0), (0.026, 0.048, 0.044))
    k.own("rust-cuff-3", "post-3", "cherry", IRON, [(1.00, 0.0, 0.047, 0.047), (1.03, 0.0, 0.055, 0.055), (1.12, 0.0, 0.053, 0.053), (1.14, 0.0, 0.045, 0.045)])
    for i in (2, 3, 4):
        k.own_bead("ball-%d" % i, "post-%d" % i, "grass", IRON, (1.315, 0.0, 0.0), (0.085, 0.085, 0.085))
    k.own_bead("lichen-2", "post-2", "sunflower", IRON, (1.320, 0.0, -0.084), (0.028, 0.028, 0.007))
    k.own_bead("lichen-4", "post-4", "sunflower", IRON, (1.312, -0.004, -0.084), (0.028, 0.028, 0.007))
    sausages(k, 0.030, ((1, 4), (3, 9)), 0.010)
    return (
        text("The toy: four green posts with a fat foot, a collar on a cocoa eye bar and a big ball, on cocoa footing blocks, and three swags of sausage chain, cocoa, bright blue, cocoa; two posts lean, the first has no ball.", "Das Spielzeug: vier grüne Pfosten mit dickem Fuss, einem Kragen auf einem kakaobraunen Ösensteg und einer grossen Kugel, auf kakaobraunen Fundamentklötzen, dazwischen drei Girlanden aus Würstchenkette, kakaobraun, hellblau, kakaobraun; zwei Pfosten stehen schief, der erste hat keine Kugel."),
        text("Balls 170 mm, shafts 104 to 88 mm, plinths 190 mm, the eye bar 60 mm thick and 220 mm long, chain 60 mm thick (1.6 times the link width) with one sausage per piece of two links; the pen is set to 0.10 mm (0.25 mm contour) on every shape so that the chain keeps a colour core.", "Kugeln 170 mm, Schäfte 104 bis 88 mm, Sockel 190 mm, der Ösensteg 60 mm dick und 220 mm lang, Kette 60 mm dick (1,6-fache Gliedbreite) mit einem Würstchen je Stück aus zwei Gliedern; der Stift ist an jeder Form auf 0,10 mm gesetzt (0,25 mm Kontur), damit die Kette einen Farbkern behält."),
        text("Two links are one sausage, the two eyes of a post one bar through the collar, the plinth has five sections. Traces of use: the leaning posts 2 and 4, the cherry break on the stub of post 1, the blue replacement chain, one cherry rust sausage in each old chain, the rust cuff on post 3, moss on two footings, lichen on two balls.", "Zwei Glieder sind ein Würstchen, die zwei Ösen eines Pfostens ein Steg durch den Kragen, der Sockel hat fünf Schnitte. Gebrauchsspuren: die schiefen Pfosten 2 und 4, der kirschrote Bruch am Stumpf von Pfosten 1, die blaue Ersatzkette, je ein kirschrotes Rostwürstchen in den alten Ketten, die Rostmanschette an Pfosten 3, Moos auf zwei Fundamenten, Flechte auf zwei Kugeln."),
        text("Single links, mower scuffs, the second rust cuff, two moss cushions, one lichen dot and everything omitted at 1:50.", "Einzelne Glieder, Mäherschrammen, die zweite Rostmanschette, zwei Moospolster, ein Flechtenpunkt und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.07
    for i in POSTS:
        footing(k, i)
        k.own("shaft-%d" % i, "post-%d" % i, "grass", IRON, [(0.47, 0.0, 0.080, 0.080), (0.56, 0.0, 0.100, 0.100), (0.70, 0.0, 0.058, 0.058), (1.12, 0.0, 0.050, 0.050), (1.20, 0.0, 0.070, 0.070), (1.25, 0.0, 0.050, 0.050)])
    k.own_bead("moss-1", "post-1", "grass", CONCRETE, (0.5, 0.030, -0.020), (0.040, 0.110, 0.120))
    k.own_bead("break-1", "post-1", "cherry", IRON, (1.255, 0.0, 0.0), (0.036, 0.056, 0.052))
    for i in (2, 3, 4):
        k.own_bead("ball-%d" % i, "post-%d" % i, "grass", IRON, (1.31, 0.0, 0.0), (0.090, 0.090, 0.090))
    k.own_bead("lichen-3", "post-3", "sunflower", IRON, (1.31, 0.0, -0.088), (0.036, 0.036, 0.008))
    sausages(k, 0.036, ((1, 4), (3, 9)), 0.016)
    return (
        text("The pictogram: four green skittles with a ball on cocoa blocks and three swags of fat chain, cocoa, blue, cocoa; two skittles lean, the first has a cherry stump for a head.", "Das Piktogramm: vier grüne Kegel mit Kugel auf kakaobraunen Klötzen und drei Girlanden aus dicker Kette, kakaobraun, blau, kakaobraun; zwei Kegel stehen schief, der erste trägt einen kirschroten Stumpf statt eines Kopfs."),
        text("Balls 180 mm, shafts 116 to 100 mm with a 200 mm foot and a 140 mm collar bulge, chain 72 mm thick (1.9 times the link width), lichen dot 72 mm, break 112 mm wide; the pen is set to 0.07 mm (0.175 mm contour) on every shape.", "Kugeln 180 mm, Schäfte 116 bis 100 mm mit 200-mm-Fuss und 140-mm-Kragenwulst, Kette 72 mm dick (1,9-fache Gliedbreite), Flechtenpunkt 72 mm, Bruch 112 mm breit; der Stift ist an jeder Form auf 0,07 mm gesetzt (0,175 mm Kontur)."),
        text("Plinth, shaft and collar are one skittle of six sections, the eyes are merged into the collar bulge, the stub into the break. Traces of use: the leaning posts 2 and 4, the cherry break of post 1, the blue replacement chain, one cherry rust sausage in each old chain, one moss cushion, one lichen dot.", "Sockel, Schaft und Kragen sind ein Kegel aus sechs Schnitten, die Ösen sind mit dem Kragenwulst verschmolzen, der Stumpf mit dem Bruch. Gebrauchsspuren: die schiefen Pfosten 2 und 4, der kirschrote Bruch von Pfosten 1, die blaue Ersatzkette, je ein kirschrotes Rostwürstchen in den alten Ketten, ein Moospolster, ein Flechtenpunkt."),
        text("Eye bars, rust cuff, second moss cushion and lichen dot and every smaller part.", "Ösenstege, Rostmanschette, zweites Moospolster, zweiter Flechtenpunkt und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    for i in POSTS:
        footing(k, i)
        k.own("shaft-%d" % i, "post-%d" % i, "grass", IRON, [(0.47, 0.0, 0.085, 0.085), (0.58, 0.0, 0.090, 0.090), (0.70, 0.0, 0.060, 0.060), (1.22, 0.0, 0.060, 0.060)])
    k.own_bead("break-1", "post-1", "cherry", IRON, (1.270, 0.0, 0.0), (0.060, 0.075, 0.075))
    for i in (2, 3, 4):
        k.own_bead("ball-%d" % i, "post-%d" % i, "grass", IRON, (1.30, 0.0, 0.0), (0.100, 0.100, 0.100))
    sausages(k, 0.050, (), 0.030)
    return (
        text("The confetti: four green pins with a fat ball on cocoa blocks, the first with a cherry cap instead, and three swags of thick chain, cocoa, blue, cocoa; two pins lean.", "Das Konfetti: vier grüne Stifte mit dicker Kugel auf kakaobraunen Klötzen, der erste stattdessen mit kirschroter Kappe, dazwischen drei Girlanden aus dicker Kette, kakaobraun, blau, kakaobraun; zwei Stifte stehen schief."),
        text("Balls 200 mm (twice the casting), shafts 120 mm with a 180 mm foot, chain 100 mm thick (2.6 times the link width), break cap 150 mm wide and 120 mm high: every colour is at least twice the 0.1 mm contour of the thin pen, which is stated on every shape.", "Kugeln 200 mm (doppelter Guss), Schäfte 120 mm mit 180-mm-Fuss, Kette 100 mm dick (2,6-fache Gliedbreite), Bruchkappe 150 mm breit und 120 mm hoch: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts, der an jeder Form steht."),
        text("A post is a pin of four sections and a ball, the chain one hose per piece (39 pieces, each on its own bone, so that every swag still sags, swings and unhooks). Traces of use: the blue replacement chain between the cocoa ones, the missing ball of post 1 as a cherry cap, the leaning posts 2 and 4.", "Ein Pfosten ist ein Stift aus vier Schnitten und eine Kugel, die Kette ein Schlauch je Stück (39 Stücke, jedes an seinem Knochen, damit jede Girlande weiterhin durchhängt, schwingt und sich aushängen lässt). Gebrauchsspuren: die blaue Ersatzkette zwischen den kakaobraunen, die fehlende Kugel von Pfosten 1 als kirschrote Kappe, die schiefen Pfosten 2 und 4."),
        text("Collars, rust sausages, moss, lichen and every smaller part.", "Kragen, Rostwürstchen, Moos, Flechte und alle kleineren Teile."),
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
