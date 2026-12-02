"""🥾️ The hiker with trekking poles, handcrafted futuristic at every scale: a trekker in a plated jacket with a cargo plate on each thigh and lit boot shafts, a peaked helmet over a cyan visor, a chamfered pack module with a lid, a pocket plate and a cyan light on dark straps, two light poles with a cyan lock band and a cyan basket disc, and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/hiker-with-trekking-poles", {"hull-deep": "softshell", "hull": "softshell", "hull-lift": "softshell", "visor": "skin", "holo": "pack-nylon", "cyan": "softshell", "magenta": "softshell", "glow": "softshell"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "trekking-trouser", "shank": "trekking-trouser", "foot": "leather-hiking-boot", "toe": "leather-hiking-boot", "hand": "liner-glove", "pole": "pole-aluminium"}.items()}, "head": "wool-cap", "neck": "skin", "pelvis": "trekking-trouser", "daypack": "pack-nylon"})
SIDES = (("l", 1), ("r", -1))
HELMET = [(-0.054, -0.07), (-0.054, 0.05), (-0.01, 0.092), (0.12, 0.1), (0.16, 0.07), (0.18, 0.02), (0.18, -0.04), (0.155, -0.09), (0.09, -0.116), (0.0, -0.106), (-0.03, -0.09)]


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H, P = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand", "pole"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.085), (0.04, 0.098), (0.36, 0.08), (0.47, 0.064)], ls=0.9)
        d.plate(T, f"cargo-{side}", "hull-lift", box(0.2, -0.056, 0.355, 0.066, 0.012), *span(s, 0.07, 0.09))
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.045), -0.05, 0.05)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.04, 0.03), (-0.04, 0.052), (-0.02, 0.07), (0.03, 0.068), (0.046, 0.048), (0.03, 0.03)], -0.036, 0.036)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.075), (0.03, 0.064), (0.29, 0.058), (0.29, -0.062), (0.12, -0.077)], -0.062, 0.062)
        d.plate(K, f"boot-shaft-{side}", "hull-deep", [(0.3, -0.06), (0.3, 0.056), (0.445, 0.052), (0.445, -0.056)], -0.048, 0.048, mat="leather-hiking-boot")
        d.plate(K, f"boot-light-{side}", "cyan", [(0.31, 0.056), (0.31, 0.068), (0.43, 0.064), (0.43, 0.052)], -0.012, 0.012, mat="leather-hiking-boot")
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.07, 0.022), (0.182, 0.022), (0.182, 0.07), (0.1, 0.13), (-0.04, 0.14), (-0.07, 0.11)]), -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(-0.07, 0, 0.182, 0.022)), -0.054, 0.054)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.182, 0.022), (0.24, 0.022), (0.255, 0.035), (0.255, 0.055), (0.182, 0.074)]), -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.182, 0, 0.252, 0.022)), -0.054, 0.054)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.036, 0.034), (-0.01, 0.064), (0.05, 0.064), (0.08, 0.044)])
        d.tube(A, f"arm-{side}", "hull", [(0.065, 0.058), (0.31, 0.05), (0.337, 0.036)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.034), -0.038, 0.038)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.015, 0.04), (0.07, 0.048), (0.212, 0.044)])
        d.tube(Fa, f"cuff-strap-{side}", "cyan", [(0.212, 0.046), (0.242, 0.044)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.028, -0.026), (-0.028, 0.026), (0.06, 0.03), (0.1, 0.025), (0.1, -0.021), (0.06, -0.03)], -0.046, 0.046)
        d.plate(H, f"knuckles-{side}", "hull", [(0.03, -0.038), (0.03, -0.028), (0.1, -0.021), (0.1, -0.032)], -0.04, 0.04)
        d.tube(P, f"pole-grip-{side}", "hull-lift", [(0.0, 0.017), (0.13, 0.017)], mat="cork-grip", far=s > 0)
        d.tube(P, f"pole-upper-{side}", "hull", [(0.13, 0.0125), (0.577, 0.0125)], far=s > 0)
        d.tube(P, f"pole-lock-{side}", "cyan", [(0.577, 0.015), (0.607, 0.015)], far=s > 0)
        d.tube(P, f"pole-lower-{side}", "hull-deep", [(0.607, 0.0125), (1.024, 0.0125)], far=s > 0)
        d.tube(P, f"pole-basket-{side}", "cyan", [(1.024, 0.028), (1.037, 0.028)], mat="carbide-tip", far=s > 0)
        d.tube(P, f"pole-tip-{side}", "hull-deep", [(1.037, 0.0125), (1.1, 0.008)], mat="carbide-tip", far=s > 0)
        d.slab("torso", f"strap-{side}", "hull-deep", mw(s, box(0.155, 0.078, 0.47, 0.122)), -0.151, -0.136, mat="pack-nylon")
        d.plate("torso", f"strap-top-{side}", "hull-deep", box(0.469, -0.14, 0.5, 0.125), *span(s, 0.078, 0.122), mat="pack-nylon", far=False)
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.04, -0.056), (-0.04, 0.04), (-0.004, 0.076), (0.11, 0.084), (0.144, 0.058), (0.16, 0.016), (0.16, -0.034), (0.14, -0.076), (0.086, -0.096), (0.0, -0.088)], *span(s, 0.046, 0.068), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", [(-0.02, -0.04), (-0.02, 0.03), (0.008, 0.058), (0.098, 0.064), (0.124, 0.044), (0.136, 0.012), (0.136, -0.026), (0.12, -0.056), (0.04, -0.068)], *span(s, 0.068, 0.086), far=False)
        d.plate("head", f"comm-{side}", "magenta", octa(0.02, 0.02, 0.018), *span(s, 0.084, 0.092), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.105, 0.11), (-0.04, 0.17), (0.1, 0.168)]), -0.113, 0.129)
    d.slab("torso", "waist", "hull", sym([(-0.13, 0.185), (0.0, 0.18), (0.15, 0.185)]), -0.136, 0.13)
    d.slab("torso", "waist-seam", "cyan", box(0.15, -0.178, 0.163, 0.178), -0.128, 0.122)
    d.slab("torso", "chest", "hull", sym([(0.163, 0.19), (0.3, 0.2), (0.41, 0.2), (0.47, 0.165), (0.506, 0.09)]), -0.136, 0.13)
    d.slab("torso", "breast", "hull-lift", sym([(0.19, 0.04), (0.22, 0.07), (0.4, 0.07), (0.44, 0.04)]), -0.144, -0.136)
    d.slab("torso", "chevron", "magenta", [(0.33, -0.05), (0.295, 0), (0.33, 0.05), (0.352, 0.05), (0.317, 0), (0.352, -0.05)], -0.151, -0.144)
    d.slab("torso", "collar", "hull", sym([(0.47, 0.083), (0.522, 0.07)]), -0.071, 0.088)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.07), (-0.03, 0.06), (0.12, 0.055), (0.12, -0.06)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.046, 0.046)
    d.plate("head", "peak", "hull", box(0.049, -0.175, 0.072, -0.11, (0.008, 0, 0, 0)), -0.07, 0.07)
    d.plate("head", "visor", "cyan", [(-0.01, -0.11), (-0.01, -0.05), (0.035, -0.04), (0.047, -0.11)], -0.076, 0.076)
    d.plate("daypack", "pack", "hull", [(0, 0.125), (0, 0.29), (0.03, 0.316), (0.4, 0.316), (0.4, 0.125)], -0.15, 0.15)
    d.plate("daypack", "pack-lid", "hull-lift", [(0.4, 0.125), (0.4, 0.304), (0.49, 0.304), (0.517, 0.277), (0.517, 0.125)], -0.13, 0.13)
    d.plate("daypack", "pack-pocket", "hull-lift", [(0.07, 0.316), (0.07, 0.338), (0.31, 0.338), (0.33, 0.316)], -0.1, 0.1)
    d.plate("daypack", "pack-light", "cyan", box(0.12, 0.338, 0.28, 0.344), -0.02, 0.02)
    d.tube("torso", "companion", "holo", [(0.56, 0.01), (0.592, 0.03), (0.602, 0.03), (0.634, 0.01)], at=(0.06, 0.19), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.591, 0.032), (0.603, 0.032)], at=(0.06, 0.19), far=False)
    d.decide(
        essence=("A trekker in a plated jacket: thigh shells with a raised cargo plate, knee plates, greaves, dark boot shafts with a cyan light, boots on magenta lug soles, a waist ring under a glowing seam, a chest shell with a breast plate between the dark pack straps and a magenta chevron, a collar, pauldrons, gauntlets with a cyan cuff strap, fist gloves with a knuckle plate, a three-tier helmet with a peak and a cyan visor, a chamfered pack module with lid, pocket plate and cyan light, two light poles of grip, shaft, cyan lock band, dark lower shaft, cyan basket disc and tip, and a companion shard hovering at the left shoulder.", "Eine Wanderin in Plattenjacke: Oberschenkelschalen mit erhabener Cargoplatte, Knieplatten, Beinschienen, dunkle Stiefelschäfte mit cyanfarbenem Licht, Stiefel auf magentafarbenen Profilsohlen, ein Taillenring unter leuchtender Fuge, eine Brustschale mit Brustplatte zwischen den dunklen Rucksackgurten und magentafarbenem Winkel, ein Kragen, Schulterstücke, Stulpen mit cyanfarbenem Bündchenriemen, Fausthandschuhe mit Knöchelplatte, ein dreistufiger Helm mit Schirm und cyanfarbenem Visier, ein gefastes Rucksackmodul mit Deckel, Taschenplatte und cyanfarbenem Licht, zwei Lichtstöcke aus Griff, Schaft, cyanfarbenem Klemmband, dunklem Unterschaft, cyanfarbenem Teller und Spitze und ein Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.82 m, 0.5 m over the pauldrons, pack 0.52 m high and 0.2 m deep, poles 1.1 m; hip, knee, ankle, shoulder, elbow, wrist and the pole bones are the measured ones, so the uphill stride plants the poles on the same pivots.", "Körperhöhe 1,82 m, 0,5 m über die Schulterstücke, Rucksack 0,52 m hoch und 0,2 m tief, Stöcke 1,1 m; Hüfte, Knie, Knöchel, Schulter, Ellbogen, Handgelenk und die Stockknochen sind die gemessenen, sodass der Bergschritt die Stöcke um dieselben Punkte setzt."),
        simplified=("Jacket and trousers are suit plates, the wool cap with its brim is the peaked helmet, the pack straps are four dark plates, each glove is a fist with a knuckle plate, the pole sections are octagonal shafts of 0.025 m.", "Jacke und Hose sind Anzugplatten, die Wollmütze mit Schirm ist der Schirmhelm, die Rucksackgurte sind vier dunkle Platten, jeder Handschuh ist eine Faust mit Knöchelplatte, die Stockteile sind achteckige Schäfte von 0,025 m."),
        omitted=("Face, ears, hair, single fingers, wrist loops of the poles, the second pole lock, buckles, laces, folds.", "Gesicht, Ohren, Haar, einzelne Finger, Handschlaufen der Stöcke, die zweite Stockklemme, Schnallen, Schnürsenkel, Falten."))


def scale100():
    d = F.at(100)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H, P = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand", "pole"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.085), (0.04, 0.098), (0.36, 0.082), (0.47, 0.066)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull", [(-0.04, -0.06), (-0.04, 0.046), (-0.014, 0.07), (0.04, 0.068), (0.29, 0.06), (0.29, -0.064), (0.12, -0.077)], -0.063, 0.063)
        d.plate(K, f"boot-shaft-{side}", "hull-deep", [(0.29, -0.062), (0.29, 0.058), (0.445, 0.054), (0.445, -0.058)], -0.05, 0.05, mat="leather-hiking-boot")
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.07, 0), (0.182, 0), (0.182, 0.07), (0.1, 0.13), (-0.04, 0.14), (-0.07, 0.11)]), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.182, 0), (0.235, 0), (0.255, 0.02), (0.255, 0.055), (0.182, 0.074)]), -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.036, 0.036), (-0.01, 0.064), (0.05, 0.064), (0.09, 0.056), (0.337, 0.046)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.04), (0.07, 0.048), (0.215, 0.044)])
        d.tube(Fa, f"cuff-strap-{side}", "cyan", [(0.215, 0.048), (0.245, 0.046)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.028, -0.034), (-0.028, 0.028), (0.06, 0.03), (0.1, 0.025), (0.1, -0.03), (0.06, -0.038)], -0.047, 0.047)
        d.tube(P, f"pole-grip-{side}", "hull-lift", [(0.0, 0.018), (0.13, 0.018)], mat="cork-grip", far=s > 0)
        d.tube(P, f"pole-upper-{side}", "hull", [(0.13, 0.0125), (0.57, 0.0125)], far=s > 0)
        d.tube(P, f"pole-lock-{side}", "cyan", [(0.57, 0.016), (0.61, 0.016)], far=s > 0)
        d.tube(P, f"pole-lower-{side}", "hull-deep", [(0.61, 0.0125), (1.1, 0.0125)], far=s > 0)
        d.slab("torso", f"strap-{side}", "hull-deep", mw(s, box(0.155, 0.07, 0.5, 0.13)), -0.158, -0.144, mat="pack-nylon")
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.036, -0.052), (-0.036, 0.038), (-0.002, 0.07), (0.106, 0.078), (0.138, 0.054), (0.154, 0.014), (0.154, -0.03), (0.134, -0.07), (0.084, -0.09), (0.0, -0.082)], *span(s, 0.048, 0.086), far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.105, 0.11), (-0.04, 0.17), (0.1, 0.168)]), -0.113, 0.129)
    d.slab("torso", "waist", "hull", sym([(-0.13, 0.185), (0.0, 0.18), (0.14, 0.185)]), -0.138, 0.132)
    d.slab("torso", "waist-seam", "cyan", box(0.14, -0.178, 0.165, 0.178), -0.13, 0.124)
    d.slab("torso", "chest", "hull", sym([(0.165, 0.19), (0.3, 0.2), (0.41, 0.2), (0.47, 0.165), (0.522, 0.08)]), -0.144, 0.137)
    d.slab("torso", "chevron", "magenta", [(0.335, -0.055), (0.29, 0), (0.335, 0.055), (0.369, 0.055), (0.324, 0), (0.369, -0.055)], -0.158, -0.144)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.07), (-0.03, 0.06), (0.12, 0.055), (0.12, -0.06)], -0.055, 0.055)
    d.plate("head", "helmet", "hull-lift", HELMET, -0.048, 0.048)
    d.plate("head", "peak", "hull", box(0.047, -0.175, 0.072, -0.11), -0.07, 0.07)
    d.plate("head", "visor", "cyan", [(-0.014, -0.111), (-0.014, -0.05), (0.035, -0.04), (0.047, -0.111)], -0.078, 0.078)
    d.plate("daypack", "pack", "hull", [(0, 0.137), (0, 0.29), (0.03, 0.316), (0.4, 0.316), (0.4, 0.137)], -0.15, 0.15)
    d.plate("daypack", "pack-lid", "hull-lift", [(0.4, 0.137), (0.4, 0.304), (0.49, 0.304), (0.517, 0.277), (0.517, 0.137)], -0.13, 0.13)
    d.plate("daypack", "pack-light", "cyan", box(0.1, 0.316, 0.3, 0.338), -0.02, 0.02)
    d.tube("torso", "companion", "holo", [(0.555, 0.012), (0.592, 0.034), (0.602, 0.034), (0.639, 0.012)], at=(0.06, 0.195), role="body", far=False)
    d.decide(
        essence=("Panel level: a trekker in a plated jacket of one shell per body part: thigh shells, greaves over dark boot shafts, boots with toe caps, a waist shell under a cyan seam, a chest shell with the magenta chevron between two dark strap plates, arm shells, gauntlets with a cyan cuff strap, fist gloves, a two-tier helmet with peak and cyan visor, a pack module with lid and cyan light, two poles of grip, shaft, cyan lock band and dark lower shaft, and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Wanderin in Plattenjacke mit einer Schale je Körperteil: Oberschenkelschalen, Beinschienen über dunklen Stiefelschäften, Stiefel mit Zehenkappen, eine Taillenschale unter cyanfarbener Fuge, eine Brustschale mit magentafarbenem Winkel zwischen zwei dunklen Gurtplatten, Armschalen, Stulpen mit cyanfarbenem Bündchenriemen, Fausthandschuhe, ein zweistufiger Helm mit Schirm und cyanfarbenem Visier, ein Rucksackmodul mit Deckel und cyanfarbenem Licht, zwei Stöcke aus Griff, Schaft, cyanfarbenem Klemmband und dunklem Unterschaft und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.82 m, 0.5 m over the shoulders, pack 0.52 m high, poles 1.1 m long and 0.025 m thick; no plate under 0.06 m, light strips of 0.025 m and more.", "Körperhöhe 1,82 m, 0,5 m über die Schultern, Rucksack 0,52 m hoch, Stöcke 1,1 m lang und 0,025 m dick; keine Platte unter 0,06 m, Lichtstreifen ab 0,025 m."),
        simplified=("Knee plate and greave are one shell, boot and sole are one plate, pauldron and arm are one shell, breast plate and collar are part of the chest shell, each strap is one plate, the glove is one fist, the lower pole is one shaft.", "Knieplatte und Beinschiene sind eine Schale, Stiefel und Sohle sind eine Platte, Schulterstück und Arm sind eine Schale, Brustplatte und Kragen gehören zur Brustschale, jeder Gurt ist eine Platte, der Handschuh ist eine Faust, der Unterstock ist ein Schaft."),
        omitted=("Magenta soles and comm nodes, cargo plates, boot lights, pack pocket, baskets and tips of the poles, knuckle plates, hinge pins, the third helmet tier, the eye of the shard.", "Magentafarbene Sohlen und Funkknoten, Cargoplatten, Stiefellichter, Rucksacktasche, Teller und Spitzen der Stöcke, Knöchelplatten, Gelenkbolzen, die dritte Helmstufe, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        T, K, Ft, A, Fa, H, P = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand", "pole"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.095), (0.47, 0.068)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.04, -0.07), (-0.04, 0.068), (0.445, 0.054), (0.445, -0.058), (0.12, -0.077)], -0.063, 0.063)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.07, 0), (0.255, 0), (0.255, 0.04), (0.12, 0.135), (-0.07, 0.135)]), -0.053, 0.053)
        d.tube(A, f"arm-{side}", "hull", [(-0.036, 0.064), (0.09, 0.06), (0.337, 0.048)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.046), (0.25, 0.044)])
        d.plate(H, f"glove-{side}", "hull-deep", box(-0.028, -0.04, 0.1, 0.04, 0.02), -0.047, 0.047)
        d.tube(P, f"pole-{side}", "hull", [(0.0, 0.02), (1.1, 0.02)], far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.105, 0.13), (-0.065, 0.17), (0.1, 0.168)]), -0.113, 0.129)
    d.slab("torso", "waist", "hull", sym([(-0.13, 0.185), (0.12, 0.185)]), -0.14, 0.132)
    d.slab("torso", "belt", "cyan", box(0.12, -0.18, 0.17, 0.18), -0.132, 0.124)
    d.slab("torso", "chest", "hull", sym([(0.17, 0.19), (0.41, 0.2), (0.522, 0.09)]), -0.144, 0.137)
    d.slab("torso", "chest-node", "magenta", octa(0.34, 0, 0.032), -0.17, -0.144)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.074), (-0.03, 0.066), (0.12, 0.06), (0.12, -0.064)], -0.066, 0.066)
    d.plate("head", "helmet", "hull-lift", [(-0.054, -0.07), (-0.054, 0.05), (-0.01, 0.094), (0.134, 0.1), (0.18, 0.054), (0.18, -0.04), (0.155, -0.09), (0.072, -0.175), (0.047, -0.175), (0.047, -0.106), (-0.03, -0.106)], -0.086, 0.086)
    d.plate("head", "visor", "cyan", box(-0.012, -0.112, 0.045, -0.05), -0.09, 0.09)
    d.plate("daypack", "pack", "hull-deep", [(0, 0.137), (0, 0.276), (0.04, 0.316), (0.477, 0.316), (0.517, 0.276), (0.517, 0.137)], -0.15, 0.15)
    d.tube("torso", "companion", "holo", [(0.55, 0.015), (0.595, 0.04), (0.64, 0.015)], at=(0.06, 0.2), role="body", far=False)
    d.decide(
        essence=("Module level: a trekker of one module per rigid group: thigh, shank and boot modules, a pelvis module, a waist and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and glove modules, a neck, a peaked helmet with a cyan visor band, a dark pack module, two pole struts and the companion shard hovering at the shoulder.", "Modulstufe: eine Wanderin aus einem Modul je starrer Gruppe: Oberschenkel-, Unterschenkel- und Stiefelmodule, ein Beckenmodul, ein Taillen- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handschuhmodule, ein Hals, ein Schirmhelm mit cyanfarbenem Visierband, ein dunkles Rucksackmodul, zwei Stockstreben und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Stature 1.82 m, 0.5 m over the shoulders, pack 0.52 m high, poles widened to 0.04 m; chamfers of 0.04 m, light bands of 0.05 m, the node 0.064 m, the shard 0.08 m.", "Körperhöhe 1,82 m, 0,5 m über die Schultern, Rucksack 0,52 m hoch, Stöcke auf 0,04 m verbreitert; Fasen von 0,04 m, Lichtbänder von 0,05 m, der Knoten 0,064 m, der Splitter 0,08 m."),
        simplified=("Boot, shaft and toe cap are one plate with the shank, helmet and peak are one plate, pack and lid are one module, each pole is one strut, the chevron is a node.", "Stiefel und Zehenkappe sind eine Platte, der Schaft gehört zum Unterschenkel, Helm und Schirm sind eine Platte, Rucksack und Deckel sind ein Modul, jeder Stock ist eine Strebe, der Winkel ist ein Knoten."),
        omitted=("Straps, cuff straps, pack light, pole grips and lock bands, helmet tiers, everything the panel level already left out.", "Gurte, Bündchenriemen, Rucksacklicht, Stockgriffe und Klemmbänder, Helmstufen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, A, Fa, P = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "pole"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.095), (0.47, 0.07)], ls=0.9)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.04, 0.07), (0.445, 0.0625)], ls=0.9)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.07, 0), (0.255, 0), (0.255, 0.04), (0.12, 0.135), (-0.07, 0.135)]), -0.055, 0.055)
        d.tube(A, f"arm-{side}", "hull", [(-0.036, 0.0625), (0.337, 0.0625)], ls=0.95)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.36, 0.0625)], ls=0.8)
        d.tube(P, f"pole-{side}", "hull-deep", [(0.0, 0.025), (1.1, 0.025)])
    d.slab("torso", "trunk", "hull", sym([(-0.21, 0.16), (0.4, 0.2), (0.53, 0.09)]), -0.144, 0.137)
    d.plate("head", "helmet", "hull", [(-0.054, -0.106), (-0.054, 0.03), (0.016, 0.1), (0.11, 0.1), (0.18, 0.03), (0.18, -0.04), (0.072, -0.175), (0.03, -0.175), (0.03, -0.106)], -0.086, 0.086)
    d.plate("head", "visor", "cyan", box(-0.07, -0.112, 0.03, -0.012), -0.09, 0.09)
    d.plate("daypack", "pack", "hull-deep", box(0, 0.137, 0.517, 0.316), -0.15, 0.15)
    d.decide(
        essence=("Glyph level: a peaked helmet octagon with a cyan visor band over a V trunk wedge with a dark pack block behind, two leg plates over dark shanks and boots, arm plates and two dark pole struts.", "Glyphenstufe: ein Schirmhelm-Achteck mit cyanfarbenem Visierband über einem V-Rumpfkeil mit dunklem Rucksackblock dahinter, zwei Beinplatten über dunklen Unterschenkeln und Stiefeln, Armplatten und zwei dunkle Stockstreben."),
        proportions=("Stature 1.82 m, 0.5 m over the shoulders, pack 0.52 m high; limb plates of 0.125 m, poles widened to 0.05 m, the visor band 0.1 m high.", "Körperhöhe 1,82 m, 0,5 m über die Schultern, Rucksack 0,52 m hoch; Gliedplatten von 0,125 m, Stöcke auf 0,05 m verbreitert, das Visierband 0,1 m hoch."),
        simplified=("Pelvis, waist, chest and neck are one wedge on the trunk bone, each glove is part of its forearm plate, boot and toe are one plate, far limbs are as light as near ones.", "Becken, Taille, Brust und Hals sind ein Keil am Rumpfknochen, jeder Handschuh gehört zur Unterarmplatte, Stiefel und Zehe sind eine Platte, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, every light under 0.125 m.", "Magenta, Begleitsplitter, Gürtel, jedes Licht unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the pack hangs on the daypack bone, the poles on their pole bones.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; der Rucksack hängt am Rucksackknochen, die Stöcke an ihren Stockknochen."))
