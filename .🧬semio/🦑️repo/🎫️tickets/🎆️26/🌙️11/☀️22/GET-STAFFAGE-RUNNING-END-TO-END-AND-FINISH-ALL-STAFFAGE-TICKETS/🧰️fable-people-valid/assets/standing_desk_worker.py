"""⌨️ Standing desk worker. The typing fingers rest on the keys: the laptop base is 20.5 mm high with its keys (it was 18 mm and the fingertips hovered 3.2 mm above it); the vent at its rear edge is as high as the base, and the views draw the base from the body. Body 1:200: the mitten hands are typing hands, their bent fingers reaching down to the keys. Structure 1:500: each forearm bears on the laptop through one joint for the hand, which has no bones at this scale.
Structure, every scale: the mass of the desk (37.5 kg) hung as one ball in the air between the columns, at the centre of gravity of the frame, up to 24 mm outside everything the body shows; it is now two lumps, one inside each lifting column at the same height, whose common centre is that centre of gravity. Thermal 1:50: the handset is a keypad of the desktop edge, not a drive; it counts with the desktop, so the drives and their control box have the surface their region declares (0.123 m² against 0.097 m² before)."""
from parts import from_body, grip, joint, move, note, say


def apply(doc):
    for scale in (50, 100, 200, 500):
        move(doc, scale, "body", "laptop-base", {"size": [0.245003, 0.0205, 0.357001], "transform": {"translation": [0.122502, 0.010245, 0]}}, "base with keys")
        move(doc, scale, "thermal", "th-laptop-vent", {"size": [0.0208, 0.0205, 0.0624], "transform": {"translation": [0.234603, 0.010245, 0.1144]}}, "vent as high as the base")
    grip(doc, 200, "hand-l", -0.022, 0.0385)
    grip(doc, 200, "hand-r", 0.022, 0.0385)
    for view in ("elevation", "front", "plan"):
        for scale in (50, 100, 200, 500):
            from_body(doc, scale, view, "laptop-base", ["laptop-base"], "base with keys from the body")
        for side in ("l", "r"):
            from_body(doc, 200, view, f"palm-{side}", [f"hand-{side}"], "typing mitten from the body")
    for scale in (50, 100, 200, 500):
        note(doc, scale, "retained", "The laptop base is drawn from its body solid, 20.5 mm high with its keys." + (" Both hands are drawn from their body solids." if scale == 200 else ""), "Das Laptop-Unterteil ist aus seinem Körper gezeichnet, mit Tasten 20,5 mm hoch." + (" Beide Hände sind aus ihren Körpern gezeichnet." if scale == 200 else ""))
    say(doc, 200, 0, "The hands are mittens of typing hands: thicker towards the palm, where the bent fingers reach down to the keys.", "Die Hände sind Fäustlinge tippender Hände: zur Handfläche hin dicker, wo die gebeugten Finger zu den Tasten reichen.")
    for side, sign in (("l", 1), ("r", -1)):
        joint(doc, 500, f"joint-st-laptop-base-forearm-bones-{side}", f"forearm-{side}", [0.312, -0.00832, sign * -0.00721], [0.31901, -0.02999, sign * -0.06922], 0.0375, into=0.01)
    say(doc, 500, 2, "Each forearm bears on the laptop through one joint that stands for the typing hand.", "Jeder Unterarm liegt über ein Gelenk, das für die tippende Hand steht, auf dem Laptop.")
    for scale in (50, 100, 200, 500):
        base = ("asset", "volumes", str(scale), "structure")
        if doc.has(base, "mass-desk"):
            path = doc.solid(scale, "structure", "mass-desk")
            ball = doc.get(path)
            lump = lambda side, sign: {**ball, "id": f"mass-desk-{side}", "radii": [0.033, 0.045, 0.026], "transform": {"translation": [0.558002, 0.6448, sign * 0.599997]}}
            doc.replace(path, lump("l", 1), "mass in the left column")
            doc.insert(path, lump("r", -1), "mass in the right column")
        say(doc, scale, 2, "The mass of the desk is two lumps, one in each lifting column at the height of the centre of gravity of the frame.", "Die Masse des Tischs sind zwei Körper, einer in jeder Hubsäule auf der Höhe des Schwerpunkts des Gestells.")
    handset = doc.solid(50, "thermal", "th-handset")
    if doc.get(handset)["region"] != "desk-top":
        doc.replace(handset + ("region",), "desk-top", "handset with the desktop")
        say(doc, 50, 1, "The handset counts with the desktop it is screwed under, the drives and their control box alone make the drive region.", "Das Handbedienteil zählt zur Tischplatte, unter die es geschraubt ist; die Antriebe und ihre Steuerbox allein bilden die Region der Antriebe.")
