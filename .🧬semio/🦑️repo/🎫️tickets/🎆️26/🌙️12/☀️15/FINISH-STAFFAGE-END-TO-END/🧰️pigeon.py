"""🕊️ Pigeon at 1:500 (0.63 x 0.45 mm on paper): a round breast with a small head bump and a wedge tail; the wings stay bound to their bones so the take-off still opens them."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importlib import import_module

kit = import_module("🧰️b02_kit")
text = kit.text

d = kit.Drawing("🐕️animals/pigeon", 500)
TRUNK = (0.07864, -0.70272, 0.07864, 0.70272)
ALONG = (0, -0.70711, 0, 0.70711)
FLAT = (0.70711, 0, 0.70711, 0)
SHEET = (0.70711, 0, -0.70711, 0)

# trunk: one egg from the vent to the crop, deepest at the breast
d.part("body", "trunk", 0.72, "plumage-body", [
    (-0.117, -0.0195, 0, 0.004, 0.003), (-0.091, -0.018, 0, 0.016, 0.0105), (-0.059, -0.016, 0, 0.0265, 0.0195), (-0.022, -0.017, 0, 0.035, 0.031),
    (0.017, -0.019, 0, 0.0405, 0.043), (0.054, -0.012, 0, 0.0405, 0.0445), (0.086, -0.0005, 0, 0.0285, 0.031), (0.110, 0.0125, 0, 0.010, 0.009)],
    z=(3, 3, 3), q=TRUNK, e=2.1)
# neck: one tapering mass that turns from the crop up to the nape
d.part("neck", "neck-2", 0.72, "plumage-neck-head", [
    (-0.0445, 0.028, 0, 0.030, 0.034, (0.667, -0.234, 0.667, 0.234)), (-0.027, 0.014, 0, 0.0275, 0.031, (0.672, -0.22, 0.672, 0.22)),
    (-0.0005, 0.0005, 0, 0.0215, 0.024, (0.7, -0.1, 0.7, 0.1)), (0.020, -0.0014, 0, 0.0176, 0.0193, (0.7071, 0, 0.7071, 0)),
    (0.031, -0.005, 0, 0.016, 0.0175, (0.70, -0.10, 0.70, 0.10)), (0.0405, -0.0145, 0, 0.0076, 0.0076, (0.68, -0.19, 0.68, 0.19))],
    z=(3.3, 3.3, 3.7))
# head, and the bill as its own small point
d.part("head", "head", 0.72, ["plumage-neck-head", "eye"], [
    (-0.0205, 0.0015, 0, 0.0075, 0.0075), (-0.012, 0.0025, 0, 0.015, 0.015), (0.004, 0.0035, 0, 0.016, 0.017), (0.020, 0.004, 0, 0.015, 0.016),
    (0.030, 0.003, 0, 0.010, 0.011), (0.037, 0.0006, 0, 0.005, 0.0055)],
    z=(4, 4, 4), q=ALONG)
d.part("bill", "head", 0.5, ["beak", "cere"], [(0.029, 0.002, 0, 0.0042, 0.0048), (0.040, -0.0005, 0, 0.0035, 0.0038), (0.0545, -0.0026, 0, 0.0008, 0.0008)], z=(4.1, 4.1, 4.1), q=ALONG)
# scapulars: the feather tract that covers the folded wing root on either side of the back
d.part("near-scapulars", "trunk", 0.6, "plumage-body", [
    (0.0207, 0.0156, -0.0197, 0.0022, 0.0048), (0.0128, 0.0162, -0.0197, 0.0055, 0.012), (-0.0155, 0.0104, -0.0187, 0.005, 0.0113),
    (-0.0406, 0.0064, -0.0157, 0.0038, 0.0092), (-0.0631, 0.0048, -0.0018, 0.0012, 0.0032)],
    z=(4.4, 2.2, 3.3), q=(0.101, -0.686, 0.29, -0.659), e=2)
d.part("far-scapulars", "trunk", 0.5, "plumage-body", [
    (0.0207, 0.0156, 0.0197, 0.0022, 0.0048), (0.0128, 0.0162, 0.0197, 0.0055, 0.012), (-0.0155, 0.0104, 0.0187, 0.005, 0.0113),
    (-0.0406, 0.0064, 0.0157, 0.0038, 0.0092), (-0.0631, 0.0048, 0.0018, 0.0012, 0.0032)],
    z=(2.4, 2.2, 3.3), q=(0.147, -0.705, -0.242, 0.65), e=2)
# wedge tail, one flat layer
d.part("tail", "tail", 0.62, "plumage-tail", [(-0.012, -0.0015, 0, 0.012, 0.005), (0.045, -0.0015, 0, 0.017, 0.004), (0.105, -0.001, 0, 0.0095, 0.0012)],
       z=(2.8, 0.6, 1), q=FLAT, e=3, material="plumage")
for side, far in (("near", False), ("far", True)):
    n = "f" if far else "n"
    wing, flight, leg = (0.5, 0.45, 0.55) if far else (0.6, 0.55, 0.72)
    ze = (1.7, 1.6, 1.5, 1.5, 1.5, 1) if far else (4.8, 4.7, 4.6, 4.6, 4.6, 5)
    # folded wing: shoulder, coverts and hand keep their bones, the flight feathers are two sheets of primaries and two of secondaries
    d.part(side + "-shoulder", "humerus-" + n, wing, "plumage-wings", [
        (-0.0138, -0.0113, -0.0097, 0.001, 0.002, (-0.703, 0.074, 0.703, 0.074)), (-0.0058, -0.0145, -0.0007, 0.0037, 0.0087, (-0.656, 0.264, 0.697, -0.121)),
        (0.0214, -0.0092, 0.0024, 0.0055, 0.0118, (-0.655, 0.267, 0.696, -0.125)), (0.0566, -0.0012, 0.0025, 0.0022, 0.0047, (-0.655, 0.267, 0.696, -0.125))],
        z=(ze[0], 1.3, 3.6), e=2.5, far=far)
    d.part(side + "-coverts", "forearm-" + n, wing, "plumage-wings", [
        (0.062, 0.0015, -0.0215, 0.004, 0.008, (-0.035, 0.7062, 0.0637, 0.7042)), (0.036, 0.0035, -0.006, 0.014, 0.023, (0.0427, 0.7058, 0.1406, 0.693)),
        (0.028, 0.0035, -0.006, 0.005, 0.008, (0.0427, 0.7058, 0.1406, 0.693))],
        z=(ze[1], 1.2, 3.5), e=2.5, far=far)
    d.part(side + "-hand", "hand-" + n, flight, "plumage-wings", [(-0.004, 0, -0.019, 0.003, 0.004), (0.006, 0, -0.019, 0.0042, 0.0095), (0.052, 0, -0.019, 0.004, 0.008), (0.062, 0, -0.019, 0.0038, 0.003)],
           z=(ze[2], 1, 3.4), q=SHEET, e=2.4, far=far)
    # flight feathers: two sheets of primaries and two of secondaries on the bones the body keeps, so the fan still opens
    d.part(side + "-primaries-inner", "p3-" + n, flight, "plumage-wings", [(0, 0, 0, 0.0018, 0.005), (0.033, 0, 0, 0.0018, 0.0335), (0.064, 0, 0, 0.0018, 0.038), (0.094, 0, 0, 0.0018, 0.034), (0.117, 0, 0, 0.0018, 0.0105)],
           z=(ze[3], 1, 3.4), q=SHEET, material="remex")
    d.part(side + "-primaries-outer", "p8-" + n, flight, "plumage-wings", [(0, 0, 0, 0.0018, 0.005), (0.041, 0, 0, 0.0018, 0.0335), (0.081, 0, 0, 0.0018, 0.038), (0.118, 0, 0, 0.0018, 0.034), (0.148, 0, 0, 0.0018, 0.0105)],
           z=(ze[3] + 0.02, 1.02, 3.42), q=SHEET, material="remex")
    d.part(side + "-secondaries-outer", "s3-" + n, wing, "plumage-wings", [(0, 0, 0, 0.0018, 0.005), (0.027, 0, 0, 0.0018, 0.034), (0.053, 0, 0, 0.0018, 0.038), (0.078, 0, 0, 0.0018, 0.038), (0.097, 0, 0, 0.0018, 0.017)],
           z=(ze[4], 1.1, 3.45), q=SHEET, material="remex")
    d.part(side + "-secondaries-inner", "s8-" + n, wing, "plumage-wings", [(0, 0, 0, 0.0018, 0.005), (0.023, 0, 0, 0.0018, 0.034), (0.046, 0, 0, 0.0018, 0.038), (0.066, 0, 0, 0.0018, 0.038), (0.083, 0, 0, 0.0018, 0.017)],
           z=(ze[4] + 0.02, 1.12, 3.47), q=SHEET, material="remex")
    # leg: two open strokes, shank and tarsus with the toes turned forward
    d.part(side + "-leg", "shank-" + n, leg, "legs-feet", [(0, 0, 0, 0.0012, 0.0012), (0.057, 0, 0, 0.0012, 0.0012)], z=(ze[5], 2, 0.5), q=FLAT, filled=False, pen=0.13)
    d.part(side + "-foot", "tarsus-" + n, leg, "legs-feet", [
        (-0.003, 0.0005, 0, 0.0013, 0.0013, (0.707, -0.002, 0.707, 0.002)), (0.029, 0.0003, 0, 0.0013, 0.0013, (0.707, 0.028, 0.707, -0.028)),
        (0.034, 0.0035, 0, 0.0013, 0.0013, (0.572, 0.416, 0.572, -0.416)), (0.0396, 0.033, 0, 0.0012, 0.0012, (0.544, 0.452, 0.544, -0.452))],
        z=(ze[5], 2.1, 0.4), filled=False, pen=0.13, far=far)

d.write({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.18}, {
    "silhouette": text(
        "One merged bird at 0.63 x 0.45 mm: an egg-shaped trunk, the neck as one tapering mass, the small head with the bill as its own point, the scapular tracts on the back, a wedge tail and per side a folded wing (shoulder, coverts, hand and two sheets each of primaries and secondaries on their own bones, so take-off and flight still open the wing), the legs as two strokes each. The three views are views of the same masses in space: what is nearer to the viewer lies above.",
        "Ein verschmolzener Vogel bei 0,63 x 0,45 mm: eiförmiger Rumpf, der Hals als eine sich verjüngende Masse, der kleine Kopf mit dem Schnabel als eigener Spitze, die Schulterfedern auf dem Rücken, ein Keilschwanz und je Seite ein angelegter Flügel (Schulter, Decken, Hand und je zwei Scheiben Hand- und Armschwingen an ihren eigenen Knochen, sodass Abflug und Flug den Flügel weiterhin öffnen), die Beine als je zwei Striche. Die drei Ansichten sind Ansichten derselben Massen im Raum: Was dem Betrachter näher ist, liegt oben."),
    "retained": text("The round breast, the head bump on the upright neck and the wedge tail: the outline by which a pigeon is told from a gull or a duck at this size.", "Die runde Brust, der Kopfhöcker auf dem aufrechten Hals und der Keilschwanz: der Umriss, an dem man die Taube in dieser Größe von Möwe oder Ente unterscheidet."),
    "merged": text("Beak and cere into one bill; the eye into the head; the neck segments into one mass; the thigh into the trunk; the two tail layers into one; ten primaries and ten secondaries into two sheets each.", "Schnabel und Wachshaut in eine Schnabelspitze; das Auge in den Kopf; die Halsabschnitte in eine Masse; der Schenkel in den Rumpf; die zwei Schwanzlagen in eine; zehn Hand- und zehn Armschwingen in je zwei Scheiben."),
    "omitted": text("Jaw, eye, wing bars, single feathers, toes and every detail line.", "Unterschnabel, Auge, Flügelbinden, einzelne Federn, Zehen und alle Detaillinien."),
    "thinElements": text("Legs and feet (0.0025 m = 0.005 mm) are 0.13 mm strokes on the leg axes; the flight-feather sheets and the tail print through the 0.2 mm outline.", "Beine und Füße (0,0025 m = 0,005 mm) sind 0,13-mm-Striche auf den Beinachsen; die Schwingenscheiben und der Schwanz drucken über die 0,2-mm-Kontur."),
    "hatching": text("None.", "Keine."),
    "styles": text("Grey solids with a 0.2 mm outline that carries the figure at this size; the far wing and the tail lighter.", "Graue Flächen mit 0,2-mm-Kontur, die die Figur in dieser Größe trägt; ferner Flügel und Schwanz heller."),
    "overlays": text("The head mass carries neck and head plumage and the eye, the bill point beak and cere; the leg strokes carry legs-feet; the wing masses the wing plumage.", "Die Kopfmasse trägt Hals- und Kopfgefieder und das Auge, die Schnabelspitze Schnabel und Wachshaut; die Beinstriche tragen Beine und Füße; die Flügelmassen das Flügelgefieder."),
})

# the body the drawing shows now has a printable scale, so the one bone lump that is thinner than its smallest feature (0.15 mm = 75 mm) is thickened
kit.thicken("🐕️animals/pigeon", 500, {("structure", "synsacrum"): (75.2, 1)})
