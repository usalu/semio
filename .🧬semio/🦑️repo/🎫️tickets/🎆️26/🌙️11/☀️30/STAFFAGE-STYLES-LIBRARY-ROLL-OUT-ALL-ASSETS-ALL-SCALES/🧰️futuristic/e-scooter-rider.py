"""🛴️ The e-scooter rider, handcrafted futuristic at every scale: a rider in a plated jacket and a domed helmet with a cyan visor on a scooter of chamfered plates whose wheels are cyan light rings, with a lit deck edge, a segmented stem with a light line and a white head light, and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/e-scooter-rider", {"hull-deep": "softshell", "hull": "softshell", "hull-lift": "softshell", "visor": "plastic", "holo": "plastic", "cyan": "plastic", "magenta": "plastic", "glow": "plastic"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "stretch-trouser", "shank": "stretch-trouser", "foot": "canvas-sneaker", "toe": "canvas-sneaker", "hand": "leather-glove"}.items()}, "head": "eps-helmet", "neck": "skin", "pelvis": "stretch-trouser", "deck": "anodised", "fork": "anodised", "stem": "anodised", "wheel-f": "rubber", "wheel-r": "rubber"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def wheels(d, inner, rotor, hub):
    for w in ("wheel-f", "wheel-r"):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.108, inner, -0.025, 0.025)
        if rotor:
            d.ring(w, f"{w}-rotor", "hull-deep", (0, 0), 0.068, 0.034, -0.03, 0.03, mat="motor-alloy")
        if hub:
            d.plate(w, f"{w}-hub", hub, octa(0, 0, 0.022), -0.036, 0.036, mat="steel-disc")


def scale50():
    d = F.at(50)
    d.plate("deck", "deck", "hull", [(-0.316, 0.111), (-0.3, 0.095), (0.25, 0.095), (0.268, 0.113), (0.268, 0.15), (-0.316, 0.15)], -0.075, 0.075)
    d.plate("deck", "deck-mat", "hull-deep", box(-0.272, 0.15, 0.212, 0.158), -0.066, 0.066, mat="griptape")
    d.plate("deck", "deck-light", "cyan", box(-0.28, 0.112, 0.23, 0.126), -0.078, 0.078)
    d.plate("deck", "scooter-neck", "hull-lift", [(0.219, 0.098), (0.268, 0.098), (0.414, 0.262), (0.43, 0.322), (0.385, 0.322), (0.24, 0.15)], -0.03, 0.03)
    d.plate("deck", "fender", "hull", [(-0.55, 0.112), (-0.55, 0.16), (-0.505, 0.23), (-0.4, 0.244), (-0.32, 0.2), (-0.3, 0.15), (-0.325, 0.15), (-0.4, 0.228), (-0.492, 0.216), (-0.532, 0.155), (-0.532, 0.112)], -0.028, 0.028, mat="plastic")
    d.plate("deck", "tail-light", "magenta", box(-0.553, 0.11, -0.538, 0.15), -0.031, 0.031)
    d.plate("fork", "steerer", "hull-deep", box(0.0, -0.016, 0.135, 0.016), -0.015, 0.015, mat="steel-disc")
    d.plate("fork", "crown", "hull-lift", box(0.125, -0.022, 0.157, 0.024, 0.006), -0.051, 0.051)
    d.plate("stem", "stem-core", "hull-deep", box(0.0, -0.04, 0.735, -0.008), -0.014, 0.014)
    for i, (u0, u1) in enumerate(((0.01, 0.22), (0.235, 0.45), (0.465, 0.672))):
        d.plate("stem", f"stem-shaft-{i}", "hull", box(u0, -0.05, u1, 0.002, 0.008), -0.024, 0.024)
    d.plate("stem", "stem-light", "cyan", box(0.06, -0.057, 0.64, -0.05), -0.007, 0.007)
    d.plate("stem", "stem-head", "hull-lift", box(0.672, -0.052, 0.737, 0.004, 0.01), -0.032, 0.032)
    d.plate("stem", "bar", "hull-deep", octa(0.719, -0.024, 0.012), -0.2, 0.2)
    d.plate("stem", "display", "holo", box(0.737, -0.045, 0.746, -0.005), -0.02, 0.02, role="body")
    d.plate("stem", "headlight", "glow", box(0.69, -0.066, 0.722, -0.052), -0.014, 0.014)
    for side, s in SIDES:
        d.plate("deck", f"stay-{side}", "hull", [(-0.452, 0.086), (-0.3, 0.1), (-0.3, 0.15), (-0.452, 0.13)], *span(s, 0.04, 0.056), far=s > 0)
        d.plate("fork", f"blade-{side}", "hull", [(0.135, -0.016), (0.293, -0.012), (0.293, 0.016), (0.135, 0.021)], *span(s, 0.036, 0.049), far=s > 0)
        d.plate("stem", f"grip-{side}", "hull-lift", octa(0.719, -0.024, 0.019), *span(s, 0.095, 0.212), mat="rubber", far=s > 0)
        d.plate("stem", f"grip-light-{side}", "cyan", octa(0.719, -0.024, 0.019), *span(s, 0.212, 0.224), far=s > 0)
    wheels(d, 0.082, True, "magenta")
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.082), (0.04, 0.09), (0.38, 0.07), (0.455, 0.054)], ls=0.9)
        d.plate(T, f"thigh-plate-{side}", "hull-lift", [(0.1, 0.06), (0.1, 0.099), (0.36, 0.08), (0.36, 0.05)], -0.04, 0.04)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.042), -0.046, 0.046)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.04, 0.02), (-0.04, 0.045), (-0.02, 0.06), (0.03, 0.058), (0.045, 0.04), (0.03, 0.02)], -0.034, 0.034)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.07), (0.03, 0.044), (0.3, 0.044), (0.44, 0.036), (0.44, -0.04), (0.3, -0.05), (0.12, -0.075)], -0.05, 0.05)
        d.tube(K, f"clip-{side}", "cyan", [(0.31, 0.052), (0.356, 0.05)])
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.168, 0.172), (0.03, 0.172), (0.03, 0.2), (-0.03, 0.262), (-0.13, 0.268), (-0.168, 0.245)]), -0.045, 0.045)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(-0.168, 0.158, 0.03, 0.172)), -0.048, 0.048)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.03, 0.172), (0.095, 0.172), (0.105, 0.18), (0.105, 0.19), (0.03, 0.2)]), -0.045, 0.045)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.03, 0.158, 0.1, 0.172)), -0.048, 0.048)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.04, 0.03), (-0.015, 0.056), (0.045, 0.056), (0.075, 0.036)])
        d.tube(A, f"arm-{side}", "hull", [(0.06, 0.05), (0.3, 0.045), (0.33, 0.032)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.032), -0.036, 0.036)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.015, 0.038), (0.07, 0.046), (0.22, 0.042), (0.245, 0.032)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.09, 0.0485), (0.115, 0.048)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.02, -0.02), (-0.02, 0.022), (0.1, 0.022), (0.125, 0.0), (0.125, -0.05), (0.1, -0.064), (0.07, -0.064), (0.07, -0.02)], -0.044, 0.044)
        d.plate(H, f"knuckles-{side}", "hull", [(0.07, 0.004), (0.07, 0.027), (0.105, 0.027), (0.129, 0.004)], -0.04, 0.04)
        d.plate(H, f"thumb-{side}", "hull", [(0.0, -0.06), (0.0, -0.02), (0.1, -0.02), (0.1, -0.04), (0.03, -0.062)], *span(s, -0.053, -0.044))
        d.plate("head", f"comm-{side}", "magenta", octa(-0.01, 0.02, 0.02), *span(s, 0.07, 0.079), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.112, 0.11), (-0.04, 0.172), (0.09, 0.168)]), -0.076, 0.118)
    d.slab("torso", "waist", "hull", sym([(-0.12, 0.17), (0.0, 0.165), (0.12, 0.17)]), -0.16, 0.12)
    d.slab("torso", "reflector", "cyan", box(0.12, -0.16, 0.134, 0.16), -0.152, 0.112)
    d.slab("torso", "chest", "hull", sym([(0.134, 0.172), (0.3, 0.197), (0.4, 0.195), (0.455, 0.16), (0.484, 0.09)]), -0.16, 0.122)
    d.slab("torso", "breast", "hull-lift", sym([(0.16, 0.13), (0.3, 0.155), (0.39, 0.15), (0.44, 0.1)]), -0.174, -0.16)
    d.slab("torso", "chevron", "magenta", [(0.33, -0.06), (0.285, 0), (0.33, 0.06), (0.356, 0.06), (0.311, 0), (0.356, -0.06)], -0.181, -0.174)
    d.slab("torso", "zip", "cyan", box(0.165, -0.007, 0.27, 0.007), -0.18, -0.174)
    d.slab("torso", "pack", "hull", sym([(0.2, 0.1), (0.42, 0.1)]), 0.122, 0.129)
    d.slab("torso", "spine-light", "cyan", box(0.24, -0.02, 0.38, 0.02), 0.129, 0.135)
    d.plate("neck", "neck", "hull-deep", box(-0.03, -0.06, 0.13, 0.02), -0.05, 0.05)
    d.plate("neck", "collar", "hull", [(-0.036, -0.089), (-0.036, 0.062), (0.03, 0.062), (0.06, 0.03), (0.06, -0.07)], -0.082, 0.082, mat="softshell")
    d.plate("head", "jaw", "hull", [(-0.083, -0.075), (-0.083, 0.04), (-0.03, 0.095), (0.03, 0.095), (0.03, -0.115), (-0.04, -0.115)], -0.07, 0.07, mat="skin")
    d.plate("head", "dome", "hull-lift", [(0.02, -0.126), (0.02, 0.145), (0.1, 0.145), (0.15, 0.1), (0.187, 0.03), (0.187, -0.05), (0.15, -0.105), (0.09, -0.126)], -0.07, 0.07)
    for side, s in SIDES:
        d.plate("head", f"dome-side-{side}", "hull-lift", [(0.035, -0.1), (0.035, 0.115), (0.09, 0.115), (0.13, 0.08), (0.16, 0.02), (0.16, -0.04), (0.13, -0.085), (0.08, -0.1)], *span(s, 0.07, 0.108), far=False)
    d.plate("head", "visor", "cyan", [(-0.04, -0.119), (-0.04, -0.06), (0.02, -0.035), (0.02, -0.119)], -0.074, 0.074, mat="skin")
    d.plate("head", "crest", "cyan", [(0.15, -0.105), (0.187, -0.05), (0.187, 0.03), (0.15, 0.1), (0.157, 0.104), (0.195, 0.032), (0.195, -0.052), (0.157, -0.11)], -0.007, 0.007)
    d.plate("head", "tail", "hull-deep", [(-0.14, 0.09), (-0.14, 0.15), (0.04, 0.158), (0.055, 0.145), (0.0, 0.1)], -0.02, 0.02, mat="hair")
    d.tube("torso", "companion", "holo", [(0.52, 0.01), (0.552, 0.03), (0.562, 0.03), (0.594, 0.01)], at=(0.06, 0.196), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.551, 0.032), (0.563, 0.032)], at=(0.06, 0.196), far=False)
    d.decide(
        essence=("A rider in a plated jacket on a scooter of chamfered plates: a deck with a cyan edge light, a rear fender with a magenta tail light, a raised neck plate, a fork crown with two blades, a stem of three shaft plates on a dark core with a cyan light line, a white head light, a small hologram display and bar-end lights, wheels as cyan light rings around a floating rotor with a magenta hub; the rider wears thigh shells with raised plates, greaves with a cyan trouser clip band, shoes on magenta soles, a waist ring under a cyan reflector seam, a chest shell with breast plate, magenta chevron and cyan zip seam, pauldrons, gauntlets with a cyan band, fist gloves, a domed helmet in two tiers with a cyan crest over a cyan visor, and a companion shard hovers at the left shoulder.", "Eine Fahrerin in Plattenjacke auf einem Roller aus gefasten Platten: ein Trittbrett mit cyanfarbenem Kantenlicht, ein hinterer Kotflügel mit magentafarbenem Rücklicht, eine erhabene Halsplatte, eine Gabelbrücke mit zwei Scheiden, eine Lenksäule aus drei Schaftplatten auf dunklem Kern mit cyanfarbener Lichtlinie, ein weißer Scheinwerfer, eine kleine Hologrammanzeige und Lenkerendlichter, Räder als cyanfarbene Lichtringe um einen schwebenden Rotor mit magentafarbener Nabe; die Fahrerin trägt Oberschenkelschalen mit erhabenen Platten, Beinschienen mit cyanfarbenem Hosenklammerband, Schuhe auf magentafarbenen Sohlen, einen Taillenring unter cyanfarbener Reflektorfuge, eine Brustschale mit Brustplatte, magentafarbenem Winkel und cyanfarbener Reißverschlussfuge, Schulterstücke, Stulpen mit Cyanband, Fausthandschuhe, einen zweistufigen Kuppelhelm mit cyanfarbenem Kamm über cyanfarbenem Visier, und ein Begleitsplitter schwebt an der linken Schulter."),
        proportions=("Rider 1.91 m on the 0.16 m deck, scooter 1.09 m long, bar 0.45 m wide at 1.09 m, wheels 0.216 m; hip, knee, ankle, shoulder, elbow, wrist, steering axis and axles are the measured ones; straight edges, 45° chamfers, octagonal limbs, the wheels the only circles.", "Fahrerin 1,91 m auf dem 0,16 m hohen Trittbrett, Roller 1,09 m lang, Lenker 0,45 m breit auf 1,09 m, Räder 0,216 m; Hüfte, Knie, Knöchel, Schulter, Ellbogen, Handgelenk, Lenkachse und Radachsen sind die gemessenen; gerade Kanten, 45°-Fasen, achteckige Glieder, die Räder die einzigen Kreise."),
        simplified=("Jacket and trousers are suit plates, the reflective band is a lit seam, the bicycle helmet is a dome over a jaw plate with a visor, the pony tail is a tail plate, each glove is a fist of palm, knuckle plate and thumb, tyre and motor are a light ring with a rotor, the stem is segmented.", "Jacke und Hose sind Anzugplatten, das Reflexband ist eine Leuchtfuge, der Fahrradhelm ist eine Kuppel über einer Kieferplatte mit Visier, der Pferdeschwanz ist eine Schweifplatte, jeder Handschuh ist eine Faust aus Handfläche, Knöchelplatte und Daumen, Reifen und Motor sind ein Lichtring mit Rotor, die Lenksäule ist segmentiert."),
        omitted=("Face, ears, single fingers, helmet straps and vents, side stand, brake lever, throttle, bell, caliper, latch, front fender, headset cups, folds.", "Gesicht, Ohren, einzelne Finger, Helmriemen und Lüftungen, Seitenständer, Bremshebel, Gasgriff, Klingel, Bremssattel, Verriegelung, vorderer Kotflügel, Steuersatzschalen, Falten."))


def scale100():
    d = F.at(100)
    d.plate("deck", "deck", "hull", [(-0.316, 0.115), (-0.296, 0.095), (0.248, 0.095), (0.268, 0.115), (0.268, 0.158), (-0.316, 0.158)], -0.075, 0.075)
    d.plate("deck", "deck-light", "cyan", box(-0.28, 0.105, 0.23, 0.13), -0.079, 0.079)
    d.plate("deck", "scooter-neck", "hull-lift", [(0.219, 0.098), (0.268, 0.098), (0.414, 0.262), (0.43, 0.322), (0.37, 0.322), (0.23, 0.158)], -0.03, 0.03)
    d.plate("stem", "stem", "hull", box(0.0, -0.054, 0.68, 0.006, 0.02), -0.03, 0.03)
    d.plate("stem", "stem-light", "cyan", box(0.08, -0.064, 0.6, -0.054), -0.0125, 0.0125)
    d.plate("stem", "stem-head", "hull-lift", box(0.68, -0.056, 0.742, 0.008), -0.034, 0.034)
    d.plate("stem", "bar", "hull-deep", octa(0.719, -0.024, 0.017), -0.224, 0.224, mat="rubber")
    d.plate("stem", "headlight", "glow", box(0.688, -0.07, 0.722, -0.056), -0.016, 0.016)
    for side, s in SIDES:
        d.plate("deck", f"stay-{side}", "hull", [(-0.452, 0.086), (-0.3, 0.1), (-0.3, 0.158), (-0.452, 0.13)], *span(s, 0.034, 0.059), far=s > 0)
        d.plate("fork", f"blade-{side}", "hull", [(0.0, -0.02), (0.293, -0.014), (0.293, 0.018), (0.0, 0.024)], *span(s, 0.03, 0.055), far=s > 0)
    wheels(d, 0.078, False, "hull-deep")
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.082), (0.04, 0.092), (0.38, 0.072), (0.455, 0.056)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull", [(-0.035, -0.06), (-0.035, 0.04), (-0.01, 0.06), (0.04, 0.058), (0.3, 0.046), (0.44, 0.038), (0.44, -0.042), (0.3, -0.052), (0.12, -0.075)], -0.051, 0.051)
        d.tube(K, f"clip-{side}", "cyan", [(0.3, 0.056), (0.36, 0.053)])
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.168, 0.158), (0.03, 0.158), (0.03, 0.2), (-0.03, 0.262), (-0.13, 0.268), (-0.168, 0.24)]), -0.047, 0.047)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.03, 0.158), (0.085, 0.158), (0.105, 0.178), (0.105, 0.19), (0.03, 0.2)]), -0.047, 0.047)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.034), (-0.012, 0.056), (0.05, 0.056), (0.09, 0.05), (0.33, 0.042)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.036), (0.07, 0.046), (0.26, 0.038)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.085, 0.05), (0.115, 0.049)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.02, -0.02), (-0.02, 0.024), (0.105, 0.024), (0.128, 0.0), (0.128, -0.044), (0.108, -0.064), (0.07, -0.064), (0.07, -0.02)], -0.045, 0.045)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.112, 0.112), (-0.04, 0.172), (0.09, 0.168)]), -0.076, 0.118)
    d.slab("torso", "waist", "hull", sym([(-0.12, 0.17), (0.0, 0.165), (0.11, 0.17)]), -0.162, 0.122)
    d.slab("torso", "reflector", "cyan", box(0.11, -0.162, 0.135, 0.162), -0.154, 0.114)
    d.slab("torso", "chest", "hull", sym([(0.135, 0.172), (0.3, 0.197), (0.4, 0.195), (0.455, 0.16), (0.484, 0.09)]), -0.174, 0.129)
    d.slab("torso", "chevron", "magenta", [(0.335, -0.07), (0.283, 0), (0.335, 0.07), (0.371, 0.07), (0.319, 0), (0.371, -0.07)], -0.188, -0.174)
    d.slab("torso", "spine-light", "cyan", box(0.22, -0.02, 0.4, 0.02), 0.129, 0.14)
    d.plate("neck", "collar", "hull", [(-0.036, -0.089), (-0.036, 0.062), (0.05, 0.062), (0.13, 0.02), (0.13, -0.06), (0.06, -0.08)], -0.082, 0.082, mat="softshell")
    d.plate("head", "jaw", "hull", [(-0.083, -0.075), (-0.083, 0.04), (-0.03, 0.095), (0.03, 0.095), (0.03, -0.115), (-0.04, -0.115)], -0.072, 0.072, mat="skin")
    d.plate("head", "dome", "hull-lift", [(0.02, -0.126), (0.02, 0.145), (0.1, 0.145), (0.15, 0.1), (0.187, 0.03), (0.187, -0.05), (0.15, -0.105), (0.09, -0.126)], -0.072, 0.072)
    for side, s in SIDES:
        d.plate("head", f"dome-side-{side}", "hull-lift", [(0.04, -0.096), (0.04, 0.112), (0.09, 0.112), (0.128, 0.076), (0.156, 0.02), (0.156, -0.04), (0.128, -0.082), (0.08, -0.096)], *span(s, 0.072, 0.108), far=False)
    d.plate("head", "visor", "cyan", [(-0.045, -0.121), (-0.045, -0.06), (0.02, -0.035), (0.02, -0.121)], -0.077, 0.077, mat="skin")
    d.tube("torso", "companion", "holo", [(0.515, 0.012), (0.552, 0.034), (0.562, 0.034), (0.599, 0.012)], at=(0.06, 0.193), role="body", far=False)
    d.decide(
        essence=("Panel level: a rider in a plated jacket on a scooter of one shell per part: a deck with a cyan edge light, a neck plate, rear stays, fork blades, a stem shell with a cyan light line and a white head light, a bar, wheels as cyan light rings with a dark hub; thigh shells, greaves with the cyan clip band, shoes with toe caps, a waist shell under the cyan reflector seam, a chest shell with the magenta chevron and a cyan spine light, arm shells, gauntlets with a cyan band, fist gloves, a domed two-tier helmet over a cyan visor and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Fahrerin in Plattenjacke auf einem Roller mit einer Schale je Teil: ein Trittbrett mit cyanfarbenem Kantenlicht, eine Halsplatte, Hinterbaustreben, Gabelscheiden, eine Lenksäulenschale mit cyanfarbener Lichtlinie und weißem Scheinwerfer, ein Lenker, Räder als cyanfarbene Lichtringe mit dunkler Nabe; Oberschenkelschalen, Beinschienen mit cyanfarbenem Klammerband, Schuhe mit Zehenkappen, eine Taillenschale unter der cyanfarbenen Reflektorfuge, eine Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Armschalen, Stulpen mit Cyanband, Fausthandschuhe, ein zweistufiger Kuppelhelm über cyanfarbenem Visier und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Rider 1.91 m on the 0.16 m deck, scooter 1.09 m long, bar 0.45 m wide; struts of 0.025 m and more, light strips of 0.025 m, ring width 0.03 m, chamfers of 0.02 m.", "Fahrerin 1,91 m auf dem 0,16 m hohen Trittbrett, Roller 1,09 m lang, Lenker 0,45 m breit; Streben ab 0,025 m, Lichtstreifen von 0,025 m, Ringbreite 0,03 m, Fasen von 0,02 m."),
        simplified=("The stem is one shell, grips and bar are one bar, fork crown and steerer are part of the blades, knee plate and greave are one shell, pauldron and arm are one shell, breast plate and pack are part of the chest shell, neck and collar are one plate, the glove is one fist.", "Die Lenksäule ist eine Schale, Griffe und Lenker sind eine Stange, Gabelbrücke und Schaft gehören zu den Scheiden, Knieplatte und Beinschiene sind eine Schale, Schulterstück und Arm sind eine Schale, Brustplatte und Rückenmodul gehören zur Brustschale, Hals und Kragen sind eine Platte, der Handschuh ist eine Faust."),
        omitted=("Rear fender and tail light, rotor, magenta hubs and soles, display, bar-end lights, thumb and knuckle plates, thigh plates, zip seam, crest, tail plate, comm nodes, the eye of the shard.", "Hinterer Kotflügel und Rücklicht, Rotor, magentafarbene Naben und Sohlen, Anzeige, Lenkerendlichter, Daumen und Knöchelplatten, Oberschenkelplatten, Reißverschlussfuge, Kamm, Schweifplatte, Funkknoten, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    d.plate("deck", "deck", "hull", [(-0.316, 0.095), (0.228, 0.095), (0.268, 0.135), (0.268, 0.158), (-0.316, 0.158)], -0.075, 0.075)
    d.plate("deck", "scooter-neck", "hull", [(0.2, 0.098), (0.268, 0.098), (0.43, 0.29), (0.43, 0.322), (0.36, 0.322), (0.2, 0.158)], -0.03, 0.03)
    d.plate("stem", "stem", "hull", box(0.0, -0.054, 0.742, 0.006), -0.03, 0.03)
    d.plate("stem", "bar", "hull-deep", octa(0.715, -0.024, 0.025), -0.224, 0.224, mat="rubber")
    for side, s in SIDES:
        d.plate("deck", f"stay-{side}", "hull-deep", [(-0.452, 0.086), (-0.3, 0.1), (-0.3, 0.158), (-0.452, 0.14)], *span(s, 0.03, 0.07), far=False)
        d.plate("fork", f"blade-{side}", "hull-deep", box(0.0, -0.025, 0.293, 0.025), *span(s, 0.03, 0.06), far=False)
    wheels(d, 0.058, False, None)
    for side, s in SIDES:
        T, K, Ft, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.09), (0.455, 0.06)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.03, -0.065), (-0.03, 0.055), (0.44, 0.04), (0.44, -0.044), (0.12, -0.075)], -0.052, 0.052)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.168, 0.158), (0.105, 0.158), (0.105, 0.19), (-0.03, 0.265), (-0.168, 0.265)]), -0.048, 0.048)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.055), (0.09, 0.053), (0.33, 0.044)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.042), (0.26, 0.04)])
        d.plate(H, f"glove-{side}", "hull-deep", box(-0.02, -0.06, 0.128, 0.026, (0, 0, 0.03, 0)), -0.045, 0.045)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.112, 0.132), (-0.072, 0.172), (0.09, 0.168)]), -0.08, 0.115)
    d.slab("torso", "waist", "hull", sym([(-0.119, 0.17), (0.1, 0.168)]), -0.164, 0.108)
    d.slab("torso", "belt", "cyan", box(0.1, -0.164, 0.15, 0.164), -0.156, 0.1)
    d.slab("torso", "chest", "hull", sym([(0.15, 0.172), (0.3, 0.197), (0.4, 0.195), (0.482, 0.113)]), -0.174, 0.108)
    d.slab("torso", "chest-node", "magenta", octa(0.33, 0, 0.034), -0.2, -0.174)
    d.plate("neck", "collar", "hull-deep", box(-0.031, -0.087, 0.135, 0.052, (0, 0, 0.04, 0)), -0.072, 0.072, mat="softshell")
    d.plate("head", "helmet", "hull-lift", [(-0.083, -0.075), (-0.083, 0.04), (-0.03, 0.095), (0.02, 0.145), (0.11, 0.145), (0.187, 0.068), (0.187, -0.065), (0.126, -0.126), (0.02, -0.126), (0.02, -0.115), (-0.043, -0.115)], -0.108, 0.108)
    d.plate("head", "visor", "cyan", box(-0.045, -0.124, 0.02, -0.05), -0.112, 0.112, mat="skin")
    d.tube("torso", "companion", "holo", [(0.515, 0.015), (0.56, 0.04), (0.605, 0.015)], at=(0.06, 0.184), role="body", far=False)
    d.decide(
        essence=("Module level: a rider and a scooter of one module per rigid group: deck, neck plate, dark stays and fork blades, stem, bar and open cyan light rings; thigh, shank and shoe modules, a pelvis module, a waist and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and glove modules, a collar, a helmet with a cyan visor band and the companion shard hovering at the shoulder.", "Modulstufe: eine Fahrerin und ein Roller aus einem Modul je starrer Gruppe: Trittbrett, Halsplatte, dunkle Streben und Gabelscheiden, Lenksäule, Lenker und offene cyanfarbene Lichtringe; Oberschenkel-, Unterschenkel- und Schuhmodule, ein Beckenmodul, ein Taillen- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handschuhmodule, ein Kragen, ein Helm mit cyanfarbenem Visierband und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Rider 1.91 m on the 0.16 m deck, scooter 1.09 m long, bar 0.45 m wide; struts of 0.05 m, ring width 0.05 m, light bands of 0.05 m, chamfers of 0.04 m, the node 0.07 m, the shard 0.08 m.", "Fahrerin 1,91 m auf dem 0,16 m hohen Trittbrett, Roller 1,09 m lang, Lenker 0,45 m breit; Streben von 0,05 m, Ringbreite 0,05 m, Lichtbänder von 0,05 m, Fasen von 0,04 m, der Knoten 0,07 m, der Splitter 0,08 m."),
        simplified=("Stem and stem head are one plate, shoe and toe cap are one plate, the helmet is one plate, the trunk is two wedges, the chevron is a node, the glove is a block.", "Lenksäule und Lenkerkopf sind eine Platte, Schuh und Zehenkappe sind eine Platte, der Helm ist eine Platte, der Rumpf besteht aus zwei Keilen, der Winkel ist ein Knoten, der Handschuh ist ein Block."),
        omitted=("Deck, stem, clip, spine and gauntlet lights, head light, hubs, helmet tiers, everything the panel level already left out.", "Trittbrett-, Lenksäulen-, Klammer-, Rücken- und Stulpenlichter, Scheinwerfer, Naben, Helmstufen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    d.plate("deck", "deck", "hull", box(-0.316, 0.085, 0.268, 0.158), -0.075, 0.075)
    d.plate("deck", "scooter-neck", "hull", [(0.19, 0.098), (0.268, 0.098), (0.43, 0.28), (0.43, 0.322), (0.35, 0.322), (0.19, 0.158)], -0.035, 0.035)
    d.plate("stem", "stem", "hull", box(0.0, -0.064, 0.739, 0.016), -0.04, 0.04)
    d.plate("stem", "bar", "hull-deep", octa(0.709, -0.024, 0.03), -0.224, 0.224, mat="rubber")
    for side, s in SIDES:
        d.plate("deck", f"stay-{side}", "hull-deep", box(-0.452, 0.085, -0.3, 0.158), *span(s, 0.03, 0.075))
        d.plate("fork", f"blade-{side}", "hull-deep", box(0.0, -0.03, 0.292, 0.03), *span(s, 0.03, 0.065))
    for w in ("wheel-f", "wheel-r"):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.108, 0.03, -0.028, 0.028)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.09), (0.47, 0.068)], ls=0.9)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.03, 0.0625), (0.44, 0.0625)], ls=0.85)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.168, 0.158), (0.105, 0.158), (0.105, 0.19), (-0.03, 0.265), (-0.168, 0.265)]), -0.05, 0.05)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.0625), (0.33, 0.0625)], ls=0.88)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.385, 0.0625)], ls=0.75)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.109, -0.172, 0.093, 0.172), -0.079, 0.118)
    d.slab("torso", "trunk", "hull", sym([(-0.119, 0.16), (0.38, 0.197), (0.5, 0.1)]), -0.174, 0.108)
    d.plate("head", "helmet", "hull", box(-0.081, -0.13, 0.197, 0.122, 0.07), -0.104, 0.104)
    d.plate("head", "visor", "cyan", box(-0.06, -0.134, 0.045, -0.03), -0.108, 0.108, mat="skin")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a leaning V trunk wedge, leg and arm plates reaching to the bar, on a deck plate with a stem plate and two cyan light rings as wheels.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem geneigten V-Rumpfkeil, Bein- und Armplatten, die zum Lenker reichen, auf einer Trittbrettplatte mit Lenksäulenplatte und zwei cyanfarbenen Lichtringen als Rädern."),
        proportions=("Rider 1.92 m on the deck, scooter 1.08 m long, bar 0.45 m wide; limb plates of 0.125 m, the stem widened to 0.08 m, the rings almost closed discs of 0.216 m, the visor band 0.105 m high.", "Fahrerin 1,92 m auf dem Trittbrett, Roller 1,08 m lang, Lenker 0,45 m breit; Gliedplatten von 0,125 m, die Lenksäule auf 0,08 m verbreitert, die Ringe fast geschlossene Scheiben von 0,216 m, das Visierband 0,105 m hoch."),
        simplified=("Trunk, waist and neck are one wedge, each glove is part of its forearm plate, shoe and toe are one plate, the stays and the blades are plain blocks, far limbs are as light as near ones.", "Rumpf, Taille und Hals sind ein Keil, jeder Handschuh gehört zur Unterarmplatte, Schuh und Zehe sind eine Platte, Streben und Scheiden sind schlichte Blöcke, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, every light under 0.125 m, hubs.", "Magenta, Begleitsplitter, Gürtel, jedes Licht unter 0,125 m, Naben."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the scooter hangs on deck, fork, stem and the two wheel bones, so steering, kicking and rolling animate it.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; der Roller hängt an Trittbrett, Gabel, Lenksäule und den beiden Radknochen, sodass Lenken, Anschieben und Rollen ihn bewegen."))
