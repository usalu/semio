"""🏃️ The jogger, handcrafted futuristic at every scale: a runner in a light stride suit with a cyan sash light across the chest, stride lights behind the thighs and at the heels, a streamlined helmet with a cyan brow bar over the visor, an arm display and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/jogger", {"hull-deep": "nylon-clothing", "hull": "nylon-clothing", "hull-lift": "nylon-clothing", "visor": "nylon-clothing", "holo": "nylon-clothing", "cyan": "nylon-clothing", "magenta": "nylon-clothing", "glow": "nylon-clothing"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"shank": "skin", "forearm": "skin", "hand": "skin", "fingers": "skin", "foot": "leather-shoe", "toe": "leather-shoe"}.items()}, "head": "hair", "neck": "skin"})
SIDES = (("l", 1), ("r", -1))
FINGERS = "fingers-l" in F.frames and any(s["bone"] == "fingers-l" for v in F.asset["representations"]["50"]["geometry"].values() for s in v)


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"hip-{side}", "hull", [(-0.03, 0.09), (0.02, 0.107), (0.16, 0.1), (0.175, 0.09)], ls=0.9)
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.175, 0.092), (0.41, 0.074), (0.485, 0.058)], ls=0.9, mat="skin")
        d.plate(T, f"quad-{side}", "hull-lift", [(0.21, 0.068), (0.21, 0.105), (0.3, 0.1), (0.43, 0.078), (0.43, 0.05)], -0.038, 0.038, mat="skin")
        d.plate(T, f"stride-light-{side}", "cyan", [(0.22, -0.094), (0.22, -0.08), (0.4, -0.066), (0.4, -0.08)], -0.012, 0.012, mat="skin")
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.043), -0.05, 0.05)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.036, 0.032), (-0.036, 0.05), (-0.022, 0.063), (0.012, 0.063), (0.028, 0.046), (0.012, 0.032)], -0.03, 0.03)
        d.plate(K, f"calf-{side}", "hull", [(0.03, -0.08), (0.03, 0.05), (0.1, 0.058), (0.38, 0.042), (0.396, 0.03), (0.396, -0.036), (0.38, -0.048), (0.2, -0.081), (0.1, -0.081)], -0.055, 0.055)
        d.tube(K, f"ankle-{side}", "hull-deep", [(0.392, 0.043), (0.456, 0.041)], mat="cotton-clothing")
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.066), (-0.076, -0.02), (-0.05, 0.006), (0.05, 0.006), (0.138, -0.03), (0.138, -0.066)], -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", box(-0.078, -0.083, 0.138, -0.066), -0.053, 0.053)
        d.plate(Ft, f"heel-light-{side}", "cyan", box(-0.087, -0.062, -0.076, -0.024), -0.02, 0.02)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0.017), (-0.004, 0.047), (0.045, 0.045), (0.085, 0.032), (0.089, 0.017)], -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", box(-0.004, 0, 0.089, 0.017), -0.053, 0.053)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.031, 0.03), (-0.006, 0.058), (0.05, 0.06), (0.081, 0.04)])
        d.tube(A, f"sleeve-{side}", "hull", [(0.067, 0.056), (0.149, 0.052)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.149, 0.046), (0.33, 0.041), (0.352, 0.03)], mat="skin")
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.032), -0.036, 0.036)
        d.tube(Fa, f"forearm-{side}", "hull-deep", [(0.02, 0.038), (0.07, 0.044), (0.17, 0.041)])
        d.tube(Fa, f"wristband-{side}", "hull-lift", [(0.17, 0.043), (0.245, 0.036)], mat="nylon-clothing")
        d.tube(Fa, f"wristband-light-{side}", "cyan", [(0.2, 0.044), (0.224, 0.042)], mat="nylon-clothing")
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.245, 0.027), (0.274, 0.026)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.04), (-0.008, 0.036), (0.06, 0.04), (0.104, 0.03), (0.104, -0.034), (0.06, -0.042)], -0.019, 0.019)
        d.plate(H, f"thumb-{side}", "hull", [(0.008, 0.034), (0.03, 0.052), (0.11, 0.05), (0.11, 0.034), (0.06, 0.036)], *span(s, -0.036, -0.014))
        if FINGERS:
            d.slab(f"fingers-{side}", f"fingers-{side}", "hull", mw(s, [(-0.009, -0.036), (-0.009, 0.039), (0.05, 0.039), (0.064, 0.022), (0.064, -0.02), (0.05, -0.036)]), -0.024, 0.008)
        d.plate("head", f"comm-{side}", "magenta", F.sag("head", octa(-0.056, 0.745, 0.02)), *span(s, 0.076, 0.085))
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.108), (-0.045, 0.168), (0.05, 0.167)]), -0.104, 0.14)
    d.slab("pelvis", "run-belt", "hull-lift", sym([(0.05, 0.17), (0.09, 0.17)]), -0.118, 0.132)
    d.slab("pelvis", "buckle", "cyan", box(0.058, -0.03, 0.082, 0.03), -0.126, -0.118)
    d.slab("pelvis", "hem", "hull", sym([(0.09, 0.166), (0.186, 0.164)]), -0.114, 0.128)
    d.slab("torso", "waist", "hull", sym([(0.0, 0.16), (0.1, 0.15), (0.205, 0.164)]), -0.172, 0.08)
    d.slab("chest", "chest", "hull", sym([(0.012, 0.166), (0.11, 0.186), (0.24, 0.186), (0.284, 0.152), (0.306, 0.092)]), -0.166, 0.086)
    d.slab("chest", "sash", "cyan", [(0.03, -0.15), (0.055, -0.15), (0.275, 0.11), (0.275, 0.14), (0.25, 0.14), (0.03, -0.12)], -0.173, -0.166)
    d.slab("chest", "chevron", "magenta", [(0.24, -0.05), (0.205, 0), (0.24, 0.05), (0.262, 0.05), (0.227, 0), (0.262, -0.05)], -0.181, -0.173)
    d.slab("chest", "spine-light", "cyan", box(0.1, -0.018, 0.24, 0.018), 0.086, 0.093)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.06), (-0.03, 0.045), (0.1, 0.04), (0.1, -0.05)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.06, 0.628), (0.04, 0.628), (0.086, 0.668), (0.086, 0.77), (0.06, 0.83), (0.01, 0.869), (-0.08, 0.869), (-0.137, 0.835), (-0.137, 0.7)]), -0.046, 0.046)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", [(-0.052, 0.652), (0.032, 0.652), (0.07, 0.686), (0.07, 0.764), (0.048, 0.812), (0.004, 0.846), (-0.076, 0.846), (-0.12, 0.818), (-0.12, 0.71)]), *span(s, 0.046, 0.064), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", F.sag("head", [(-0.042, 0.682), (0.022, 0.682), (0.05, 0.708), (0.05, 0.756), (0.032, 0.792), (-0.004, 0.82), (-0.07, 0.82), (-0.1, 0.8), (-0.1, 0.722)]), *span(s, 0.064, 0.078), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.0, 0.715), (0.09, 0.705), (0.09, 0.765), (0.072, 0.795), (0.012, 0.795)]), -0.08, 0.08, mat="skin")
    d.plate("head", "brow-bar", "cyan", F.sag("head", [(0.02, 0.802), (0.071, 0.802), (0.062, 0.823), (0.032, 0.823)]), -0.082, 0.082, mat="nylon-clothing")
    d.plate("head", "crest", "cyan", F.sag("head", [(-0.1, 0.866), (0.0, 0.866), (-0.02, 0.877), (-0.1, 0.877)]), -0.007, 0.007)
    d.tube("upper-arm-l", "armband", "hull-lift", [(0.187, 0.056), (0.244, 0.056)], far=False)
    d.plate("upper-arm-l", "arm-display", "holo", box(0.153, -0.03, 0.28, 0.038, 0.012), 0.05, 0.061, role="body", far=False)
    d.plate("upper-arm-l", "arm-display-light", "cyan", box(0.25, -0.016, 0.264, 0.024), 0.061, 0.064, far=False)
    d.tube("chest", "companion", "holo", [(0.43, 0.01), (0.462, 0.03), (0.472, 0.03), (0.504, 0.01)], at=(0.075, 0.16), role="body", far=False)
    d.tube("chest", "companion-eye", "magenta", [(0.461, 0.032), (0.473, 0.032)], at=(0.075, 0.16), far=False)
    d.decide(
        essence=("A runner in a light stride suit: hip shells, raised quad plates and a cyan stride light behind each thigh on a dark under-suit, knee plates, calf shells, ankle cuffs, running shoes on magenta soles with a cyan heel light, shorts under a raised run belt with a cyan buckle, hem, waist and chest shells crossed by a cyan sash light under a magenta chevron, a cyan spine light, pauldrons, short sleeves, wristbands with a cyan band, hands with a thumb and a finger block, a streamlined three-tier helmet with a cyan visor, a cyan brow bar and a cyan crest, an arm display on the left upper arm and a companion shard hovering at the left shoulder.", "Eine Läuferin im leichten Schrittanzug: Hüftschalen, erhabene Quadrizepsplatten und ein cyanfarbenes Schrittlicht hinter jedem Oberschenkel auf dunklem Unteranzug, Knieplatten, Wadenschalen, Knöchelmanschetten, Laufschuhe auf magentafarbenen Sohlen mit cyanfarbenem Fersenlicht, kurze Hose unter erhabenem Laufgürtel mit cyanfarbener Schnalle, Saum-, Taillen- und Brustschale, gekreuzt von einem cyanfarbenen Schärpenlicht unter magentafarbenem Winkel, ein cyanfarbenes Rückenlicht, Schulterstücke, kurze Ärmel, Schweißbänder mit Cyanband, Hände mit Daumen und Fingerblock, ein stromlinienförmiger dreistufiger Helm mit cyanfarbenem Visier, cyanfarbenem Brauenbalken und cyanfarbenem Kamm, eine Armanzeige am linken Oberarm und ein Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the pauldrons, slim limbs; every joint is the measured pivot, so the whole run cycle and the stretches turn about the same points; straight edges, 45° chamfers, octagonal limbs.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schulterstücke, schlanke Glieder; jedes Gelenk ist der gemessene Drehpunkt, sodass der ganze Laufzyklus und die Dehnungen um dieselben Punkte drehen; gerade Kanten, 45°-Fasen, achteckige Glieder."),
        simplified=("Shirt and shorts are suit plates, bare skin is the dark under-suit with raised plates, the headband is the brow bar, the armband with its pouch is an arm display, the fingers are one block, hair and face are the helmet.", "Shirt und Hose sind Anzugplatten, nackte Haut ist der dunkle Unteranzug mit erhabenen Platten, das Stirnband ist der Brauenbalken, das Armband mit Tasche ist eine Armanzeige, die Finger sind ein Block, Haar und Gesicht sind der Helm."),
        omitted=("Face, ears, hair, single fingers, collar, sock ribs, laces.", "Gesicht, Ohren, Haar, einzelne Finger, Kragen, Sockenrippen, Schnürsenkel."))


def scale100():
    d = F.at(100)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"hip-{side}", "hull", [(-0.03, 0.09), (0.02, 0.107), (0.16, 0.1), (0.175, 0.09)], ls=0.9)
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.175, 0.094), (0.41, 0.076), (0.485, 0.06)], ls=0.9, mat="skin")
        d.plate(T, f"stride-light-{side}", "cyan", [(0.22, -0.102), (0.22, -0.078), (0.4, -0.064), (0.4, -0.088)], -0.014, 0.014, mat="skin")
        d.plate(K, f"calf-{side}", "hull", [(-0.032, -0.07), (-0.032, 0.042), (-0.008, 0.064), (0.1, 0.06), (0.4, 0.042), (0.456, 0.042), (0.456, -0.042), (0.38, -0.05), (0.2, -0.081), (0.1, -0.081)], -0.056, 0.056)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, -0.02), (-0.05, 0.006), (0.05, 0.006), (0.138, -0.03), (0.138, -0.083)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0), (-0.004, 0.047), (0.048, 0.047), (0.089, 0.022), (0.089, 0)], -0.052, 0.052)
        d.tube(A, f"shoulder-{side}", "hull", [(-0.031, 0.036), (-0.008, 0.06), (0.12, 0.057), (0.149, 0.05)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.149, 0.046), (0.352, 0.04)], mat="skin")
        d.tube(Fa, f"forearm-{side}", "hull-deep", [(-0.02, 0.036), (0.06, 0.044), (0.17, 0.041)])
        d.tube(Fa, f"wristband-{side}", "hull-lift", [(0.17, 0.045), (0.274, 0.036)], mat="nylon-clothing")
        d.tube(Fa, f"wristband-light-{side}", "cyan", [(0.195, 0.047), (0.225, 0.045)], mat="nylon-clothing")
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.04), (-0.008, 0.04), (0.1, 0.042), (0.156, 0.014), (0.156, -0.02), (0.1, -0.042)], -0.02, 0.02)
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.112), (-0.045, 0.168), (0.05, 0.167)]), -0.104, 0.14)
    d.slab("pelvis", "run-belt", "hull-lift", sym([(0.05, 0.17), (0.11, 0.17)]), -0.118, 0.134)
    d.slab("pelvis", "hem", "hull", sym([(0.11, 0.166), (0.186, 0.164)]), -0.114, 0.128)
    d.slab("torso", "waist", "hull", sym([(0.0, 0.16), (0.1, 0.152), (0.205, 0.164)]), -0.172, 0.08)
    d.slab("chest", "chest", "hull", sym([(0.0, 0.166), (0.11, 0.186), (0.24, 0.186), (0.284, 0.152), (0.306, 0.092)]), -0.168, 0.087)
    d.slab("chest", "sash", "cyan", [(0.03, -0.15), (0.066, -0.15), (0.275, 0.098), (0.275, 0.14), (0.24, 0.14), (0.03, -0.108)], -0.182, -0.168)
    d.slab("chest", "chevron", "magenta", [(0.25, -0.062), (0.2, 0), (0.25, 0.062), (0.284, 0.062), (0.234, 0), (0.284, -0.062)], -0.194, -0.182)
    d.slab("chest", "spine-light", "cyan", box(0.08, -0.018, 0.25, 0.018), 0.087, 0.098)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.06), (-0.03, 0.045), (0.1, 0.04), (0.1, -0.05)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.06, 0.628), (0.04, 0.628), (0.086, 0.668), (0.086, 0.77), (0.06, 0.83), (0.01, 0.869), (-0.08, 0.869), (-0.137, 0.835), (-0.137, 0.7)]), -0.05, 0.05)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", [(-0.05, 0.66), (0.03, 0.66), (0.064, 0.692), (0.064, 0.764), (0.044, 0.808), (0.002, 0.84), (-0.074, 0.84), (-0.114, 0.814), (-0.114, 0.712)]), *span(s, 0.05, 0.078), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.0, 0.713), (0.091, 0.703), (0.091, 0.767), (0.072, 0.799), (0.012, 0.799)]), -0.082, 0.082, mat="skin")
    d.plate("head", "brow-bar", "cyan", F.sag("head", [(0.014, 0.804), (0.071, 0.804), (0.059, 0.83), (0.026, 0.83)]), -0.084, 0.084, mat="nylon-clothing")
    d.tube("upper-arm-l", "armband", "hull-lift", [(0.16, 0.06), (0.27, 0.06)], far=False)
    d.tube("chest", "companion", "holo", [(0.425, 0.012), (0.462, 0.034), (0.472, 0.034), (0.509, 0.012)], at=(0.075, 0.165), role="body", far=False)
    d.decide(
        essence=("Panel level: a runner in a stride suit of one shell per body part: hip shells, dark thighs with a cyan stride light, calf shells, shoes with toe caps, shorts under a raised run belt, hem, waist and chest shells with the cyan sash light under the magenta chevron and a cyan spine light, shoulder shells, dark arms, wristbands with a cyan band, wedge hands, a two-tier helmet with a cyan visor under the brow bar, the arm module and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Läuferin im Schrittanzug mit einer Schale je Körperteil: Hüftschalen, dunkle Oberschenkel mit cyanfarbenem Schrittlicht, Wadenschalen, Schuhe mit Zehenkappen, Hose unter erhabenem Laufgürtel, Saum-, Taillen- und Brustschale mit dem cyanfarbenen Schärpenlicht unter dem magentafarbenen Winkel und cyanfarbenem Rückenlicht, Schulterschalen, dunkle Arme, Schweißbänder mit Cyanband, Keilhände, ein zweistufiger Helm mit cyanfarbenem Visier unter dem Brauenbalken, das Armmodul und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the shoulders; no plate under 0.06 m, light strips of 0.025 m and more, chamfers of 0.02 m and more.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schultern; keine Platte unter 0,06 m, Lichtstreifen ab 0,025 m, Fasen ab 0,02 m."),
        simplified=("Knee plate, calf shell and ankle cuff are one shell, pauldron and sleeve are one shell, the hand with its fingers is one wedge, the arm display is a plain module.", "Knieplatte, Wadenschale und Knöchelmanschette sind eine Schale, Schulterstück und Ärmel sind eine Schale, die Hand mit ihren Fingern ist ein Keil, die Armanzeige ist ein glattes Modul."),
        omitted=("Fingers and thumb, magenta soles and comm nodes, heel lights, buckle, quad plates, hinge pins, crest, the third helmet tier, the eye of the shard.", "Finger und Daumen, magentafarbene Sohlen und Funkknoten, Fersenlichter, Schnalle, Quadrizepsplatten, Gelenkbolzen, Kamm, die dritte Helmstufe, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.102), (0.16, 0.1), (0.485, 0.064)], ls=0.9)
        d.plate(K, f"calf-{side}", "hull-deep", [(-0.032, -0.07), (-0.032, 0.062), (0.456, 0.044), (0.456, -0.044), (0.2, -0.081), (0.1, -0.081)], -0.058, 0.058)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, 0.004), (0.05, 0.004), (0.138, -0.036), (0.138, -0.083)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0), (-0.004, 0.047), (0.049, 0.047), (0.089, 0.007), (0.089, 0)], -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.031, 0.06), (0.12, 0.057), (0.352, 0.044)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.044), (0.274, 0.04)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.042), (-0.008, 0.042), (0.156, 0.03), (0.156, -0.03)], -0.025, 0.025)
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.128), (-0.078, 0.168), (0.135, 0.166)]), -0.104, 0.138)
    d.slab("chest", "trunk", "hull", sym([(-0.243, 0.162), (0.0, 0.166), (0.12, 0.186), (0.24, 0.186), (0.306, 0.12)]), -0.176, 0.09)
    d.slab("chest", "sash", "cyan", [(-0.03, -0.15), (0.04, -0.15), (0.275, 0.07), (0.275, 0.14), (0.205, 0.14), (-0.03, -0.08)], -0.186, -0.176)
    d.slab("chest", "chest-node", "magenta", octa(0.236, -0.085, 0.032), -0.206, -0.176)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.07), (-0.03, 0.05), (0.1, 0.045), (0.1, -0.06)], -0.06, 0.06)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.06, 0.628), (0.04, 0.628), (0.086, 0.674), (0.086, 0.825), (0.042, 0.869), (-0.09, 0.869), (-0.137, 0.822), (-0.137, 0.7)]), -0.08, 0.08)
    d.plate("head", "visor", "cyan", F.sag("head", box(0.0, 0.712, 0.093, 0.768)), -0.086, 0.086, mat="skin")
    d.tube("chest", "companion", "holo", [(0.42, 0.015), (0.465, 0.04), (0.51, 0.015)], at=(0.075, 0.17), role="body", far=False)
    d.decide(
        essence=("Module level: a runner of one module per rigid group: thigh, calf, shoe and toe modules, a pelvis module, one trunk wedge crossed by the cyan sash band with a magenta chest node, arm, forearm and hand modules, a neck, a helmet with a cyan visor band and the companion shard hovering at the shoulder.", "Modulstufe: eine Läuferin aus einem Modul je starrer Gruppe: Oberschenkel-, Waden-, Schuh- und Zehenmodule, ein Beckenmodul, ein Rumpfkeil, gekreuzt vom cyanfarbenen Schärpenband mit magentafarbenem Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Hals, ein Helm mit cyanfarbenem Visierband und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the shoulders; chamfers of 0.04 m, the sash 0.05 m wide, the node 0.064 m, the shard 0.08 m; two navy steps and the lit helmet.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schultern; Fasen von 0,04 m, die Schärpe 0,05 m breit, der Knoten 0,064 m, der Splitter 0,08 m; zwei Marinestufen und der belichtete Helm."),
        simplified=("Hip shell and thigh are one module, waist and chest are one wedge on the chest bone, the toe cap stays a module of its own so the push-off still bends, the helmet is one plate, the chevron is a node beside the sash.", "Hüftschale und Oberschenkel sind ein Modul, Taille und Brust sind ein Keil am Brustknochen, die Zehenkappe bleibt ein eigenes Modul, damit der Abdruck weiterhin knickt, der Helm ist eine Platte, der Winkel ist ein Knoten neben der Schärpe."),
        omitted=("Brow bar, arm module, run belt, stride, spine and wristband lights, helmet tiers, hem, everything the panel level already left out.", "Brauenbalken, Armmodul, Laufgürtel, Schritt-, Rücken- und Schweißbandlichter, Helmstufen, Saum, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.102), (0.485, 0.07)], ls=0.9)
        d.tube(K, f"calf-{side}", "hull-deep", [(-0.032, 0.07), (0.456, 0.0625)], ls=0.9)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, 0.004), (0.05, 0.004), (0.138, -0.036), (0.138, -0.083)], -0.056, 0.056)
        d.plate(To, f"toe-{side}", "hull-deep", box(-0.004, 0, 0.089, 0.047), -0.056, 0.056)
        d.tube(A, f"arm-{side}", "hull", [(-0.028, 0.059), (0.326, 0.044)], ls=0.84)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.4, 0.0625)], ls=0.7)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.118, -0.168, 0.135, 0.168), -0.104, 0.138)
    d.slab("chest", "trunk", "hull", sym([(-0.243, 0.148), (0.21, 0.186), (0.34, 0.096)]), -0.181, 0.092)
    d.plate("head", "helmet", "hull", F.sag("head", box(-0.137, 0.628, 0.086, 0.869, 0.07)), -0.08, 0.08)
    d.plate("head", "visor", "cyan", F.sag("head", box(-0.018, 0.692, 0.093, 0.798)), -0.088, 0.088, mat="skin")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a V trunk wedge on a dark pelvis block, two striding leg plates over dark calves and shoes, and swinging arm plates.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem V-Rumpfkeil auf dunklem Beckenblock, zwei schreitende Beinplatten über dunklen Waden und Schuhen sowie schwingende Armplatten."),
        proportions=("Stature 1.83 m from sole to helmet, 0.44 m over the shoulders; limb plates of 0.125 m, the visor band 0.106 m high, one chamfer of 0.07 m on the helmet.", "1,83 m von der Sohle bis zum Helm, 0,44 m über die Schultern; Gliedplatten von 0,125 m, das Visierband 0,106 m hoch, eine Fase von 0,07 m am Helm."),
        simplified=("Waist, chest and neck are one wedge, each hand is part of its forearm plate, the toe cap is a plain block so the push-off still bends, far limbs are as light as near ones.", "Taille, Brust und Hals sind ein Keil, jede Hand gehört zur Unterarmplatte, die Zehenkappe ist ein schlichter Block, damit der Abdruck weiterhin knickt, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, sash, every strip under 0.125 m, seams.", "Magenta, Begleitsplitter, Schärpe, jeder Streifen unter 0,125 m, Fugen."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings, so every phase of the run reads right in every view.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen, sodass jede Phase des Laufs in jeder Ansicht stimmt."))
