"""🦯️ The elderly person with a cane, handcrafted futuristic at every scale: a stooped figure in a plated tweed-jacket suit with pocket plates, a peaked helmet (the flat cap) over a cyan visor (the glasses), leaning on a light staff with a lit segment and a magenta tip, with a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym
from finger_plates import knuckles

F = Fig("👤️humans/elderly-with-cane", {"hull-deep": "tweed", "hull": "tweed", "hull-lift": "tweed", "visor": "spectacle-frame", "holo": "tweed", "cyan": "cotton-flannel", "magenta": "wool-knit", "glow": "cotton-flannel"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "wool-trouser", "shank": "wool-trouser", "foot": "leather-shoe", "toe": "leather-shoe", "hand": "skin"}.items()}, "head": "cap-tweed", "neck": "skin", "pelvis": "wool-trouser", "cane": "ash-wood"})
SIDES = (("l", 1), ("r", -1))
HELMET = [(-0.088, -0.06), (-0.088, 0.05), (-0.04, 0.096), (0.1, 0.1), (0.135, 0.07), (0.151, 0.02), (0.151, -0.06), (0.12, -0.11), (0.06, -0.137), (0.02, -0.1), (-0.04, -0.1)]


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    for side, _ in SIDES:
        knuckles(d,side,(("thumb-metacarpal",0.041,0.011,0.009),("thumb-proximal",0.03,0.01,0.008),("thumb-distal",0.024,0.008,0.006),
            ("index-proximal",0.039,0.009,0.008),("index-middle",0.022,0.008,0.007),("index-distal",0.017,0.006,0.005),
            ("middle-proximal",0.043,0.01,0.008),("middle-middle",0.025,0.008,0.007),("middle-distal",0.018,0.007,0.006),
            ("ring-proximal",0.04,0.009,0.007),("ring-middle",0.024,0.007,0.006),("ring-distal",0.017,0.006,0.005),
            ("little-proximal",0.031,0.007,0.006),("little-middle",0.017,0.006,0.005),("little-distal",0.015,0.005,0.004),))
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.09), (0.3, 0.08), (0.43, 0.062)], ls=0.95)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.044), -0.05, 0.05)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.04, 0.03), (-0.04, 0.058), (-0.02, 0.076), (0.03, 0.074), (0.046, 0.052), (0.03, 0.03)], -0.036, 0.036)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.075), (0.03, 0.07), (0.3, 0.056), (0.4, 0.045), (0.4, -0.047), (0.3, -0.06), (0.12, -0.077)], -0.06, 0.06)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.1, 0.066), (0.1, 0.079), (0.28, 0.07), (0.28, 0.057)], -0.012, 0.012)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.07, 0.0), (0.158, 0.0), (0.158, 0.03), (0.09, 0.1), (-0.04, 0.105), (-0.07, 0.08)]), -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(-0.07, -0.014, 0.158, 0.0)), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.008, 0.012), (-0.008, 0.054), (0.03, 0.054), (0.06, 0.035), (0.062, 0.012)], -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", box(-0.008, 0, 0.062, 0.012), -0.052, 0.052)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.048, 0.034), (-0.02, 0.064), (0.045, 0.064), (0.075, 0.044)])
        d.tube(A, f"arm-{side}", "hull", [(0.06, 0.058), (0.3, 0.05), (0.33, 0.036)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.036), -0.04, 0.04)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.015, 0.042), (0.07, 0.05), (0.2, 0.044)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.2, 0.046), (0.228, 0.044)])
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.228, 0.03), (0.25, 0.028)], mat="skin")
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.04), (-0.012, 0.04), (0.06, 0.043), (0.096, 0.036), (0.096, -0.034), (0.06, -0.042)], -0.019, 0.019)
        d.slab("torso", f"pocket-{side}", "hull-lift", mw(s, box(0.008, 0.05, 0.063, 0.176, 0.008)), -0.228, -0.215)
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.07, -0.05), (-0.07, 0.04), (-0.03, 0.08), (0.09, 0.084), (0.118, 0.06), (0.132, 0.018), (0.132, -0.05), (0.106, -0.09), (0.06, -0.112), (0.02, -0.084), (-0.03, -0.084)], *span(s, 0.046, 0.066), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", [(-0.046, -0.036), (-0.046, 0.03), (-0.016, 0.06), (0.074, 0.064), (0.096, 0.046), (0.108, 0.014), (0.108, -0.036), (0.088, -0.066), (0.03, -0.066)], *span(s, 0.066, 0.086), far=False)
        d.plate("head", f"comm-{side}", "magenta", octa(-0.02, 0.02, 0.018), *span(s, 0.076, 0.084), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.12, 0.12), (-0.05, 0.171), (0.1, 0.168)]), -0.13, 0.108)
    d.slab("torso", "skirt", "hull", sym([(-0.196, 0.186), (-0.05, 0.189), (0.06, 0.18), (0.17, 0.186)]), -0.215, 0.07)
    d.slab("torso", "waist-seam", "cyan", box(0.17, -0.178, 0.183, 0.178), -0.207, 0.074)
    d.slab("chest", "chest", "hull", sym([(0.02, 0.19), (0.15, 0.204), (0.25, 0.2), (0.3, 0.16), (0.331, 0.09)]), -0.205, 0.088)
    d.slab("chest", "breast", "hull-lift", sym([(0.06, 0.1), (0.16, 0.13), (0.26, 0.12), (0.295, 0.06)]), -0.22, -0.205)
    d.slab("chest", "chevron", "magenta", [(0.19, -0.055), (0.15, 0), (0.19, 0.055), (0.214, 0.055), (0.174, 0), (0.214, -0.055)], -0.227, -0.22)
    d.slab("chest", "spine-light", "cyan", box(0.08, -0.018, 0.24, 0.018), 0.088, 0.094)
    d.plate("neck", "neck", "hull-deep", [(-0.035, -0.07), (-0.035, 0.055), (0.125, 0.05), (0.125, -0.06)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.046, 0.046)
    d.plate("head", "peak", "hull", box(0.054, -0.162, 0.075, -0.1, (0.008, 0, 0, 0)), -0.075, 0.075)
    d.plate("head", "visor", "cyan", [(-0.006, -0.106), (-0.006, -0.05), (0.04, -0.04), (0.05, -0.106)], -0.078, 0.078)
    d.plate("cane", "cane-handle", "hull-lift", box(-0.017, -0.104, 0.021, 0.037, 0.008), -0.015, 0.015)
    d.tube("cane", "cane-shaft", "hull", [(0.021, 0.0125), (0.3, 0.0125)])
    d.tube("cane", "cane-light", "cyan", [(0.3, 0.015), (0.42, 0.015)])
    d.tube("cane", "cane-lower", "hull", [(0.42, 0.0125), (0.73, 0.0125)])
    d.tube("cane", "cane-tip", "magenta", [(0.73, 0.016), (0.772, 0.014)], mat="rubber")
    d.tube("chest", "companion", "holo", [(0.4, 0.01), (0.432, 0.03), (0.442, 0.03), (0.474, 0.01)], at=(0.1, 0.19), role="body", far=False)
    d.tube("chest", "companion-eye", "magenta", [(0.431, 0.032), (0.443, 0.032)], at=(0.1, 0.19), far=False)
    d.decide(
        essence=("A stooped elder in a plated jacket suit: thigh shells, knee plates, greaves with a cyan shin light, shoes on magenta soles, a jacket skirt with raised pocket plates under a glowing waist seam, a bowed chest shell with breast plate, magenta chevron and cyan spine light, pauldrons, gauntlets with a cyan cuff light, hands of palm, thumb and finger block, a three-tier helmet with a forward peak for the flat cap and a cyan visor for the glasses, a light staff with a handle plate, a lit cyan segment and a magenta tip in the right hand, and a companion shard hovering at the left shoulder.", "Eine gebeugte ältere Person im Platten-Sakkoanzug: Oberschenkelschalen, Knieplatten, Beinschienen mit cyanfarbenem Schienbeinlicht, Schuhe auf magentafarbenen Sohlen, ein Sakkoschoß mit erhabenen Taschenplatten unter leuchtender Taillenfuge, eine gebeugte Brustschale mit Brustplatte, magentafarbenem Winkel und cyanfarbenem Rückenlicht, Schulterstücke, Stulpen mit cyanfarbenem Manschettenlicht, Hände aus Handfläche, Daumen und Fingerblock, ein dreistufiger Helm mit vorspringendem Schirm für die Schiebermütze und cyanfarbenem Visier für die Brille, ein Lichtstab mit Griffplatte, leuchtendem Cyansegment und magentafarbener Spitze in der rechten Hand und ein Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stooped height 1.62 m, 0.49 m over the pauldrons, the staff 0.77 m; hip, knee, ankle, shoulder, elbow, wrist and the cane bone are the measured ones, so the cane gait moves on the same pivots; straight edges, 45° chamfers, octagonal limbs.", "Gebeugte Höhe 1,62 m, 0,49 m über die Schulterstücke, der Stab 0,77 m; Hüfte, Knie, Knöchel, Schulter, Ellbogen, Handgelenk und der Stockknochen sind die gemessenen, sodass der Stockgang um dieselben Punkte bewegt; gerade Kanten, 45°-Fasen, achteckige Glieder."),
        simplified=("Tweed jacket, waistcoat and shirt are suit plates, the flat cap is the peaked helmet, the glasses are the visor, the cane is a light staff of 0.025 m, the curled fingers are one rigid plate on the hand.", "Tweedsakko, Weste und Hemd sind Anzugplatten, die Schiebermütze ist der Schirmhelm, die Brille ist das Visier, der Stock ist ein Lichtstab von 0,025 m, die gekrümmten Finger sind eine starre Platte an der Hand."),
        omitted=("Face, ears, hair, finger joints, lapels, buttons, collar, socks, folds.", "Gesicht, Ohren, Haar, Fingergelenke, Revers, Knöpfe, Kragen, Socken, Falten."))


def scale100():
    d = F.at(100)
    for side, _ in SIDES:
        knuckles(d,side,(("thumb-metacarpal",0.0402,0.0119,0.009),("thumb-proximal",0.0294,0.0108,0.008),("thumb-distal",0.0235,0.0086,0.006),
            ("index-proximal",0.0382,0.0097,0.008),("index-middle",0.0216,0.0086,0.007),("index-distal",0.0167,0.0065,0.005),
            ("middle-proximal",0.0421,0.0108,0.008),("middle-middle",0.0245,0.0086,0.007),("middle-distal",0.0176,0.0076,0.006),
            ("ring-proximal",0.0392,0.0097,0.007),("ring-middle",0.0235,0.0076,0.006),("ring-distal",0.0167,0.0065,0.005),))
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.09), (0.3, 0.082), (0.43, 0.064)], ls=0.95)
        d.plate(K, f"shank-{side}", "hull", [(-0.04, -0.06), (-0.04, 0.052), (-0.014, 0.076), (0.04, 0.074), (0.3, 0.058), (0.4, 0.047), (0.4, -0.049), (0.3, -0.062), (0.12, -0.077)], -0.061, 0.061)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.1, 0.068), (0.1, 0.088), (0.28, 0.078), (0.28, 0.058)], -0.014, 0.014)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.07, -0.014), (0.158, -0.014), (0.158, 0.03), (0.09, 0.1), (-0.04, 0.105), (-0.07, 0.08)]), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.008, 0), (-0.008, 0.054), (0.03, 0.054), (0.062, 0.03), (0.062, 0)], -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.048, 0.036), (-0.02, 0.064), (0.045, 0.064), (0.085, 0.056), (0.33, 0.046)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.04), (0.07, 0.05), (0.21, 0.044)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.21, 0.048), (0.24, 0.046)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.042), (-0.012, 0.042), (0.075, 0.042), (0.105, 0.02), (0.105, -0.02), (0.075, -0.042)], -0.024, 0.024)
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.066, -0.046), (-0.066, 0.038), (-0.028, 0.074), (0.086, 0.078), (0.112, 0.056), (0.126, 0.016), (0.126, -0.046), (0.1, -0.084), (0.06, -0.104), (0.02, -0.08), (-0.028, -0.08)], *span(s, 0.048, 0.086), far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.12, 0.12), (-0.05, 0.171), (0.1, 0.168)]), -0.13, 0.108)
    d.slab("torso", "skirt", "hull", sym([(-0.196, 0.186), (-0.05, 0.189), (0.06, 0.18), (0.158, 0.186)]), -0.222, 0.07)
    d.slab("torso", "waist-seam", "cyan", box(0.158, -0.178, 0.183, 0.178), -0.21, 0.074)
    d.slab("chest", "chest", "hull", sym([(0.02, 0.19), (0.15, 0.204), (0.25, 0.2), (0.3, 0.16), (0.331, 0.09)]), -0.22, 0.088)
    d.slab("chest", "chevron", "magenta", [(0.195, -0.065), (0.145, 0), (0.195, 0.065), (0.229, 0.065), (0.179, 0), (0.229, -0.065)], -0.234, -0.22)
    d.slab("chest", "spine-light", "cyan", box(0.07, -0.018, 0.25, 0.018), 0.088, 0.099)
    d.plate("neck", "neck", "hull-deep", [(-0.035, -0.07), (-0.035, 0.055), (0.125, 0.05), (0.125, -0.06)], -0.055, 0.055)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.048, 0.048)
    d.plate("head", "peak", "hull", box(0.05, -0.162, 0.075, -0.1), -0.075, 0.075)
    d.plate("head", "visor", "cyan", [(-0.01, -0.107), (-0.01, -0.05), (0.04, -0.04), (0.05, -0.107)], -0.08, 0.08)
    d.plate("cane", "cane-handle", "hull-lift", box(-0.02, -0.104, 0.024, 0.037), -0.016, 0.016)
    d.tube("cane", "cane-shaft", "hull", [(0.024, 0.0125), (0.3, 0.0125)])
    d.tube("cane", "cane-light", "cyan", [(0.3, 0.016), (0.42, 0.016)])
    d.tube("cane", "cane-lower", "hull", [(0.42, 0.0125), (0.772, 0.0125)])
    d.tube("chest", "companion", "holo", [(0.395, 0.012), (0.432, 0.034), (0.442, 0.034), (0.479, 0.012)], at=(0.1, 0.19), role="body", far=False)
    d.decide(
        essence=("Panel level: a stooped elder in a plated jacket suit of one shell per body part: thigh shells, greaves with a shin light, shoes with toe caps, a jacket skirt under a cyan waist seam, a bowed chest shell with the magenta chevron and a cyan spine light, arm shells, gauntlets with a cuff light, wedge hands, a two-tier helmet with peak and cyan visor, the light staff with handle and lit segment, and the companion shard hovering at the left shoulder.", "Paneelstufe: eine gebeugte ältere Person im Platten-Sakkoanzug mit einer Schale je Körperteil: Oberschenkelschalen, Beinschienen mit Schienbeinlicht, Schuhe mit Zehenkappen, ein Sakkoschoß unter cyanfarbener Taillenfuge, eine gebeugte Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Armschalen, Stulpen mit Manschettenlicht, Keilhände, ein zweistufiger Helm mit Schirm und cyanfarbenem Visier, der Lichtstab mit Griff und leuchtendem Segment und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stooped height 1.62 m, 0.49 m over the shoulders, the staff 0.77 m long and 0.025 m thick; no plate under 0.06 m, light strips of 0.025 m and more.", "Gebeugte Höhe 1,62 m, 0,49 m über die Schultern, der Stab 0,77 m lang und 0,025 m dick; keine Platte unter 0,06 m, Lichtstreifen ab 0,025 m."),
        simplified=("Knee plate and greave are one shell, shoe and sole are one plate, pauldron and arm are one shell, the breast plate is part of the chest shell, the hand with fingers and thumb is one wedge.", "Knieplatte und Beinschiene sind eine Schale, Schuh und Sohle sind eine Platte, Schulterstück und Arm sind eine Schale, die Brustplatte gehört zur Brustschale, die Hand mit Fingern und Daumen ist ein Keil."),
        omitted=("Fingers, magenta soles, staff tip and comm nodes, pocket plates, hinge pins, the third helmet tier, the eye of the shard.", "Finger, magentafarbene Sohlen, Stabspitze und Funkknoten, Taschenplatten, Gelenkbolzen, die dritte Helmstufe, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    for side, _ in SIDES:
        knuckles(d,side,(("thumb-metacarpal",0.044,0.013,0.011),("thumb-proximal",0.039,0.011,0.008),
            ("middle-proximal",0.052,0.019,0.012),("middle-middle",0.035,0.015,0.009),))
    for side, s in SIDES:
        T, K, Ft, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.09), (0.43, 0.066)], ls=0.95)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.04, -0.07), (-0.04, 0.074), (0.4, 0.049), (0.4, -0.051), (0.12, -0.077)], -0.062, 0.062)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.07, -0.014), (0.22, -0.014), (0.22, 0.03), (0.09, 0.105), (-0.07, 0.105)]), -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.048, 0.064), (0.085, 0.06), (0.33, 0.048)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.046), (0.25, 0.042)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.044), (-0.012, 0.044), (0.105, 0.036), (0.105, -0.036)], -0.03, 0.03)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.12, 0.131), (-0.08, 0.171), (0.1, 0.168)]), -0.13, 0.108)
    d.slab("torso", "skirt", "hull", sym([(-0.196, 0.186), (0.13, 0.186)]), -0.222, 0.07)
    d.slab("torso", "belt", "cyan", box(0.13, -0.18, 0.183, 0.18), -0.212, 0.076)
    d.slab("chest", "chest", "hull", sym([(0.02, 0.19), (0.2, 0.204), (0.331, 0.1)]), -0.222, 0.088)
    d.slab("chest", "chest-node", "magenta", octa(0.18, 0, 0.032), -0.246, -0.222)
    d.plate("neck", "neck", "hull-deep", [(-0.035, -0.075), (-0.035, 0.06), (0.125, 0.055), (0.125, -0.065)], -0.062, 0.062)
    d.plate("head", "helmet", "hull-lift", [(-0.088, -0.06), (-0.088, 0.05), (-0.04, 0.098), (0.105, 0.1), (0.151, 0.054), (0.151, -0.06), (0.12, -0.11), (0.075, -0.162), (0.05, -0.162), (0.05, -0.1), (-0.04, -0.1)], -0.086, 0.086)
    d.plate("head", "visor", "cyan", box(-0.008, -0.108, 0.048, -0.045), -0.09, 0.09)
    d.tube("cane", "cane", "hull", [(-0.017, 0.025), (0.772, 0.025)])
    d.tube("chest", "companion", "holo", [(0.39, 0.015), (0.435, 0.04), (0.48, 0.015)], at=(0.1, 0.19), role="body", far=False)
    d.decide(
        essence=("Module level: a stooped elder of one module per rigid group: thigh, shank and shoe modules, a pelvis module, a jacket skirt and a bowed chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and hand modules, a neck, a peaked helmet with a cyan visor band, a staff strut and the companion shard hovering at the shoulder.", "Modulstufe: eine gebeugte ältere Person aus einem Modul je starrer Gruppe: Oberschenkel-, Unterschenkel- und Schuhmodule, ein Beckenmodul, ein Sakkoschoß und ein gebeugter Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Hals, ein Schirmhelm mit cyanfarbenem Visierband, eine Stabstrebe und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Stooped height 1.62 m, 0.49 m over the shoulders, the staff widened to 0.05 m; chamfers of 0.04 m, light bands of 0.05 m, the node 0.064 m, the shard 0.08 m.", "Gebeugte Höhe 1,62 m, 0,49 m über die Schultern, der Stab auf 0,05 m verbreitert; Fasen von 0,04 m, Lichtbänder von 0,05 m, der Knoten 0,064 m, der Splitter 0,08 m."),
        simplified=("Shoe and toe cap are one plate, helmet and peak are one plate, the staff is one strut, the chevron is a node.", "Schuh und Zehenkappe sind eine Platte, Helm und Schirm sind eine Platte, der Stab ist eine Strebe, der Winkel ist ein Knoten."),
        omitted=("Shin, spine and cuff lights, the lit staff segment, staff handle, helmet tiers, everything the panel level already left out.", "Schienbein-, Rücken- und Manschettenlichter, das leuchtende Stabsegment, Stabgriff, Helmstufen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.088), (0.43, 0.068)], ls=0.95)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.04, 0.07), (0.4, 0.0625)], ls=0.9)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(-0.07, -0.014), (0.22, -0.014), (0.22, 0.03), (0.09, 0.105), (-0.07, 0.105)]), -0.054, 0.054)
        d.tube(A, f"arm-{side}", "hull", [(-0.048, 0.0625), (0.33, 0.0625)], ls=0.95)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.348, 0.053)], ls=0.75)
    d.slab("torso", "skirt", "hull-deep", box(-0.27, -0.172, 0.1, 0.172), -0.2, 0.033)
    d.slab("chest", "trunk", "hull", sym([(-0.06, 0.17), (0.2, 0.204), (0.34, 0.1)]), -0.222, 0.088)
    d.plate("head", "helmet", "hull", [(-0.088, -0.1), (-0.088, 0.03), (-0.018, 0.1), (0.081, 0.1), (0.151, 0.03), (0.151, -0.06), (0.075, -0.162), (0.03, -0.162), (0.03, -0.1)], -0.086, 0.086)
    d.plate("head", "visor", "cyan", box(-0.07, -0.108, 0.03, -0.01), -0.09, 0.09)
    d.tube("cane", "cane", "hull-deep", [(-0.017, 0.03), (0.772, 0.03)])
    d.decide(
        essence=("Glyph level: a peaked helmet octagon with a cyan visor band over a bowed trunk wedge on a dark skirt block, two leg plates over dark shanks and shoes, arm plates and the staff strut.", "Glyphenstufe: ein Schirmhelm-Achteck mit cyanfarbenem Visierband über einem gebeugten Rumpfkeil auf dunklem Schoßblock, zwei Beinplatten über dunklen Unterschenkeln und Schuhen, Armplatten und die Stabstrebe."),
        proportions=("Stooped height 1.62 m, 0.49 m over the shoulders; limb plates of 0.125 m, the staff widened to 0.06 m, the visor band 0.1 m high.", "Gebeugte Höhe 1,62 m, 0,49 m über die Schultern; Gliedplatten von 0,125 m, der Stab auf 0,06 m verbreitert, das Visierband 0,1 m hoch."),
        simplified=("Pelvis and jacket skirt are one block on the waist bone, chest and neck are one wedge, each hand is part of its forearm plate, shoe and toe are one plate, far limbs are as light as near ones.", "Becken und Sakkoschoß sind ein Block am Taillenknochen, Brust und Hals sind ein Keil, jede Hand gehört zur Unterarmplatte, Schuh und Zehe sind eine Platte, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, every light under 0.125 m.", "Magenta, Begleitsplitter, Gürtel, jedes Licht unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the staff hangs on the cane bone.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; der Stab hängt am Stockknochen."))
