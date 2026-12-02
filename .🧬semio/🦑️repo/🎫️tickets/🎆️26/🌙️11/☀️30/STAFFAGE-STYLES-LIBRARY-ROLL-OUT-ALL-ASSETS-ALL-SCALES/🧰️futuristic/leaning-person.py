"""🧱️ The leaning person, handcrafted futuristic at every scale: a figure in a plated hoodie suit with a pouch plate, two cyan drawstring lights and a folded hood module on the back, a helmet with a raised cuff band (the beanie) over a cyan visor, leaning against a wall panel with cyan seams, with a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym
from finger_plates import knuckles

F = Fig("👤️humans/leaning-person", {"hull-deep": "cotton-clothing", "hull": "cotton-clothing", "hull-lift": "cotton-clothing", "visor": "skin", "holo": "cotton-clothing", "cyan": "cotton-clothing", "magenta": "cotton-clothing", "glow": "cotton-clothing"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"foot": "leather-shoe", "toe": "leather-shoe", "hand": "skin"}.items()}, "head": "wool-hat", "neck": "skin", "wall": [m["id"] for m in __import__("json").loads((Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/leaning-person/🔣️.json").read_text(encoding="utf-8"))["asset"]["materials"] if "mason" in m["id"] or "wall" in m["id"] or "brick" in m["id"]][0]})
SIDES = (("l", 1), ("r", -1))
HELMET = [(-0.088, -0.07), (-0.088, 0.04), (-0.045, 0.085), (0.07, 0.098), (0.12, 0.08), (0.152, 0.04), (0.152, -0.05), (0.125, -0.095), (0.06, -0.112), (-0.04, -0.108)]


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    d.plate("hand-r","handset","visor",box(.060,-.042,.134,.104,0.013),.016,0.025,mat="phone-glass")
    for side, _ in SIDES:
        knuckles(d,side,(("thumb-metacarpal",0.042,0.012,0.01),("thumb-proximal",0.032,0.01,0.008),("thumb-distal",0.025,0.008,0.007),
            ("index-proximal",0.041,0.01,0.009),("index-middle",0.025,0.009,0.007),("index-distal",0.019,0.007,0.006),
            ("middle-proximal",0.044,0.01,0.009),("middle-middle",0.027,0.009,0.007),("middle-distal",0.021,0.007,0.006),
            ("ring-proximal",0.042,0.009,0.008),("ring-middle",0.025,0.008,0.007),("ring-distal",0.02,0.007,0.006),
            ("little-proximal",0.033,0.008,0.007),("little-middle",0.02,0.007,0.006),("little-distal",0.016,0.006,0.005),))
    d.ground("wall", "wall", "hull-deep", -0.38, 0, 0, 1.9, -0.6, 0.6, lines=(0.6, 1.2, 1.8))
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.085), (0.03, 0.096), (0.34, 0.078), (0.45, 0.06)], ls=0.9)
        d.plate(T, f"thigh-plate-{side}", "hull-lift", [(0.09, 0.062), (0.09, 0.094), (0.33, 0.08), (0.33, 0.05)], -0.038, 0.038)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.042), -0.046, 0.046)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.036, 0.024), (-0.036, 0.046), (-0.018, 0.064), (0.03, 0.062), (0.044, 0.042), (0.03, 0.024)], -0.034, 0.034)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.07), (0.03, 0.058), (0.3, 0.046), (0.33, 0.04), (0.33, -0.04), (0.3, -0.05), (0.12, -0.073)], -0.056, 0.056)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.08, 0.056), (0.08, 0.068), (0.28, 0.059), (0.28, 0.047)], -0.012, 0.012)
        d.tube(K, f"ankle-{side}", "hull-deep", [(0.33, 0.04), (0.42, 0.037)])
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.073, -0.062), (-0.073, -0.01), (-0.05, 0.011), (0.06, 0.011), (0.142, -0.03), (0.142, -0.062)], -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", box(-0.078, -0.088, 0.138, -0.062), -0.053, 0.053)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.012, 0.022), (-0.012, 0.059), (0.04, 0.059), (0.084, 0.036), (0.088, 0.022)], -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", box(-0.012, 0, 0.088, 0.022), -0.053, 0.053)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.028, 0.032), (-0.004, 0.058), (0.055, 0.06), (0.085, 0.04)])
        d.tube(A, f"arm-{side}", "hull", [(0.07, 0.056), (0.32, 0.05), (0.35, 0.036)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.034), -0.038, 0.038)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.015, 0.04), (0.07, 0.05), (0.2, 0.044)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.2, 0.046), (0.236, 0.044)])
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.236, 0.028), (0.262, 0.027)], mat="skin")
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.04), (-0.012, 0.04), (0.06, 0.043), (0.101, 0.036), (0.101, -0.034), (0.06, -0.042)], -0.018, 0.018)
        d.slab("torso", f"drawstring-{side}", "cyan", mw(s, box(0.112, 0.027, 0.299, 0.049)), -0.143, -0.136)
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.07, -0.058), (-0.07, 0.032), (-0.034, 0.07), (0.064, 0.082), (0.106, 0.066), (0.132, 0.034), (0.132, -0.042), (0.11, -0.078), (0.056, -0.092), (-0.034, -0.09)], *span(s, 0.046, 0.064), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", [(-0.046, -0.04), (-0.046, 0.022), (-0.02, 0.05), (0.054, 0.06), (0.088, 0.048), (0.108, 0.024), (0.108, -0.03), (0.09, -0.058), (0.046, -0.068), (-0.022, -0.066)], *span(s, 0.064, 0.076), far=False)
        d.plate("head", f"comm-{side}", "magenta", octa(-0.02, 0.02, 0.018), *span(s, 0.076, 0.084), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.098, 0.105), (-0.04, 0.162), (0.1, 0.16)]), -0.1, 0.116)
    d.slab("torso", "hoodie-waist", "hull", sym([(-0.36, 0.172), (-0.3, 0.185), (-0.1, 0.18), (0.0, 0.186)]), -0.136, 0.125)
    d.slab("torso", "waist-seam", "cyan", box(0.0, -0.18, 0.013, 0.18), -0.128, 0.117)
    d.slab("torso", "chest", "hull", sym([(0.013, 0.188), (0.15, 0.193), (0.25, 0.193), (0.3, 0.16), (0.329, 0.09)]), -0.136, 0.1)
    d.slab("torso", "pouch", "hull-lift", sym([(-0.286, 0.135), (-0.16, 0.135), (-0.133, 0.1)]), -0.145, -0.136)
    d.slab("torso", "chevron", "magenta", [(0.085, -0.055), (0.045, 0), (0.085, 0.055), (0.109, 0.055), (0.069, 0), (0.109, -0.055)], -0.143, -0.136)
    d.plate("torso", "hood", "hull-lift", [(0.14, 0.1), (0.14, 0.12), (0.165, 0.137), (0.28, 0.137), (0.304, 0.113), (0.304, 0.1)], -0.12, 0.12)
    d.plate("torso", "hood-light", "cyan", box(0.19, 0.137, 0.26, 0.143), -0.02, 0.02)
    d.plate("torso", "hood-roll", "hull", box(0.279, -0.078, 0.343, 0.1, 0.015), -0.1, 0.1)
    d.plate("neck", "neck", "hull-deep", [(-0.06, -0.055), (-0.06, 0.06), (0.11, 0.06), (0.11, -0.05)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.046, 0.046)
    d.bar("head", "cuff-band", "hull", octa(-0.005, 0, 0.107, 0.086), 0.04, 0.095)
    d.plate("head", "visor", "cyan", [(-0.03, -0.114), (-0.03, -0.05), (0.02, -0.04), (0.03, -0.114)], -0.078, 0.078)
    d.tube("torso", "companion", "holo", [(0.4, 0.01), (0.432, 0.03), (0.442, 0.03), (0.474, 0.01)], at=(0.06, 0.2), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.431, 0.032), (0.443, 0.032)], at=(0.06, 0.2), far=False)
    d.decide(
        essence=("A figure in a plated hoodie suit leaning on a wall panel: thigh shells with raised plates, knee plates, greaves with a cyan shin light, ankle cuffs, shoes on magenta soles, a long hoodie shell with a raised pouch plate under a glowing waist seam, a chest shell with two cyan drawstring lights and a magenta chevron, a folded hood module with a cyan light on the back under a hood roll, pauldrons, gauntlets with a cyan cuff light, hands of palm and articulated finger segments, a three-tier helmet with a raised cuff band for the beanie and a cyan visor, a companion shard hovering at the left shoulder, and the wall as an outlined panel with three cyan seams.", "Eine Figur im Platten-Kapuzenanzug, an ein Wandpaneel gelehnt: Oberschenkelschalen mit erhabenen Platten, Knieplatten, Beinschienen mit cyanfarbenem Schienbeinlicht, Knöchelmanschetten, Schuhe auf magentafarbenen Sohlen, eine lange Kapuzenpulli-Schale mit erhabener Bauchtaschenplatte unter leuchtender Taillenfuge, eine Brustschale mit zwei cyanfarbenen Kordellichtern und magentafarbenem Winkel, ein gefaltetes Kapuzenmodul mit cyanfarbenem Licht am Rücken unter einem Kapuzenwulst, Schulterstücke, Stulpen mit cyanfarbenem Manschettenlicht, Hände aus Handfläche und beweglichen Fingergliedern, ein dreistufiger Helm mit erhabenem Krempenband für die Mütze und cyanfarbenem Visier, ein Begleitsplitter, der an der linken Schulter schwebt, und die Wand als umrissenes Paneel mit drei cyanfarbenen Fugen."),
        proportions=("Stature 1.75 m from sole to helmet, 0.47 m over the pauldrons, wall panel 1.9 m high, 1.2 m wide and 0.38 m thick; every joint is the measured pivot, so leaning, the phone call and pushing off move on the same points.", "1,75 m von der Sohle bis zum Helm, 0,47 m über die Schulterstücke, Wandpaneel 1,9 m hoch, 1,2 m breit und 0,38 m dick; jedes Gelenk ist der gemessene Drehpunkt, sodass Anlehnen, Telefonat und Abstoßen um dieselben Punkte bewegen."),
        simplified=("Hoodie and jeans are suit plates, the kangaroo pocket is the pouch plate, the drawstrings are light strips, the beanie is the helmet with its cuff band, the fingers are one rigid plate on the hand, the masonry courses are three seams.", "Kapuzenpulli und Jeans sind Anzugplatten, die Kängurutasche ist die Bauchtaschenplatte, die Kordeln sind Lichtstreifen, die Mütze ist der Helm mit Krempenband, die Finger sind eine starre Platte an der Hand, die Mauerschichten sind drei Fugen."),
        omitted=("Face, ears, hair, finger joints, aglets, toe caps, socks, folds.", "Gesicht, Ohren, Haar, Fingergelenke, Kordelenden, Zehenkappen als eigene Teile, Socken, Falten."))


def scale100():
    d = F.at(100)
    d.plate("hand-r","handset","visor",box(.060,-.042,.134,.104,0.014),.016,0.026,mat="phone-glass")
    d.ground("wall", "wall", "hull-deep", -0.38, 0, 0, 1.9, -0.6, 0.6, lines=(0.6, 1.2, 1.8))
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.085), (0.03, 0.096), (0.34, 0.08), (0.45, 0.062)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull", [(-0.036, -0.06), (-0.036, 0.04), (-0.012, 0.064), (0.04, 0.062), (0.3, 0.048), (0.42, 0.04), (0.42, -0.04), (0.3, -0.052), (0.12, -0.073)], -0.057, 0.057)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.08, 0.058), (0.08, 0.078), (0.28, 0.068), (0.28, 0.048)], -0.014, 0.014)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.078, -0.088), (-0.078, -0.01), (-0.05, 0.011), (0.06, 0.011), (0.142, -0.03), (0.142, -0.088)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.012, 0), (-0.012, 0.059), (0.04, 0.059), (0.088, 0.03), (0.088, 0)], -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.028, 0.034), (-0.004, 0.058), (0.055, 0.06), (0.095, 0.054), (0.35, 0.044)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.04), (0.07, 0.05), (0.21, 0.044)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.21, 0.048), (0.24, 0.046)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.042), (-0.012, 0.042), (0.1, 0.042), (0.160, 0.012), (0.160, -0.02), (0.1, -0.042)], -0.02, 0.02)
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.066, -0.054), (-0.066, 0.03), (-0.032, 0.066), (0.062, 0.078), (0.102, 0.062), (0.126, 0.032), (0.126, -0.04), (0.106, -0.074), (0.054, -0.088), (-0.032, -0.086)], *span(s, 0.048, 0.076), far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.098, 0.105), (-0.04, 0.162), (0.1, 0.16)]), -0.1, 0.116)
    d.slab("torso", "hoodie-waist", "hull", sym([(-0.36, 0.172), (-0.3, 0.185), (-0.1, 0.18), (-0.012, 0.186)]), -0.145, 0.125)
    d.slab("torso", "waist-seam", "cyan", box(-0.012, -0.18, 0.013, 0.18), -0.136, 0.117)
    d.slab("torso", "chest", "hull", sym([(0.013, 0.188), (0.15, 0.193), (0.25, 0.193), (0.3, 0.16), (0.343, 0.08)]), -0.145, 0.12)
    d.slab("torso", "chevron", "magenta", [(0.15, -0.065), (0.1, 0), (0.15, 0.065), (0.184, 0.065), (0.134, 0), (0.184, -0.065)], -0.159, -0.145)
    d.plate("torso", "hood", "hull-lift", [(0.14, 0.12), (0.157, 0.137), (0.284, 0.137), (0.304, 0.12)], -0.12, 0.12)
    d.plate("neck", "neck", "hull-deep", [(-0.06, -0.055), (-0.06, 0.06), (0.11, 0.06), (0.11, -0.05)], -0.055, 0.055)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.048, 0.048)
    d.bar("head", "cuff-band", "hull", octa(-0.005, 0, 0.107, 0.086), 0.035, 0.095)
    d.plate("head", "visor", "cyan", [(-0.034, -0.115), (-0.034, -0.05), (0.02, -0.04), (0.03, -0.115)], -0.08, 0.08)
    d.tube("torso", "companion", "holo", [(0.395, 0.012), (0.432, 0.034), (0.442, 0.034), (0.479, 0.012)], at=(0.06, 0.2), role="body", far=False)
    d.decide(
        essence=("Panel level: a figure in a plated hoodie suit of one shell per body part leaning on the wall panel: thigh shells, greaves with a shin light, shoes with toe caps, a long hoodie shell under a cyan waist seam, a chest shell with the magenta chevron, a hood module on the back, arm shells, gauntlets with a cuff light, wedge hands, a two-tier helmet with cuff band and cyan visor, and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Figur im Platten-Kapuzenanzug mit einer Schale je Körperteil, an das Wandpaneel gelehnt: Oberschenkelschalen, Beinschienen mit Schienbeinlicht, Schuhe mit Zehenkappen, eine lange Kapuzenpulli-Schale unter cyanfarbener Taillenfuge, eine Brustschale mit magentafarbenem Winkel, ein Kapuzenmodul am Rücken, Armschalen, Stulpen mit Manschettenlicht, Keilhände, ein zweistufiger Helm mit Krempenband und cyanfarbenem Visier und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.75 m from sole to helmet, 0.47 m over the shoulders; no plate under 0.06 m, light strips of 0.025 m and more.", "1,75 m von der Sohle bis zum Helm, 0,47 m über die Schultern; keine Platte unter 0,06 m, Lichtstreifen ab 0,025 m."),
        simplified=("Knee plate, greave and ankle cuff are one shell, shoe and sole are one plate, pauldron and arm are one shell, hood roll and collar are part of the chest shell, the hand is one wedge.", "Knieplatte, Beinschiene und Knöchelmanschette sind eine Schale, Schuh und Sohle sind eine Platte, Schulterstück und Arm sind eine Schale, Kapuzenwulst und Kragen gehören zur Brustschale, die Hand ist ein Keil."),
        omitted=("Fingers and thumb, magenta soles and comm nodes, drawstring and hood lights, pouch and thigh plates, hinge pins, the third helmet tier, the eye of the shard.", "Finger und Daumen, magentafarbene Sohlen und Funkknoten, Kordel- und Kapuzenlichter, Bauchtaschen- und Oberschenkelplatten, Gelenkbolzen, die dritte Helmstufe, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    d.plate("hand-r","handset","visor",box(.060,-.042,.134,.104,0.012),.016,0.028,mat="phone-glass")
    d.ground("wall", "wall", "hull-deep", -0.38, 0, 0, 1.9, -0.6, 0.6)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.094), (0.45, 0.064)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.036, -0.066), (-0.036, 0.062), (0.42, 0.042), (0.42, -0.042), (0.12, -0.073)], -0.058, 0.058)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.078, -0.088), (-0.078, 0.011), (0.06, 0.011), (0.142, -0.03), (0.142, -0.088)], -0.053, 0.053)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.012, 0), (-0.012, 0.059), (0.048, 0.059), (0.088, 0.019), (0.088, 0)], -0.053, 0.053)
        d.tube(A, f"arm-{side}", "hull", [(-0.028, 0.06), (0.095, 0.056), (0.35, 0.046)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.046), (0.262, 0.04)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.012, -0.044), (-0.012, 0.044), (0.157, 0.026), (0.157, -0.026)], -0.025, 0.025)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.098, 0.122), (-0.058, 0.162), (0.1, 0.16)]), -0.1, 0.116)
    d.slab("torso", "hoodie-waist", "hull", sym([(-0.36, 0.172), (-0.3, 0.185), (-0.03, 0.186)]), -0.145, 0.125)
    d.slab("torso", "belt", "cyan", box(-0.03, -0.18, 0.02, 0.18), -0.137, 0.117)
    d.slab("torso", "chest", "hull", sym([(0.02, 0.188), (0.25, 0.193), (0.343, 0.1)]), -0.145, 0.129)
    d.slab("torso", "chest-node", "magenta", octa(0.16, 0, 0.032), -0.17, -0.145)
    d.plate("neck", "neck", "hull-deep", [(-0.06, -0.06), (-0.06, 0.066), (0.11, 0.066), (0.11, -0.055)], -0.064, 0.064)
    d.plate("head", "helmet", "hull-lift", [(-0.088, -0.07), (-0.088, 0.04), (-0.03, 0.098), (0.106, 0.098), (0.152, 0.052), (0.152, -0.05), (0.09, -0.112), (-0.04, -0.112)], -0.083, 0.083)
    d.plate("head", "visor", "cyan", box(-0.032, -0.116, 0.028, -0.05), -0.087, 0.087)
    d.tube("torso", "companion", "holo", [(0.39, 0.015), (0.435, 0.04), (0.48, 0.015)], at=(0.06, 0.2), role="body", far=False)
    d.decide(
        essence=("Module level: a leaning figure of one module per rigid group: thigh, shank, shoe and toe modules, a pelvis module, a hoodie and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and hand modules, a neck, a helmet with a cyan visor band, the companion shard hovering at the shoulder, and the wall as an outlined panel.", "Modulstufe: eine lehnende Figur aus einem Modul je starrer Gruppe: Oberschenkel-, Unterschenkel-, Schuh- und Zehenmodule, ein Beckenmodul, ein Pulli- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Hals, ein Helm mit cyanfarbenem Visierband, der Begleitsplitter, der an der Schulter schwebt, und die Wand als umrissenes Paneel."),
        proportions=("Stature 1.75 m from sole to helmet, 0.47 m over the shoulders; chamfers of 0.04 m, light bands of 0.05 m, the node 0.064 m, the shard 0.08 m.", "1,75 m von der Sohle bis zum Helm, 0,47 m über die Schultern; Fasen von 0,04 m, Lichtbänder von 0,05 m, der Knoten 0,064 m, der Splitter 0,08 m."),
        simplified=("The helmet with its cuff band is one plate, the hood is part of the chest wedge, the toe cap stays a module of its own, the chevron is a node.", "Der Helm mit Krempenband ist eine Platte, die Kapuze gehört zum Brustkeil, die Zehenkappe bleibt ein eigenes Modul, der Winkel ist ein Knoten."),
        omitted=("Shin and cuff lights, hood module, wall seams, helmet tiers, everything the panel level already left out.", "Schienbein- und Manschettenlichter, Kapuzenmodul, Wandfugen, Helmstufen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    d.plate("hand-r","handset","visor",box(.060,-.042,.134,.104,0.016),.016,0.03,mat="phone-glass")
    d.ground("wall", "wall", "hull-deep", -0.38, 0, 0, 1.9, -0.6, 0.6)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.094), (0.45, 0.068)], ls=0.9)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.036, 0.068), (0.42, 0.0625)], ls=0.9)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.078, -0.088), (-0.078, 0.011), (0.06, 0.011), (0.142, -0.03), (0.142, -0.088)], -0.055, 0.055)
        d.plate(To, f"toe-{side}", "hull-deep", box(-0.012, 0, 0.088, 0.059), -0.055, 0.055)
        d.tube(A, f"arm-{side}", "hull", [(-0.028, 0.0625), (0.35, 0.0625)], ls=0.92)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.4, 0.0625)], ls=0.75)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.098, -0.162, 0.1, 0.162), -0.1, 0.118)
    d.slab("torso", "trunk", "hull", sym([(-0.36, 0.165), (0.23, 0.193), (0.36, 0.1)]), -0.145, 0.129)
    d.plate("head", "helmet", "hull", box(-0.09, -0.112, 0.152, 0.098, 0.07), -0.083, 0.083)
    d.plate("head", "visor", "cyan", box(-0.06, -0.116, 0.04, -0.02), -0.087, 0.087)
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a long V trunk wedge on a dark pelvis block, two leg plates over dark shanks and shoes, arm plates, leaning on the outlined wall panel.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem langen V-Rumpfkeil auf dunklem Beckenblock, zwei Beinplatten über dunklen Unterschenkeln und Schuhen, Armplatten, an das umrissene Wandpaneel gelehnt."),
        proportions=("Stature 1.75 m from sole to helmet, 0.47 m over the shoulders; limb plates of 0.125 m, the visor band 0.1 m high, one chamfer of 0.07 m on the helmet.", "1,75 m von der Sohle bis zum Helm, 0,47 m über die Schultern; Gliedplatten von 0,125 m, das Visierband 0,1 m hoch, eine Fase von 0,07 m am Helm."),
        simplified=("Hoodie, chest and neck are one wedge, each hand is part of its forearm plate, the toe cap is a plain block, far limbs are as light as near ones.", "Pulli, Brust und Hals sind ein Keil, jede Hand gehört zur Unterarmplatte, die Zehenkappe ist ein schlichter Block, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, every light under 0.125 m.", "Magenta, Begleitsplitter, Gürtel, jedes Licht unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the wall is a ground panel on the wall bone.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; die Wand ist ein Bodenpaneel am Wandknochen."))
