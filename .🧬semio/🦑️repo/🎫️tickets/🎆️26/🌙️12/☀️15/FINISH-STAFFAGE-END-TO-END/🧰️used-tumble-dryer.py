"""used-tumble-dryer 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-tumble-dryer"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}

# ---- realistic: blanket strip, unit block, the porthole door as a 75 mm ring slab (side, plan) and as ring disc with glass disc (front) ----
def S(sweep, z0, z1): return {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}
def sh(i, bone, z, tone, mat, reg, geo, role="body", solid=None):
    o = {"id": i, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update(geo)
    if solid: o["solid"] = solid
    return o
def R(x, y, w, h): return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}
def P(pts): return {"kind": "poly", "points": pts, "closed": True}
UNIT = ["cabinet", "top-cover", "fascia", "tank", "plinth", "cable"]
BLOCK = P([[0, 0], [0.595, 0], [0.595, 0.85], [0, 0.85]])
RING = R(-0.23, -0.02, 0.46, 0.075)
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, "hatches": [],
    "geometry": {
        "elevation": [
            sh("blanket", "blanket", 1, 0.45, "moving-blanket", "blanket", R(0, 0, 0.9, 0.016)),
            sh("door-ring", "door", 1.5, 0.72, "door-abs", "door", RING, solid=S("w", -0.23, 0.23)),
            sh("unit-block", "unit", 2, 0.86, "enamel-steel", UNIT, R(0, 0, 0.595, 0.85)),
        ],
        "front": [
            sh("blanket", "blanket", 1, 0.45, "moving-blanket", "blanket", R(-0.375, 0, 0.75, 0.016)),
            sh("unit-block", "unit", 2, 0.86, "enamel-steel", UNIT, BLOCK, solid=S("w", -0.3, 0.3)),
            sh("door-ring", "door", 3, 0.72, "door-abs", "door", P(L.disc(0, 0.235, 0.23, 24)), solid=S("v", -0.02, 0.055)),
            sh("door-glass", "door", 3.1, 0.3, "door-glass", "door", P(L.disc(0, 0.235, 0.15, 24)), role="glazing", solid=S("v", -0.01, 0.065)),
        ],
        "plan": [
            sh("blanket", "blanket", 1, 0.45, "moving-blanket", "blanket", R(-0.45, -0.375, 0.9, 0.75)),
            sh("door-ring", "door", 2, 0.72, "door-abs", "door", RING, solid=S("w", -0.23, 0.23)),
            sh("unit-block", "unit", 3, 0.86, "enamel-steel", UNIT, BLOCK, solid=S("w", -0.3, 0.3)),
        ],
    },
    "decisions": {
        "silhouette": T("Dryer sign 1.8 x 1.7 mm: the unit as one block on the blanket strip, the porthole door as a ring slab that stands 20 mm proud of the front; in the front view the ring disc with its glass.", "Trocknerzeichen 1,8 x 1,7 mm: das Gerät als ein Block auf dem Deckenstreifen, die Bullaugentür als Ringscheibe, die 20 mm vor der Front steht; in der Vorderansicht die Ringscheibe mit ihrem Glas."),
        "retained": T("Overall 0.90 x 0.75 x 0.866 m, the 60 x 60 cm unit on the 90 x 75 cm blanket, the round door of 0.46 m on its hinge.", "Gesamtmaß 0,90 x 0,75 x 0,866 m, das 60 x 60 cm große Gerät auf der Decke 90 x 75 cm, die runde Tür von 0,46 m an ihrem Scharnier."),
        "merged": T("Cabinet, top cover, fascia, tank, plinth and cable into one block; door ring and glass into one 75 mm slab in side view and plan.", "Gehäuse, Deckel, Blende, Tank, Sockel und Kabel zu einem Block; Türring und Glas in Seitenansicht und Grundriss zu einer 75-mm-Scheibe."),
        "omitted": T("Drum, lint filter, tank pull, dial, feet and every edge below 75 mm.", "Trommel, Flusensieb, Tankgriff, Wahlknopf, Füße und jede Kante unter 75 mm."),
        "thinElements": T("The 16 mm blanket (0.03 mm) and the 20 mm of the door before the front (0.04 mm) print by their 0.18 mm outline at 0.21 mm and more.", "Die 16-mm-Decke (0,03 mm) und die 20 mm der Tür vor der Front (0,04 mm) drucken durch ihre 0,18-mm-Kontur mit 0,21 mm und mehr."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.18 mm, glazing 0.13 mm.", "Körperstift 0,18 mm, Verglasung 0,13 mm."),
        "overlays": T("Overlays colour the unit block with the area-weighted value of its merged regions (labelled merged); door and blanket keep their own.", "Überlagerungen färben den Geräteblock mit dem flächengewichteten Wert seiner verschmolzenen Regionen (als verschmolzen bezeichnet); Tür und Decke behalten ihren eigenen."),
    },
}

Xb = (-0.45, 0.45); Zb = (-0.375, 0.375); Yb = (0, 0.016); RND = {"axis": "x", "exponent": 2}
PARTS = {
    "goofy": [
        ("blanket", "blanket", "cherry", Xb, Yb, Zb),
        ("unit", "unit", "cream", (-0.322, 0.308), (0.017, 0.866), (-0.297, 0.297)),
        ("tank", "tank", "sunflower", (-0.005, 0.311), (0.756, 0.83), (0.076, 0.268)),
        ("door", "door", "cream", (0.279, 0.329), (0.248, 0.68), (-0.216, 0.216), RND),
        ("window", "door", "sky", (0.312, 0.338), (0.293, 0.631), (-0.169, 0.169), RND),
    ],
    "aquarell": [
        ("moving-blanket", "blanket", "ultramarine-pale", Xb, Yb, Zb),
        ("plinth", "unit", "neutral-tint-pale", (-0.29, 0.28), (0.016, 0.032), (-0.298, 0.298)),
        ("case", "unit", "paper", (-0.322, 0.284), (0.032, 0.866), (-0.3, 0.3)),
        ("fascia", "unit", "neutral-tint-pale", (0.284, 0.309), (0.736, 0.819), (-0.298, 0.1)),
        ("tank", "tank", "yellow-ochre-pale", (-0.05, 0.285), (0.736, 0.846), (0.1, 0.299)),
        ("door-ring", "door", "neutral-tint-pale", (0.267, 0.311), (0.241, 0.701), (-0.23, 0.23), RND),
        ("door-glass", "door", "shadow-blue", (0.298, 0.314), (0.31, 0.632), (-0.161, 0.161), RND),
    ],
    "manga": [
        ("blanket", "blanket", "tone-light", Xb, Yb, Zb),
        ("plinth", "unit", "tone-dark", (-0.32, 0.298), (0.016, 0.053), (-0.296, 0.296)),
        ("unit", "unit", "white", (-0.32, 0.307), (0.053, 0.866), (-0.299, 0.299)),
        ("panel", "unit", "tone-light", (0.3, 0.309), (0.745, 0.843), (-0.292, 0.292)),
        ("tank-pull", "tank", "black", (0.305, 0.311), (0.768, 0.79), (0.121, 0.247)),
        ("door-frame", "door", "white", (0.288, 0.317), (0.263, 0.679), (-0.208, 0.208), RND),
        ("lens", "door", "tone-dark", (0.315, 0.325), (0.314, 0.628), (-0.157, 0.157), RND),
    ],
    "futuristic": [
        ("blanket", "blanket", "hull-deep", Xb, Yb, Zb, {"chamfer": 0.004}),
        ("cabinet", "unit", "hull", (-0.345, 0.284), (0.016, 0.866), (-0.3, 0.3), {"chamfer": 0.05}),
        ("console", "unit", "hull-lift", (0.264, 0.307), (0.736, 0.846), (-0.28, 0.29), {"chamfer": 0.008}),
        ("port", "door", "holo", (0.242, 0.31), (0.245, 0.7), (-0.21, 0.21), {"axis": "x", "exponent": 4}),
        ("drum-glass", "door", "visor", (0.3, 0.314), (0.285, 0.66), (-0.17, 0.17), {"axis": "x", "exponent": 4}),
    ],
    "retro": [
        ("moving-blanket", "blanket", "burnt-orange-flat", Xb, Yb, Zb),
        ("lower-frame", "unit", "teal-flat", (-0.32, 0.285), (0.016, 0.056), (-0.3, 0.3)),
        ("enamel-cabinet", "unit", "cream", (-0.32, 0.285), (0.056, 0.846), (-0.3, 0.3)),
        ("top-cover", "unit", "mustard-flat", (-0.32, 0.285), (0.846, 0.866), (-0.3, 0.3)),
        ("tank-fascia", "tank", "mustard-flat", (0.245, 0.287), (0.736, 0.846), (0.1, 0.299)),
        ("door-bezel", "door", "burnt-orange-flat", (0.276, 0.31), (0.241, 0.701), (-0.23, 0.23), RND),
        ("glass-port", "door", "teal-flat", (0.289, 0.312), (0.313, 0.629), (-0.158, 0.158), RND),
    ],
}
DEC = {
    "goofy": (T("A fat cream dryer with a big blue porthole sits on a cherry blanket.", "Ein dicker heller Trockner mit großem blauem Bullauge sitzt auf einer kirschroten Decke."), T("The round door keeps its swollen 1:200 size; the yellow tank is the one accent at the top.", "Die runde Tür behält ihre geschwollene Größe aus 1:200; der gelbe Tank ist der eine Akzent oben."), T("Walls, top and rear as one unit ball-box.", "Wände, Deckel und Rückseite als ein Gerätekasten."), T("Lint filter, tape and feet.", "Flusensieb, Klebeband und Füße.")),
    "aquarell": (T("A paper-white dryer with a blue porthole on a pale ultramarine blanket", "Ein papierweißer Trockner mit blauem Bullauge auf einer blass ultramarinblauen Decke"), T("The ochre tank front sits beside the grey fascia", "Die ockerfarbene Tankfront sitzt neben der grauen Blende"), T("Case as one wash on a thin plinth wash", "Gehäuse als eine Lasur auf einer dünnen Sockellasur"), T("Lint cassette and feet sink into the paper", "Flusenkassette und Füße versinken im Papier")),
    "manga": (T("White dryer box with a dark round lens on a toned blanket.", "Weißer Trocknerkasten mit dunkler runder Linse auf getönter Decke."), T("The toned panel and the black tank pull sit above the door frame.", "Die getönte Blende und der schwarze Tankgriff sitzen über dem Türrahmen."), T("Sides, top and front as one white unit on a dark plinth.", "Seiten, Deckel und Front als ein weißes Gerät auf dunklem Sockel."), T("Drum opening, lint filter and tank body.", "Trommelöffnung, Flusensieb und Tankkörper.")),
    "futuristic": (T("Dryer pod on a blanket with a holo port", "Trockner-Kapsel auf Decke mit Holo-Luke"), T("Rounded-square port with visor glass under the lifted console", "Abgerundet-quadratische Luke mit Visierglas unter der aufgehellten Konsole"), T("Chamfered hull block", "Gefaster Rumpfblock"), T("Drawer and filter", "Schublade und Filter")),
    "retro": (T("Second-hand tumble dryer on a moving blanket.", "Gebrauchter Wäschetrockner auf Umzugsdecke."), T("Cream cabinet with a mustard top cover, an orange door bezel and a teal glass port.", "Cremefarbenes Gehäuse mit senffarbenem Deckel, orangefarbener Türblende und petrolfarbenem Glas."), T("1 cabinet on 1 lower frame band.", "1 Gehäuse auf 1 Rahmenband."), T("Feet, selector, hinge, tank pull and lint filter are omitted.", "Füße, Wahlschalter, Scharnier, Tankgriff und Flusensieb entfallen.")),
}
if __name__ == "__main__":
    L.main(SLUG, K, VALID, REAL, PARTS, DEC, sys.argv)
