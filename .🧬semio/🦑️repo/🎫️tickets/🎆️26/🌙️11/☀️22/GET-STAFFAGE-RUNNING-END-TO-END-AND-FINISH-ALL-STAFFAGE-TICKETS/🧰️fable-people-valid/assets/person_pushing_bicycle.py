"""🚲 Person pushing bicycle: the parts of the bicycle and of the skeleton meet where they are fastened.
Body 1:50: the stand bracket clamps under both chainstays, the saddle clamp grips the rails, the front hub reaches the fork end. 1:100: the rear fender is as wide as the seatstays it is bolted between, the fork crown carries the front fender, each pedal includes its spindle. 1:200 and 1:500: the stand bracket of 1:100 stays, because the stand hangs on it; 1:200: fork crown as at 1:100; 1:500: the crank axle of 1:200 stays, because it carries the far crank.
Structure: occipital condyles, jaw joints, zygomatic arches and patellae are closed by joint solids; the stand passes its load on through bracket, chainstays, rear axle, hub, spokes and rim to the rear tyre.
Views: every changed part is drawn from its body solid."""
from parts import R, add, carry, from_body, joint, move, note, pair, say


def apply(doc):
    move(doc, 50, "body", "stand-bracket", {"profile": [[-0.23, 0.199], [-0.2, 0.199], [-0.183, 0.3], [-0.225, 0.3]], "from": -0.034, "to": 0.034}, "bracket under both chainstays")
    move(doc, 50, "body", "saddle-clamp", {"size": [0.04, 0.034, 0.052], "transform": {"translation": [-0.34886, 0.94385, 0]}}, "clamp on the rails")
    hub = doc.get(doc.solid(50, "body", "hub-f"))["profile"]
    move(doc, 50, "body", "hub-f", {"profile": [[0.0445 if x == 0.042 else x, y] for x, y in hub]}, "hub to the fork end")
    fender = doc.get(doc.solid(100, "body", "fender-r"))["profile"]
    move(doc, 100, "body", "fender-r", {"profile": [[0.027 if x == 0.024 else -0.027 if x == -0.024 else x, y] for x, y in fender]}, "fender between the seatstays")
    for scale in (100, 200):
        move(doc, scale, "body", "fork-crown", {"r0": 0.02, "r1": 0.02}, "crown carries the fender")
    move(doc, 100, "body", "pedal-n", {"size": [0.08, 0.024, 0.11], "transform": {"translation": [0, 0, -0.141]}}, "pedal with spindle")
    move(doc, 100, "body", "pedal-f", {"size": [0.08, 0.024, 0.11], "transform": {"translation": [0, 0, 0.141]}}, "pedal with spindle")
    for scale in (200, 500):
        add(doc, scale, "body", {"id": "stand-bracket", "kind": "extrude", "bone": "frame", "material": "paint", "role": "detail", "tone": 0.3, "profile": [[-0.23, 0.197], [-0.2, 0.197], [-0.185, 0.3], [-0.225, 0.3]], "plane": "xy", "from": -0.04, "to": 0.04}, after="seatstay-r")
        add(doc, scale, "thermal", {"id": "th-stand-bracket", "of": "stand-bracket", "region": "frame-tubes"}, after="th-chainstay-l")
    add(doc, 500, "body", {"id": "crank-axle", "kind": "revolve", "bone": "crank", "material": "paint", "role": "body", "tone": 0.3, "profile": [[0, 0.02], [0.19, 0.02]], "axis": [0, 0, 1], "origin": [0, 0, -0.095]}, after="pedal-f")
    add(doc, 500, "thermal", {"id": "th-crank-axle", "of": "crank-axle", "region": "frame-tubes"}, after="th-chainstay-l")
    for scale in (50, 100):
        pair(doc, scale, "joint-occipital-condyle-{s}", "head", [0.01133, 0, 0.01391], [0.01526, -0.00042, 0.01337])
        joint(doc, scale, "joint-patellofemoral-l", "shank-l", [-0.01271, 0.02905, 0], [-0.01204, 0.03743, 0], R[scale])
        joint(doc, scale, "joint-patellofemoral-r", "shank-r", [-0.01146, 0.02673, 0], [-0.01083, 0.03736, 0], R[scale])
    pair(doc, 50, "joint-temporomandibular-{s}", "head", [0.02577, -0.02409, 0.0637], [0.02206, -0.0237, 0.06067])
    pair(doc, 50, "joint-zygomaticomaxillary-{s}", "head", [0.02891, -0.07661, 0.04892], [0.0297, -0.07756, 0.05326])
    pair(doc, 100, "joint-temporomandibular-{s}", "head", [0.02793, -0.02072, 0.04082], [0.02343, -0.02132, 0.04442])
    for scale in (50, 100, 200, 500):
        chain = ["stand-bracket", "chainstay-l", "chainstay-r"] + (["dropout-l", "dropout-r"] if scale == 50 else []) + ["axle-r", "hub-r", "spoke-r-1", "spoke-r-2", "spoke-r-3", "spoke-r-4", "rim-r"]
        for ident in chain:
            carry(doc, scale, f"st-{ident}", ident, "frame" if "stay" in ident or "bracket" in ident or "dropout" in ident else "wheel-r", part="member")
        say(doc, scale, 2, "The side stand passes its load on through the bracket under the chainstays, the rear axle, hub, spokes and rim to the rear tyre.", "Der Seitenständer gibt seine Last über die Konsole unter den Kettenstreben, die Hinterachse, Nabe, Speichen und Felge an den Hinterreifen weiter.")
    say(doc, 50, 0, "The stand bracket clamps under both chainstays, the saddle clamp grips the rails and the front hub reaches the fork ends.", "Die Ständerkonsole klemmt unter beiden Kettenstreben, die Sattelklemme fasst das Gestell, und die Vordernabe reicht bis zu den Gabelenden.")
    say(doc, 100, 0, "The rear fender is as wide as the seatstays it is bolted between, the fork crown carries the front fender and each pedal includes its spindle.", "Das hintere Schutzblech ist so breit wie die Sitzstreben, zwischen denen es verschraubt ist, die Gabelkrone trägt das vordere Schutzblech, und jedes Pedal schliesst seine Achse ein.")
    say(doc, 200, 0, "The stand bracket stays, because the stand hangs on it.", "Die Ständerkonsole bleibt, weil der Ständer an ihr hängt.")
    say(doc, 500, 0, "The stand bracket and the crank axle stay, because the stand and the far crank hang on them.", "Ständerkonsole und Tretlagerachse bleiben, weil der Ständer und die abgewandte Kurbel an ihnen hängen.")
    drawn = {50: ("stand-bracket", "saddle-clamp", "hub-f"), 100: ("fender-r", "fork-crown", "pedal-n", "pedal-f"), 200: ("fork-crown",), 500: ("crank-axle",)}
    hidden = {50: (("stand-bracket", "paint", 0.3), ("saddle-clamp", "chrome", 0.7)), 200: (("stand-bracket", "paint", 0.3),), 500: (("stand-bracket", "paint", 0.3),)}
    for view in ("elevation", "front", "plan"):
        for scale, idents in drawn.items():
            base = ("asset", "representations", str(scale), "geometry", view)
            for ident in idents:
                if doc.has(base, ident):
                    from_body(doc, scale, view, ident, [ident], "from the body")
        for scale, parts in hidden.items():
            base = ("asset", "representations", str(scale), "geometry", view)
            for ident, material, tone in parts:
                if not doc.has(base, ident):
                    doc.insert(base + (0,), {"id": ident, "bone": "frame", "role": "body" if scale == 500 else "detail", "z": 0.5 if ident == "stand-bracket" else 0.6, "filled": True, "tone": tone, "region": "frame-tubes", "material": material, "kind": "body", "of": [ident]}, "from the body, under the parts that cover it", before=True)
    note(doc, 50, "retained", "Stand bracket, saddle clamp and front hub are drawn from their body solids; in the plan bracket and clamp lie under the parts that cover them.", "Ständerkonsole, Sattelklemme und Vorderradnabe sind aus ihren Körpern gezeichnet; im Grundriss liegen Konsole und Klemme unter den Teilen, die sie verdecken.")
    note(doc, 100, "retained", "Rear fender, fork crown and pedals are drawn from their body solids.", "Hinteres Schutzblech, Gabelkopf und Pedale sind aus ihren Körpern gezeichnet.")
    note(doc, 200, "retained", "Fork crown and stand bracket are drawn from their body solids.", "Gabelkopf und Ständerkonsole sind aus ihren Körpern gezeichnet.")
    note(doc, 500, "retained", "Crank axle and stand bracket are drawn from their body solids.", "Tretlagerachse und Ständerkonsole sind aus ihren Körpern gezeichnet.")
