"""🦊 Red fox at 1:500 (2.2 x 1.2 mm on paper): a slim trunk on thin dark legs, the pointed head with its ears and the long bushy brush with a pale tip."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importlib import import_module

kit = import_module("🧰️b02_kit")
text = kit.text

d = kit.Drawing("🐕️animals/red-fox", 500)
ALONG = (0, -0.70711, 0, 0.70711)

# trunk in two masses that overlap at the waist, so the spine can still curl
d.part("hindbody", "abdominal-wall", 0.7, "coat-trunk", [(-0.102, -0.0105, 0, 0.024, 0.024), (-0.0655, -0.0235, 0, 0.060, 0.061), (0.009, -0.036, 0, 0.065, 0.074), (0.089, -0.044, 0, 0.060, 0.079), (0.179, -0.060, 0, 0.065, 0.089)],
       z=(3, 3, 3), q=(-0.0081, -0.7071, -0.0081, 0.7071), e=2.2)
d.part("chest", "chest-wall", 0.7, "coat-trunk", [(0.018, -0.0575, 0, 0.065, 0.089), (0.1185, -0.048, 0, 0.075, 0.108), (0.1865, -0.0305, 0, 0.064, 0.104), (0.228, -0.011, 0, 0.046, 0.083), (0.250, 0.0065, 0, 0.018, 0.032)],
       z=(3.2, 3.2, 3.2), q=(0.0788, -0.7027, 0.0788, 0.7027), e=2.2)
d.part("neck", "neck", 0.7, "coat-trunk", [(-0.058, -0.003, 0, 0.046, 0.062), (0, -0.004, 0, 0.055, 0.069), (0.080, -0.004, 0, 0.045, 0.050), (0.160, 0.002, 0, 0.034, 0.032)], z=(2.9, 2.9, 2.9), q=ALONG, e=2.2)
# head: skull and pointed muzzle as one wedge
d.part("head", "head", 0.7, "face", [(-0.014, 0.012, 0, 0.026, 0.021), (0.020, 0.008, 0, 0.050, 0.042), (0.060, 0.006, 0, 0.042, 0.034), (0.100, -0.004, 0, 0.020, 0.021), (0.154, -0.007, 0, 0.009, 0.008)],
       z=(4, 4, 4), q=ALONG, e=2.4)
EAR = [(-0.006, 0.0004, 0, 0.021, 0.008), (0.025, 0.0003, -0.0083, 0.027, 0.0065), (0.083, 0.0002, -0.024, 0.004, 0.004)]
d.part("ear", "ear-n", 0.85, "ears", EAR, z=(4.5, 4.5, 4.5), q=(0.7471, -0.2669, 0.5737, -0.2034), e=2.3)
d.part("far-ear", "ear-f", 0.7, "ears", EAR, z=(3.9, 4.4, 4.4), q=(0.7471, -0.2669, 0.5737, -0.2034), e=2.3, far=True)
# brush: three links that swell to the middle and end in the pale tip
d.part("brush", "tail-1", 0.62, "brush", [(-0.022, 0.014, 0, 0.018, 0.016), (0.070, 0, 0, 0.039, 0.040), (0.165, -0.004, 0, 0.054, 0.056)], z=(2.8, 2.8, 2.8), q=ALONG, e=2.1)
d.part("brush-2", "tail-2", 0.62, "brush", [(-0.012, -0.004, 0, 0.053, 0.055), (0.070, -0.003, 0, 0.058, 0.060), (0.152, -0.002, 0, 0.048, 0.050)], z=(2.7, 2.7, 2.7), q=ALONG, e=2.1)
d.part("brush-tip", "tail-3", 0.3, "brush", [(-0.010, -0.002, 0, 0.049, 0.051), (0.060, 0, 0, 0.038, 0.040), (0.134, 0, 0, 0.006, 0.006)], z=(2.6, 2.6, 2.6), q=ALONG, e=2.1)
for side, far in (("near", False), ("far", True)):
    n = "f" if far else "n"
    tone = 0.7 if far else 0.85
    ze = 1 if far else 5
    d.part(side + "-thigh", "thigh-h" + n, 0.7, "coat-trunk", [(-0.028, -0.013, 0.001, 0.021, 0.034), (0.020, -0.013, -0.005, 0.033, 0.056), (0.090, -0.006, -0.008, 0.028, 0.042), (0.142, 0.003, -0.009, 0.019, 0.026)],
           z=(1.3 if far else 3.1, 1.3, 1.3), q=ALONG, e=2.2, far=far)
    d.part(side + "-gaskin", "shank-h" + n, tone, "coat-legs", [(-0.016, -0.004, -0.003, 0.016, 0.021), (0.030, -0.008, -0.002, 0.019, 0.026), (0.095, -0.006, 0.002, 0.0125, 0.016), (0.142, -0.005, 0.004, 0.0115, 0.0135)],
           z=(ze + 0.2, 1.2, 1.2), q=ALONG, e=2.2, far=far)
    # cannon and paw: the dark stocking and the paw that carries the pose on the ground
    d.part(side + "-hind-cannon", "metatarsus-h" + n, tone, "coat-legs", [(-0.016, -0.008, -0.001, 0.010, 0.0118), (0.020, -0.001, -0.001, 0.0105, 0.0115), (0.092, 0.002, 0.001, 0.0135, 0.0115)],
           z=(ze + 0.04, 1.04, 1.04), q=ALONG, e=2.2, far=far)
    d.part(side + "-hind-paw", "paw-h" + n, tone, "paws", [(-0.008, -0.002, 0, 0.0115, 0.012), (0.018, -0.005, 0, 0.0158, 0.0168), (0.048, 0.003, 0, 0.012, 0.006)], z=(ze + 0.03, 1.03, 1.03), q=ALONG, e=2.5, far=far)
    d.part(side + "-forearm", "forearm-f" + n, tone, "coat-legs", [(-0.020, -0.010, -0.002, 0.011, 0.015), (0.005, -0.004, -0.002, 0.0145, 0.020), (0.060, 0, 0.001, 0.012, 0.014), (0.124, 0, 0.004, 0.0115, 0.012)],
           z=(ze + 0.05, 5.05, 1.05), q=ALONG, e=2.2, far=far)
    d.part(side + "-fore-cannon", "metacarpus-f" + n, tone, "coat-legs", [(-0.012, 0, 0, 0.0105, 0.011), (0.030, 0, 0.001, 0.012, 0.0115), (0.071, 0.002, 0.001, 0.015, 0.0118)],
           z=(ze + 0.04, 5.04, 1.04), q=ALONG, e=2.2, far=far)
    d.part(side + "-fore-paw", "paw-f" + n, tone, "paws", [(-0.008, -0.002, 0, 0.012, 0.012), (0.018, -0.005, 0, 0.0165, 0.0168), (0.048, 0.003, 0, 0.0125, 0.006)], z=(ze + 0.03, 5.03, 1.03), q=ALONG, e=2.5, far=far)

d.write({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.18}, {
    "silhouette": text(
        "Merged masses at 2.2 x 1.2 mm: the trunk in two overlapping masses, neck, the head as one wedge with the muzzle, both ears, the brush in three links and per side a thigh, a gaskin, a forearm, the cannons as dark stockings and the four paws. The three views are views of the same masses in space, so the curled sleeper, the pounce and the trot read in side view, front view and plan.",
        "Verschmolzene Massen bei 2,2 x 1,2 mm: der Rumpf in zwei überlappenden Massen, Hals, der Kopf als ein Keil mit dem Fang, beide Ohren, die Lunte in drei Gliedern und je Seite Oberschenkel, Unterschenkel, Unterarm, die Röhren als dunkle Strümpfe und die vier Pfoten. Die drei Ansichten sind Ansichten derselben Massen im Raum, sodass der eingerollte Schläfer, der Mäusesprung und der Trab in Seitenansicht, Vorderansicht und Draufsicht lesbar bleiben."),
    "retained": text("The long bushy brush with its pale tip, as long as the trunk; the pointed muzzle and the erect ears; the thin dark legs under a slim body.", "Die lange buschige Lunte mit heller Spitze, so lang wie der Rumpf; der spitze Fang und die aufrechten Ohren; die dünnen dunklen Läufe unter dem schlanken Körper."),
    "merged": text("Jaw and muzzle into the head wedge; shoulder blade and upper arm into the chest; the toes and pads into one paw each.", "Kiefer und Fang in den Kopfkeil; Schulterblatt und Oberarm in die Brust; Zehen und Ballen in je eine Pfote."),
    "omitted": text("Eye, nose, mouth, toes, the white bib and every fur stroke.", "Auge, Nase, Maul, Zehen, der weiße Latz und alle Fellstriche."),
    "thinElements": text("Stockings, paws and forearms (0.023-0.034 m = 0.05-0.07 mm) and the ears are filled at true size and print through the 0.2 mm outline; they are not thickened.", "Strümpfe, Pfoten und Unterarme (0,023-0,034 m = 0,05-0,07 mm) und die Ohren sind in wahrer Größe gefüllt und drucken über die 0,2-mm-Kontur; sie sind nicht verdickt."),
    "hatching": text("None; a 2 mm figure leaves no room for a hatch.", "Keine; auf einer 2 mm großen Figur ist kein Platz für eine Schraffur."),
    "styles": text("Mid-grey solids with a 0.2 mm outline; dark stockings and near ear, light brush tip, far side lighter.", "Mittelgraue Flächen mit 0,2-mm-Kontur; dunkle Strümpfe und nahes Ohr, helle Luntenspitze, ferne Seite heller."),
    "overlays": text("Each mass carries its region (trunk coat, leg coat, face, ears, brush); the stockings carry the leg coat, the paws their own region.", "Jede Masse trägt ihre Region (Rumpffell, Beinfell, Gesicht, Ohren, Lunte); die Strümpfe tragen das Beinfell, die Pfoten ihre eigene Region."),
})

# the structural view of 1:500 was a true-size skeleton while the scale had no drawing; drawn, every bone must reach the smallest feature of the scale
# (0.15 mm = 75 mm) or the drawn width of its limb, as the bones of 1:200 already do: millimetres across, and the stretch of a ball about its centre
BONES = {"skull": 75.2, "mandible": 75.2, "cervical-spine": 75.2, "thoracic-spine": 75.2, "lumbar-spine": 75.2, "pelvis-girdle": 75.2, "sternum": 75.2, "caudal-1": 75.2, "caudal-2": 75.2, "caudal-3": 75.2}
PAIRED = {"ear-cartilage": 16.4, "femur": 67, "tibia": 38.4, "metatarsals": 24, "hind-digits": 32, "scapula": 75.2, "humerus": 75.2, "radius-ulna": 29.6, "metacarpals": 24, "fore-digits": 33.6}
BALLS = {"joint-head": (75.2, 4.72), "mass-thorax": (75.2, 1.58), "mass-lumbar": (75.2, 1.99)}
JOINTS = {"thigh-h": (67, 3.75), "shank-h": (38.4, 2.05), "metatarsus-h": (24, 1.62), "humerus-f": (75.2, 4.2), "forearm-f": (29.6, 1.87), "metacarpus-f": (24, 1.73)}
table = {("structure", name): (mm, 1) for name, mm in BONES.items()}
table.update({("structure", side + "-" + name): (mm, 1) for name, mm in PAIRED.items() for side in ("near", "far")})
table.update({("structure", name): value for name, value in BALLS.items()})
table.update({("structure", "joint-" + name + side): value for name, value in JOINTS.items() for side in ("n", "f")})
kit.thicken("🐕️animals/red-fox", 500, table)
