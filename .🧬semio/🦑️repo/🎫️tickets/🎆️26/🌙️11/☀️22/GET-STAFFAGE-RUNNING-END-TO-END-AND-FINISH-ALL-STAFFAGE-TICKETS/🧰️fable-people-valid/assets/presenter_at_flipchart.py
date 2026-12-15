"""🧑‍🏫 Presenter at flipchart. Body 1:50: the left index finger starts at its knuckle inside the palm (it began 3.8 mm past the rounded end of the palm). Structure 1:100: each metacarpus starts at the wrist on the radius; each fibula reaches the tibial plateau above and the ankle below.
Structure, every scale: the easel stands on its three feet and nothing else. The floor plate between the feet (660 by 782 mm, 330 mm outside everything the body shows) and the bar along the floor datum were members of no real part; they are gone, and the floor datum of the easel is the short datum it is on the painter's easel (50 mm, no member of its own). 1:50 and 1:100: the right shoulder blade is tilted 9° about its centre, because the retracted and lifted clavicle of the presenting pose swung its upper border 14 mm out of the shoulder of the jacket; at 1:50 the spine of the blade runs into the acromion as a joint solid. 1:500: the bones of the right hand run on to the end of the fist, so that they hold the marker they name."""
from parts import joint, move, say, section

BAR = (" (own contact, a floor bar between the feet)", " (own contact, each foot on the floor)", " (eigener Kontakt, ein Bodenstab zwischen den Füßen)", " (eigener Kontakt, jeder Fuß am Boden)")


def apply(doc):
    section(doc, 50, "body", "hand-l-index", 0, first={"at": [0.0935, 0.0275, -0.002], "rx": 0.009517, "ry": 0.009517})
    for side, sign in (("l", 1), ("r", -1)):
        section(doc, 100, "structure", f"metacarpus-{side}", 0, at=[-0.001, 0, 0])
        move(doc, 100, "structure", f"fibula-{side}", {"p0": [0.0351, -0.017139, sign * 0.029262], "p1": [0.45208, -0.01236, sign * 0.02987]}, "fibula")
    say(doc, 100, 2, "The metacarpus starts at the wrist on the radius; the fibula runs from the tibial plateau to the ankle.", "Die Mittelhand beginnt am Handgelenk auf der Speiche; das Wadenbein läuft vom Schienbeinkopf bis zum Knöchel.")
    bones = ("asset", "rig", "bones")
    lift = bones + (doc.index(bones, "easel-lift"),)
    if doc.get(lift)["lengthM"] != 0.05:
        doc.replace(lift + ("lengthM",), 0.05, "floor datum")
    for scale in (50, 100, 200, 500):
        for ident in ("easel-feet-bar", "st-lift"):
            if doc.has(("asset", "volumes", str(scale), "structure"), ident):
                doc.remove(doc.solid(scale, "structure", ident), "no real part")
        path = ("asset", "volumes", str(scale), "decisions", 2)
        text = doc.get(path)
        if BAR[0] in text["en"]:
            doc.replace(path, {"en": text["en"].replace(BAR[0], BAR[1]), "de": text["de"].replace(BAR[2], BAR[3])}, "decision")
    for scale, turn in ((50, [0.65459, 0.67323, -0.16925, -0.29938]), (100, [0.57047, 0.6179, -0.31635, -0.43896])):
        move(doc, scale, "structure", "scapula-r", {"transform": {"translation": [0.131994, -0.098581, -0.109139], "rotation": turn}}, "shoulder blade under the jacket")
        say(doc, scale, 2, "The right shoulder blade is tilted 9° about its centre, its upper border 13 mm forward under the shoulder of the jacket, because the presenting arm retracts and lifts its clavicle; the spine of the blade runs into the acromion.", "Das rechte Schulterblatt ist um seine Mitte 9° gekippt, sein oberer Rand liegt 13 mm weiter vorn unter der Schulter der Jacke, weil der zeigende Arm sein Schlüsselbein zurücknimmt und hebt; die Schulterblattgräte läuft in die Schulterhöhe.")
    joint(doc, 50, "joint-scapular-spine-r", "clavicle-r", [0.15896, -0.04783, -0.07146], [0.16261, -0.04541, -0.07262], 0.004)
    move(doc, 500, "structure", "hand-bones-r", {"p1": [0.116, 0.012889, 0.012889]}, "hand bones to the end of the fist")
