"""🥾 Hiker with trekking poles. Structure 1:50: the two clamps of each pole are the joints between its three tubes. Structure 1:50, 1:100, 1:200: the daypack bears on the shoulder blades through one joint per side (the back panel under the strap). Structure 1:200: each clavicle meets the sternum in its sternoclavicular joint, 22 mm off the midline. Drawing 1:200: the pole tubes take the body pen of 0.18 mm; drawing 1:500: the right shank, a sliver beside the pole at 1:350, takes the 0.18 mm pen."""
from parts import carry, joint, note, pen, say


def apply(doc):
    for side in ("l", "r"):
        sign = 1 if side == "l" else -1
        carry(doc, 50, f"joint-pole-{side}-lock-upper", f"pole-{side}-lock-upper", f"pole-{side}")
        carry(doc, 50, f"joint-pole-{side}-lock-lower", f"pole-{side}-lock-lower", f"pole-{side}")
        joint(doc, 50, f"joint-daypack-scapula-{side}", "daypack", [0.2863, 0.08895, sign * 0.08965], [0.2863, 0.118, sign * 0.08965], 0.006)
        joint(doc, 100, f"joint-daypack-scapula-{side}", "daypack", [0.28664, 0.09172, sign * 0.09247], [0.28664, 0.118, sign * 0.09247], 0.008)
        joint(doc, 200, f"joint-daypack-scapula-{side}", "daypack", [0.28774, 0.09818, sign * 0.0957], [0.28723, 0.12369, sign * 0.0957], 0.015, into=0.006)
        joint(doc, 200, f"joint-sternoclavicular-{side}", "torso", [0.414, -0.07908, sign * 0.003], [0.41646, -0.07756, sign * 0.01586], 0.015, member=f"clavicle-{side}")
    say(doc, 50, 2, "The two clamps of each pole are the joints between its tubes; the daypack bears on the shoulder blades through one joint per side.", "Die zwei Klemmen jedes Stocks sind die Gelenke zwischen seinen Rohren; der Rucksack liegt über ein Gelenk je Seite auf den Schulterblättern.")
    say(doc, 100, 2, "The daypack bears on the shoulder blades through one joint per side.", "Der Rucksack liegt über ein Gelenk je Seite auf den Schulterblättern.")
    say(doc, 200, 2, "The daypack bears on the shoulder blades through one joint per side; each clavicle meets the sternum in its sternoclavicular joint.", "Der Rucksack liegt über ein Gelenk je Seite auf den Schulterblättern; jedes Schlüsselbein trifft das Brustbein in seinem Sternoklavikulargelenk.")
    for side in ("l", "r"):
        pen(doc, 200, f"pole-{side}-tube", 0.18)
    doc.replace(("asset", "representations", "200", "decisions", "thinElements"), {"en": "The tube is drawn 24 mm wide (0.12 mm) with the 0.18 mm body pen so that it prints from 1:150 to 1:350; the 3D tube keeps its true section as a slender member.", "de": "Das Rohr ist 24 mm breit gezeichnet (0,12 mm) mit dem Körperstift von 0,18 mm, damit es von 1:150 bis 1:350 druckt; das 3D-Rohr behält als schlankes Bauteil seinen wahren Querschnitt."}, "decision")
    pen(doc, 500, "shank-r", 0.18)
    note(doc, 500, "thinElements", "The right shank, a sliver of 0.07 mm beside the pole at 1:350, is drawn with a 0.18 mm pen.", "Der rechte Unterschenkel, bei 1:350 ein Streifen von 0,07 mm neben dem Stock, ist mit einem Stift von 0,18 mm gezeichnet.")
