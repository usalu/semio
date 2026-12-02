"""🐈 Goofy domestic cat at 1:100, 1:200 and 1:500 (body only: the cat draws nothing at 1:500): every number placed by hand (rest-pose metres: ahead, up, left; the rest frame has the pelvis at the origin and the ground at -0.235).

Usage: python3 domestic-cat.py [100 200 500]
"""
import runpy
from pathlib import Path
import sys

from board import Figure, Y, text

SLUG = "🐕️animals/domestic-cat"
FUR, PAD = "short-fur", "bare-skin"
SPINE = [{"bone": "lumbar", "weight": 0.4}, {"bone": "thorax-a", "weight": 0.3}, {"bone": "pelvis", "weight": 0.15}, {"bone": "thorax-b", "weight": 0.15}]
HIND, FORE = ("hf", "hn"), ("ff", "fn")
TAIL = ((1, 0.064), (2, 0.064), (3, 0.063), (4, 0.059))


def hoses(f, r):
    """One ink hose per leg and tail bone, the same lengths at every scale."""
    for s in HIND:
        f.limb("thigh-" + s, "thigh-" + s, "ink", FUR, 0.02, 0.098, r)
        f.limb("shank-" + s, "shank-" + s, "ink", FUR, 0.0, 0.104, r)
        f.limb("metatarsus-" + s, "metatarsus-" + s, "ink", FUR, 0.0, 0.058, r)
    for s in FORE:
        f.limb("humerus-" + s, "humerus-" + s, "ink", FUR, 0.02, 0.09, r)
        f.limb("forearm-" + s, "forearm-" + s, "ink", FUR, 0.0, 0.0841, r)
        f.limb("metacarpus-" + s, "metacarpus-" + s, "ink", FUR, 0.0, 0.03, r)
    for i, length in TAIL:
        f.limb("tail-%d" % i, "tail-%d" % i, "ink", FUR, 0.0, length, r)


def paint(f, eyes=True):
    hind = lambda s: ["thigh-" + s, "shank-" + s, "metatarsus-" + s, "paw-" + s]
    fore = lambda s: ["humerus-" + s, "forearm-" + s, "metacarpus-" + s, "paw-" + s]
    tail = ["tail-1", "tail-2", "tail-3", "tail-4", "tail-tip"]
    f.paint("e", *hind("hf"), *fore("ff"), *tail, *hind("hn"), *fore("fn"), "neck", "body", "ear-f", "ear-n", "head", *(["eye"] if eyes else []), "nose")
    f.paint("f", *tail, *hind("hf"), *hind("hn"), *fore("ff"), *fore("fn"), "neck", "body", "ear-f", "ear-n", "head", *(["eye-f", "eye-n"] if eyes else []), "nose")
    f.paint("p", *reversed(hind("hf")), *reversed(hind("hn")), *reversed(fore("ff")), *reversed(fore("fn")), *tail, "neck", "body", "nose", "head", "ear-f", "ear-n")


def toy():
    f = Figure(SLUG, 100, pen=0.08)
    hoses(f, 0.015)
    for s, tip in (("hf", 0.056), ("hn", 0.056), ("ff", 0.054), ("fn", 0.054)):
        f.pad("paw-" + s, "paw-" + s, "cream", PAD, [(-0.03, 0.0165, 0.012, 0.014), (-0.012, 0.0165, 0.024, 0.027), (tip - 0.02, 0.0165, 0.024, 0.027), (tip, 0.0165, 0.012, 0.014)])
    f.pad("tail-tip", "tail-5", "sunflower", FUR, [(-0.014, 0.0, 0.012, 0.012), (0.002, 0.0, 0.025, 0.025), (0.036, 0.0, 0.026, 0.026), (0.057, 0.0, 0.012, 0.012)])
    f.skin("body", "thorax-a", "sunflower", FUR, "x", [(-0.05, -0.008, 0.022, 0.02), (-0.028, -0.008, 0.052, 0.046), (0.03, -0.004, 0.073, 0.064), (0.12, -0.001, 0.078, 0.064), (0.21, -0.009, 0.077, 0.065), (0.283, -0.013, 0.052, 0.052), (0.307, -0.012, 0.02, 0.02)], weights=SPINE)
    f.limb("neck", "neck", "sunflower", FUR, -0.03, 0.05, 0.045)
    f.orb("head", "head", "sunflower", FUR, (0.384, 0.036, 0), (0.084, 0.086, 0.086))
    for s, m in (("f", 1), ("n", -1)):
        f.pill("ear-" + s, "ear-" + s, "sunflower", FUR, (0.37, 0.098, m * 0.05), (0.376, 0.152, m * 0.058), 0.03, 0.014)
        f.ball("eye-" + s, "head", "ink", "cornea", (0.452, 0.068, m * 0.036), (0.008, 0.022, 0.011), role="detail", turn=(Y, m * -25))
        f.ell("f", "eye-" + s, "head", "ink", m * 0.036, 0.068, 0.011, 0.022, role="detail")
    f.ell("e", "eye", "head", "ink", 0.428, 0.068, 0.011, 0.022, role="detail")
    f.orb("nose", "head", "cherry", PAD, (0.468, 0.02, 0), (0.022, 0.02, 0.022))
    paint(f)
    f.write({
        "essence": text("The toy cat: a yellow bean with a ball head on four ink hoses, nothing lost but the wobble of the outline.", "Die Spielzeugkatze: eine gelbe Bohne mit Kugelkopf auf vier Tuscheschläuchen, nichts ging verloren außer dem Wackeln des Umrisses."),
        "proportions": text("Head 0.17 m on a 0.36 m bean as at 1:50; the cat is a small figure and is drawn with the 0.2 mm contour (pen 0.08), so hoses of 0.03 m, 0.09 m paws and the 0.044 m nose all stay; the eye is 0.022 m by 0.044 m.", "Kopf 0,17 m an 0,36-m-Bohne wie bei 1:50; die Katze ist eine kleine Figur und wird mit der 0,2-mm-Kontur gezeichnet (Stift 0,08), Schläuche von 0,03 m, 0,09-m-Pfoten und die 0,044-m-Nase bleiben daher; das Auge misst 0,022 m mal 0,044 m."),
        "simplified": text("The bean is one loft of seven sections blended over the spine bones, the same in the three views; the head is a ball, ears are round cones, paws and tail knob are pads of four sections.", "Die Bohne ist ein Loft aus sieben Schnitten, über die Wirbelknochen gemittelt, derselbe in den drei Ansichten; der Kopf ist eine Kugel, die Ohren sind runde Kegel, Pfoten und Schwanzknubbel Polster aus vier Schnitten."),
        "omitted": text("Jaw, muzzle, whiskers, toes, shoulder blades, hips, fur and every inner line.", "Kiefer, Schnauze, Schnurrhaare, Zehen, Schulterblätter, Hüften, Fell und jede Binnenlinie.")}, {
        "essence": text("A bean with a ball for a head on four hoses, round from every side.", "Eine Bohne mit einer Kugel als Kopf auf vier Schläuchen, von jeder Seite rund."),
        "proportions": text("Head a 0.17 m ball on a 0.36 m bean 0.16 m high and 0.13 m wide; hoses 0.03 m, paws 0.09 m pads, tail knob 0.07 m.", "Kopf eine 0,17-m-Kugel an einer 0,36-m-Bohne, 0,16 m hoch und 0,13 m breit; Schläuche 0,03 m, Pfoten 0,09-m-Polster, Schwanzknubbel 0,07 m."),
        "simplified": text("Bean of seven sections instead of twelve; one capsule per leg and tail bone because each bone moves on its own; paws and knob are lofts of four sections.", "Bohne aus sieben statt zwölf Schnitten; eine Kapsel je Bein- und Schwanzknochen, weil sich jeder Knochen einzeln bewegt; Pfoten und Knubbel sind Lofts aus vier Schnitten."),
        "omitted": text("Jaw, muzzle, whiskers, toes, shoulder blades, hips and fur.", "Kiefer, Schnauze, Schnurrhaare, Zehen, Schulterblätter, Hüften und Fell.")})


def pictogram():
    f = Figure(SLUG, 200, pen=0.06)
    hoses(f, 0.018)
    for s, tip in (("hf", 0.056), ("hn", 0.056), ("ff", 0.054), ("fn", 0.054)):
        f.pad("paw-" + s, "paw-" + s, "cream", PAD, [(-0.032, 0.0245, 0.016, 0.016), (-0.012, 0.0245, 0.032, 0.031), (tip - 0.02, 0.0245, 0.032, 0.031), (tip, 0.0245, 0.016, 0.016)])
    f.pad("tail-tip", "tail-5", "sunflower", FUR, [(-0.016, 0.0, 0.014, 0.014), (0.002, 0.0, 0.03, 0.03), (0.038, 0.0, 0.031, 0.031), (0.06, 0.0, 0.014, 0.014)])
    f.skin("body", "thorax-a", "sunflower", FUR, "x", [(-0.05, -0.008, 0.025, 0.022), (0.0, -0.006, 0.066, 0.058), (0.13, -0.002, 0.08, 0.066), (0.26, -0.011, 0.066, 0.062), (0.307, -0.012, 0.025, 0.024)], weights=SPINE)
    f.limb("neck", "neck", "sunflower", FUR, -0.03, 0.05, 0.045)
    f.orb("head", "head", "sunflower", FUR, (0.384, 0.036, 0), (0.084, 0.086, 0.086))
    for s, m in (("f", 1), ("n", -1)):
        f.pill("ear-" + s, "ear-" + s, "sunflower", FUR, (0.37, 0.098, m * 0.05), (0.376, 0.148, m * 0.058), 0.034, 0.018)
        f.ball("eye-" + s, "head", "ink", "cornea", (0.452, 0.068, m * 0.036), (0.009, 0.024, 0.015), role="detail", turn=(Y, m * -25))
        f.ell("f", "eye-" + s, "head", "ink", m * 0.036, 0.068, 0.015, 0.024, role="detail")
    f.ell("e", "eye", "head", "ink", 0.428, 0.068, 0.015, 0.024, role="detail")
    f.orb("nose", "head", "cherry", PAD, (0.462, 0.02, 0), (0.03, 0.028, 0.03))
    paint(f)
    f.write({
        "essence": text("The cat pictogram: yellow bean, yellow ball with two bumps, a red dot for a nose, ink legs with cream dots.", "Das Katzen-Piktogramm: gelbe Bohne, gelbe Kugel mit zwei Höckern, ein roter Punkt als Nase, Tuschebeine mit cremefarbenen Punkten."),
        "proportions": text("Drawn with the 0.15 mm contour of small figures (pen 0.06): hoses 0.036 m (1.2 times), paws 0.064 m high (a third more), nose 0.06 m and eye dots 0.03 m by 0.048 m (swollen by a third to a half), ears 0.07 m wide at the base.", "Mit der 0,15-mm-Kontur kleiner Figuren gezeichnet (Stift 0,06): Schläuche 0,036 m (das 1,2-Fache), Pfoten 0,064 m hoch (ein Drittel mehr), Nase 0,06 m und Augenpunkte 0,03 m mal 0,048 m (um ein Drittel bis die Hälfte geschwollen), Ohren an der Basis 0,07 m breit."),
        "simplified": text("The bean has five sections; paws and tail knob are fatter pads; everything else is ellipse, capsule or hose.", "Die Bohne hat fünf Schnitte; Pfoten und Schwanzknubbel sind dickere Polster; alles andere ist Ellipse, Kapsel oder Schlauch."),
        "omitted": text("Jaw, muzzle, whiskers, toes and every inner line.", "Kiefer, Schnauze, Schnurrhaare, Zehen und jede Binnenlinie.")}, {
        "essence": text("A bean of five sections, a ball head with cone ears, hoses and pads.", "Eine Bohne aus fünf Schnitten, ein Kugelkopf mit Kegelohren, Schläuche und Polster."),
        "proportions": text("Hoses 0.036 m, paws 0.09 m by 0.064 m, nose a 0.06 m ball, eye buttons 0.03 m by 0.048 m, tail knob 0.076 m.", "Schläuche 0,036 m, Pfoten 0,09 m mal 0,064 m, Nase eine 0,06-m-Kugel, Augenknöpfe 0,03 m mal 0,048 m, Schwanzknubbel 0,076 m."),
        "simplified": text("Bean of five sections; one capsule per leg and tail bone because each bone moves on its own.", "Bohne aus fünf Schnitten; eine Kapsel je Bein- und Schwanzknochen, weil sich jeder Knochen einzeln bewegt."),
        "omitted": text("Jaw, muzzle, whiskers and toes.", "Kiefer, Schnauze, Schnurrhaare und Zehen.")})


def confetti():
    f = Figure(SLUG, 500, pen=0.04)
    hoses(f, 0.022)
    for s in HIND + FORE:
        f.own_ball("paw-" + s, "paw-" + s, "cream", PAD, [0.013, 0.024, 0], [0.046, 0.035, 0.035])
    f.own_ball("tail-tip", "tail-5", "sunflower", FUR, [0.022, 0, 0], [0.042, 0.034, 0.034])
    f.stack("body", "thorax-a", "sunflower", FUR, "x", [(-0.05, -0.008, 0.028, 0.025), (0.0, -0.006, 0.068, 0.06), (0.13, -0.002, 0.08, 0.066), (0.26, -0.011, 0.068, 0.062), (0.307, -0.012, 0.028, 0.026)], weights=SPINE)
    f.own_hose("neck", "neck", "sunflower", FUR, [-0.03, 0, 0], [0.05, 0, 0], 0.045)
    f.ball("head", "head", "sunflower", FUR, (0.384, 0.036, 0), (0.084, 0.086, 0.086))
    for s, m in (("f", 1), ("n", -1)):
        f.ball("ear-" + s, "ear-" + s, "sunflower", FUR, (0.372, 0.118, m * 0.052), (0.034, 0.042, 0.03))
    f.ball("nose", "head", "cherry", PAD, (0.458, 0.02, 0), (0.035, 0.032, 0.035))
    f.write(None, {
        "essence": text("Body only (a cat draws nothing at 1:500): a bean, a ball with two ear bumps and a red nose on fat ink hoses with cream balls for paws.", "Nur der Körper (eine Katze wird bei 1:500 nicht gezeichnet): eine Bohne, eine Kugel mit zwei Ohrhöckern und roter Nase auf dicken Tuscheschläuchen mit cremefarbenen Kugeln als Pfoten."),
        "proportions": text("Hoses 0.044 m (1.5 times the 1:50 hose), paws 0.09 m by 0.07 m balls, ears 0.07 m by 0.085 m bumps, nose a 0.07 m ball, tail knob 0.085 m.", "Schläuche 0,044 m (das 1,5-Fache des 1:50-Schlauchs), Pfoten Kugeln von 0,09 m mal 0,07 m, Ohren Höcker von 0,07 m mal 0,085 m, Nase eine 0,07-m-Kugel, Schwanzknubbel 0,085 m."),
        "simplified": text("Bean of five sections; ears are one ball each; paws and knob are ellipsoids; one capsule per leg and tail bone because each bone moves on its own.", "Bohne aus fünf Schnitten; die Ohren sind je eine Kugel; Pfoten und Knubbel sind Ellipsoide; eine Kapsel je Bein- und Schwanzknochen, weil sich jeder Knochen einzeln bewegt."),
        "omitted": text("Eyes, jaw, muzzle, whiskers and toes.", "Augen, Kiefer, Schnauze, Schnurrhaare und Zehen.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
runpy.run_path(str(Path(__file__).with_name("cat-seated-contact.py")))
