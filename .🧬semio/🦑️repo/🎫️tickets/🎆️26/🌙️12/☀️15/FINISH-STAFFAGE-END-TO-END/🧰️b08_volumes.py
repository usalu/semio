"""🧊️ Batch b08: the few fields of `asset.volumes["500"]` that the rule `volumes-feature` demands once the 1:500 drawing exists.
A solid may not be thinner than min(75 mm, the thinnest filled shape drawn for its bone). The schematic structure solids
(members, joints, masses, supports of the frame model) are thickened to that limit, typed here per solid; the fine inner parts
of the two fans, which the 1:500 drawing leaves out, are declared `texture` (kept in the model, outside the generalised mass).
Run: python3 "<this file>" [write]   (without `write` it only lists the edits)"""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("b08_kit", os.path.join(HERE, "🧰️b08_kit.py"))
kit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kit)

ROD75 = [[0, 0], [0, 0.0375], [0.075, 0.0375], [0.075, 0]]  # a member stub of one 1:500 feature: 75 mm long, 75 mm across
EDITS = {
    "desktop-monitor": {  # bone panel is drawn 35 mm thin, bone base 12 mm
        ("structure", "member-panel-frame"): {"size": [0.1, 0.036, 0.46]},
        ("structure", "joint-tilt-hinge"): {"size": [0.036, 0.036, 0.064]},
        ("structure", "mass-panel"): {"radii": [0.03, 0.018, 0.03]},
        ("structure", "support-base-contact"): {"size": [0.2, 0.0125, 0.24], "transform": {"translation": [0.105, 0.00625, 0.0]}},
    },
    "electric-fan-heater": {  # knob and fan have no drawing of their own (75 mm), bone body is drawn 34 mm thin
        ("structure", "member-knob"): {"profile": ROD75},
        ("structure", "member-fan"): {"profile": ROD75},
        ("structure", "mass-motor"): {"size": [0.035, 0.046, 0.054]},
        ("structure", "support-foot-back-right"): {"size": [0.035, 0.035, 0.035], "transform": {"translation": [-0.058, 0.0175, -0.075]}},
        ("structure", "support-foot-back-left"): {"size": [0.035, 0.035, 0.035], "transform": {"translation": [-0.058, 0.0175, 0.075]}},
        ("structure", "support-foot-front-right"): {"size": [0.035, 0.035, 0.035], "transform": {"translation": [0.058, 0.0175, -0.075]}},
        ("structure", "support-foot-front-left"): {"size": [0.035, 0.035, 0.035], "transform": {"translation": [0.058, 0.0175, 0.075]}},
    },
    "decentralised-hrv-fan": {  # the parts inside the sleeve are below the 75 mm feature and not drawn at 1:500
        ("body", "strut"): {"texture": True},
        ("body", "stator"): {"texture": True},
        ("body", "blade-1"): {"texture": True},
        ("body", "hub"): {"texture": True},
        ("structure", "joint-bearing"): {"profile": [[-0.11, 0.0], [-0.11, 0.0375], [-0.035, 0.0375], [-0.035, 0.0]]},
        ("structure", "mass-unit"): {"radii": [0.0375, 0.0375, 0.0375]},
    },
    "duct-fan": {  # the spider and the blades are below the feature and not drawn; ring (30 mm) and spigot (60 mm) are drawn that deep
        ("body", "strut"): {"texture": True},
        ("body", "flange"): {"texture": True},
        ("body", "bearing"): {"texture": True},
        ("body", "blade-1"): {"texture": True},
        ("body", "shaft"): {"texture": True},
        ("structure", "mass-fan"): {"radii": [0.016, 0.016, 0.016]},
        ("structure", "support-wall-screw-bottom"): {"profile": [[0, 0], [0, 0.00625], [0.0125, 0.00625], [0.0125, 0]]},
    },
    "circulation-pump": {  # everything behind casing, can and window is below the feature and not drawn at 1:500
        **{("body", sid): {"texture": True} for sid in (
            "suction-divider", "wet-rotor-can", "radial-front", "seat-front", "radial-rear", "seat-rear", "thrust-washer", "thrust-retainer",
            "drive-shaft", "rotor-drum", "impeller-back", "impeller-vane", "impeller-eye")},
    },
}

if __name__ == "__main__":
    only = [a for a in sys.argv[1:] if a != "write"]
    for slug, edits in EDITS.items():
        if only and slug not in only:
            continue
        for (lst, sid), fields in edits.items():
            print(slug, lst, sid, fields)
        if "write" in sys.argv:
            kit.edit_solids(kit.Board(slug), "500", edits)
            print("written", slug)
