"""🧶️ The elderly person knitting, handcrafted futuristic at every scale: a seated figure in a plated cardigan suit with a top-knot helmet and a cyan visor, weaving a hologram pane on two light needles from a hologram orb, on a bench of strut frames, a chamfered seat slab with a cyan edge light, a split back shield and hovering light bars, with a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/elderly-person-knitting", {"hull-deep": "wool-cardigan", "hull": "wool-cardigan", "hull-lift": "wool-cardigan", "visor": "glasses", "holo": "wool-yarn", "cyan": "wool-yarn", "magenta": "wool-cardigan", "glow": "wool-yarn"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "wool-trousers", "shank": "wool-trousers", "foot": "leather-shoe", "toe": "leather-shoe", "hand": "skin", "frame": "wood-bench", "needle": "aluminium-needle"}.items()}, "head": "hair", "neck": "skin", "pelvis": "wool-trousers", "seat": "wood-bench", "backrest": "wood-bench"})
SIDES = (("l", 1), ("r", -1))
FRAME = [(0, -0.05), (0, 0.073), (0.82, 0.073), (0.85, 0.043), (0.85, -0.02), (0.82, -0.05), (0.398, -0.05), (0.398, -0.465), (0, -0.465), (0, -0.395), (0.279, -0.395), (0.279, -0.05)]
TIE = F.frames["frame-r"]["o"][2] - F.frames["frame-l"]["o"][2]


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        d.plate(f"frame-{side}", f"frame-{side}", "hull-deep", FRAME, -0.022, 0.022, far=s > 0)
        d.plate(f"frame-{side}", f"light-bar-{side}", "cyan", box(0.15, -0.385, 0.19, -0.06), -0.01, 0.01, far=s > 0)
    d.plate("frame-l", "tie", "hull-deep", box(0.14, -0.222, 0.2, -0.185), TIE + 0.022, -0.022, far=False)
    d.plate("seat", "seat", "hull", box(0, -0.04, 0.43, 0, 0.012), -0.76, 0.44)
    d.plate("seat", "seat-light", "cyan", box(0.43, -0.034, 0.438, -0.006), -0.75, 0.43)
    d.plate("backrest", "back-lower", "hull", box(0, -0.03, 0.13, 0, 0.009), -0.76, 0.44)
    d.plate("backrest", "back-upper", "hull", box(0.16, -0.03, 0.29, 0, 0.009), -0.76, 0.44)
    d.plate("backrest", "back-slot", "cyan", box(0.13, -0.022, 0.16, -0.008), -0.74, 0.42)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.078), (0.05, 0.085), (0.38, 0.07), (0.45, 0.056)])
        d.plate(T, f"thigh-plate-{side}", "hull-lift", [(0.08, 0.058), (0.08, 0.086), (0.36, 0.076), (0.36, 0.05)], -0.04, 0.04)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.042), -0.046, 0.046)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.04, 0.02), (-0.04, 0.045), (-0.02, 0.06), (0.03, 0.058), (0.045, 0.04), (0.03, 0.02)], -0.034, 0.034)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.066), (0.03, 0.052), (0.3, 0.046), (0.39, 0.038), (0.39, -0.04), (0.3, -0.05), (0.12, -0.069)], -0.054, 0.054)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.1, 0.052), (0.1, 0.064), (0.3, 0.058), (0.3, 0.046)], -0.012, 0.012)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.33, 0.014), (0.53, 0.014), (0.53, 0.045), (0.46, 0.105), (0.36, 0.118), (0.33, 0.095)]), -0.047, 0.047)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(0.33, 0, 0.525, 0.014)), -0.05, 0.05, mat="rubber-sole")
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.52, 0.014), (0.58, 0.014), (0.591, 0.024), (0.591, 0.036), (0.52, 0.05)]), -0.047, 0.047)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.522, 0, 0.586, 0.014)), -0.05, 0.05, mat="rubber-sole")
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.044, 0.03), (-0.018, 0.054), (0.04, 0.054), (0.07, 0.036)])
        d.tube(A, f"arm-{side}", "hull", [(0.055, 0.05), (0.27, 0.044), (0.3, 0.032)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.032), -0.036, 0.036)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.015, 0.036), (0.06, 0.042), (0.19, 0.038)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.19, 0.04), (0.215, 0.039)])
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.215, 0.026), (0.247, 0.024)], mat="skin")
        d.slab(H, f"hand-{side}", "hull-deep", box(-0.006, -0.04, 0.092, 0.04, 0.01), -0.016, 0.016)
        d.slab(H, f"thumb-{side}", "hull", mw(s, [(0.008, -0.04), (0.03, -0.057), (0.089, -0.05), (0.089, -0.032), (0.04, -0.03)]), -0.04, -0.016)
        d.slab(H, f"index-{side}", "hull", mw(s, [(0.092, -0.034), (0.092, -0.016), (0.166, -0.016), (0.166, -0.03), (0.16, -0.034)]), -0.01, 0.008)
        d.slab(H, f"fingers-{side}", "hull", mw(s, [(0.092, -0.014), (0.092, 0.033), (0.154, 0.033), (0.17, 0.016), (0.17, -0.014)]), -0.01, 0.008)
        d.plate(f"needle-{side}", f"needle-{side}", "cyan", box(-0.164, -0.006, 0.139, 0.006), -0.006, 0.006, far=False)
        d.plate("head", f"comm-{side}", "magenta", octa(-0.02, 0.02, 0.018), *span(s, 0.068, 0.076), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.084, 0.15), (-0.03, 0.195), (0.12, 0.19)]), -0.105, 0.12)
    d.slab("lumbar", "waist", "hull", sym([(-0.059, 0.19), (0.0, 0.182), (0.1, 0.176), (0.165, 0.18)]), -0.15, 0.095)
    d.slab("lumbar", "waist-seam", "cyan", box(0.165, -0.172, 0.178, 0.172), -0.142, 0.087)
    d.slab("lumbar", "waist-core", "hull-deep", box(0.0, -0.16, 0.19, 0.16), -0.13, 0.08)
    d.slab("torso", "chest", "hull", sym([(0.018, 0.172), (0.14, 0.179), (0.23, 0.179), (0.27, 0.15), (0.294, 0.09)]), -0.154, 0.089)
    d.slab("torso", "breast", "hull-lift", sym([(0.04, 0.13), (0.14, 0.15), (0.22, 0.15), (0.255, 0.11), (0.275, 0.05)]), -0.168, -0.154)
    d.slab("torso", "chevron", "magenta", [(0.165, -0.055), (0.125, 0), (0.165, 0.055), (0.189, 0.055), (0.149, 0), (0.189, -0.055)], -0.175, -0.168)
    d.slab("torso", "button-seam", "cyan", box(0.03, -0.007, 0.11, 0.007), -0.174, -0.168)
    d.slab("torso", "spine-light", "cyan", box(0.08, -0.018, 0.22, 0.018), 0.089, 0.095)
    d.plate("neck", "neck", "hull-deep", [(-0.019, -0.06), (-0.019, 0.048), (0.11, 0.045), (0.11, -0.055)], -0.045, 0.045)
    d.plate("neck", "collar", "hull", [(-0.048, -0.093), (-0.048, 0.084), (0.02, 0.084), (0.046, 0.06), (0.046, -0.075)], -0.096, 0.096, mat="wool-cardigan")
    d.plate("head", "helmet", "hull-lift", [(-0.088, -0.06), (-0.088, 0.04), (-0.045, 0.09), (0.07, 0.098), (0.105, 0.07), (0.124, 0.03), (0.124, -0.04), (0.1, -0.085), (0.04, -0.11), (-0.04, -0.11)], -0.042, 0.042)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.072, -0.05), (-0.072, 0.034), (-0.036, 0.076), (0.06, 0.084), (0.09, 0.06), (0.106, 0.026), (0.106, -0.034), (0.086, -0.07), (0.034, -0.092), (-0.034, -0.092)], *span(s, 0.042, 0.058), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", [(-0.05, -0.036), (-0.05, 0.026), (-0.022, 0.058), (0.046, 0.064), (0.07, 0.046), (0.082, 0.02), (0.082, -0.026), (0.066, -0.052), (0.026, -0.068), (-0.024, -0.068)], *span(s, 0.058, 0.07), far=False)
    d.plate("head", "knot", "hull-lift", [(0.075, 0.03), (0.075, 0.09), (0.1, 0.106), (0.125, 0.106), (0.144, 0.085), (0.144, 0.045), (0.124, 0.026)], -0.04, 0.04)
    d.plate("head", "knot-light", "cyan", box(0.1, 0.106, 0.125, 0.112), -0.014, 0.014, mat="hair")
    d.plate("head", "visor", "cyan", [(0.0, -0.115), (0.0, -0.05), (0.045, -0.035), (0.055, -0.06), (0.055, -0.113)], -0.072, 0.072)
    d.plate("work", "work", "holo", box(-0.004, -0.05, 0.146, 0.05, 0.012), -0.003, 0.003, hatch="scanline")
    d.tube("yarn-ball", "orb", "holo", [(0.0, 0.012), (0.04, 0.05), (0.054, 0.05), (0.094, 0.012)], role="body")
    d.tube("yarn-ball", "orb-belt", "cyan", [(0.04, 0.052), (0.054, 0.052)])
    d.tube("torso", "companion", "holo", [(0.33, 0.01), (0.362, 0.03), (0.372, 0.03), (0.404, 0.01)], at=(0.08, 0.19), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.361, 0.032), (0.373, 0.032)], at=(0.08, 0.19), far=False)
    d.decide(
        essence=("A seated elder in a plated cardigan suit weaving a hologram: thigh shells with raised plates, greaves with a cyan shin light, shoes on magenta soles, a waist ring under a glowing seam, a chest shell with breast plate, magenta chevron and cyan button seam, pauldrons, gauntlets with a cyan cuff light, flat hands of palm, thumb, index and finger block, a three-tier helmet with a top knot and a cyan visor for the glasses, two light needles, a scan-lined hologram pane as the knitting and a hologram orb with a cyan belt as the yarn ball; the bench is two strut frames with hovering cyan light bars, a chamfered seat slab with a cyan edge light and a split back shield with a lit slot; a companion shard hovers at the left shoulder.", "Eine sitzende ältere Person im Platten-Strickjackenanzug, die ein Hologramm webt: Oberschenkelschalen mit erhabenen Platten, Beinschienen mit cyanfarbenem Schienbeinlicht, Schuhe auf magentafarbenen Sohlen, ein Taillenring unter leuchtender Fuge, eine Brustschale mit Brustplatte, magentafarbenem Winkel und cyanfarbener Knopffuge, Schulterstücke, Stulpen mit cyanfarbenem Manschettenlicht, flache Hände aus Handfläche, Daumen, Zeigefinger und Fingerblock, ein dreistufiger Helm mit Dutt und cyanfarbenem Visier für die Brille, zwei Lichtnadeln, eine Hologrammscheibe mit Abtastzeilen als Strickzeug und eine Hologrammkugel mit cyanfarbenem Gürtel als Wollknäuel; die Bank besteht aus zwei Strebenrahmen mit schwebenden cyanfarbenen Lichtbalken, einer gefasten Sitzplatte mit cyanfarbenem Kantenlicht und einem geteilten Rückenschild mit leuchtendem Schlitz; ein Begleitsplitter schwebt an der linken Schulter."),
        proportions=("Seated height 1.29 m, bench 1.20 m wide and 0.85 m high with the seat at 0.40 m, the figure 0.36 m over the pauldrons; hip, knee, ankle, shoulder, elbow, wrist and the needle and work bones are the measured ones, so standing up and every stitch move on the same pivots.", "Sitzhöhe 1,29 m, Bank 1,20 m breit und 0,85 m hoch mit dem Sitz auf 0,40 m, die Figur 0,36 m über die Schulterstücke; Hüfte, Knie, Knöchel, Schulter, Ellbogen, Handgelenk sowie Nadel- und Strickzeugknochen sind die gemessenen, sodass Aufstehen und jede Masche um dieselben Punkte bewegen."),
        simplified=("Cardigan and trousers are suit plates, the hair bun is a top knot with a light, the glasses are the visor, the bench slats are one seat slab and two back plates, post, leg and rail of a bench side are one frame plate, the stretcher is a light bar, the yarn ball is an orb, the knitting a pane.", "Strickjacke und Hose sind Anzugplatten, der Dutt ist ein Knoten mit Licht, die Brille ist das Visier, die Banklatten sind eine Sitzplatte und zwei Rückenplatten, Pfosten, Bein und Zarge einer Bankseite sind eine Rahmenplatte, die Strebe ist ein Lichtbalken, das Wollknäuel ist eine Kugel, das Strickzeug eine Scheibe."),
        omitted=("Face, ears, single fingers, laces, bolts, the yarn strand, folds.", "Gesicht, Ohren, einzelne Finger, Schnürsenkel, Schrauben, der Wollfaden, Falten."))


def scale100():
    d = F.at(100)
    for side, s in SIDES:
        d.plate(f"frame-{side}", f"frame-{side}", "hull-deep", FRAME, -0.024, 0.024, far=s > 0)
        d.plate(f"frame-{side}", f"light-bar-{side}", "cyan", box(0.15, -0.37, 0.19, -0.075), -0.0125, 0.0125, far=s > 0)
    d.plate("frame-l", "tie", "hull-deep", box(0.14, -0.23, 0.2, -0.17), TIE + 0.024, -0.024, far=False)
    d.plate("seat", "seat", "hull", box(0, -0.04, 0.418, 0, (0, 0.02, 0, 0)), -0.76, 0.44)
    d.plate("seat", "seat-light", "cyan", box(0.413, -0.02, 0.438, 0), -0.75, 0.43)
    d.plate("backrest", "back-lower", "hull", box(0, -0.03, 0.13, 0), -0.76, 0.44)
    d.plate("backrest", "back-upper", "hull", box(0.16, -0.03, 0.29, 0), -0.76, 0.44)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.078), (0.05, 0.086), (0.38, 0.072), (0.45, 0.058)])
        d.plate(K, f"shank-{side}", "hull", [(-0.036, -0.05), (-0.036, 0.04), (-0.014, 0.06), (0.04, 0.058), (0.3, 0.048), (0.39, 0.04), (0.39, -0.042), (0.3, -0.052), (0.12, -0.069)], -0.055, 0.055)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.1, 0.054), (0.1, 0.072), (0.3, 0.064), (0.3, 0.046)], -0.014, 0.014)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.33, 0), (0.53, 0), (0.53, 0.045), (0.46, 0.105), (0.36, 0.118), (0.33, 0.095)]), -0.049, 0.049)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.52, 0), (0.571, 0), (0.591, 0.02), (0.591, 0.036), (0.52, 0.05)]), -0.049, 0.049)
        d.tube(A, f"arm-{side}", "hull", [(-0.044, 0.032), (-0.018, 0.054), (0.04, 0.054), (0.08, 0.048), (0.3, 0.04)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.034), (0.06, 0.042), (0.2, 0.038)])
        d.tube(Fa, f"cuff-light-{side}", "cyan", [(0.2, 0.042), (0.23, 0.04)])
        d.slab(H, f"hand-{side}", "hull-deep", mw(s, [(-0.006, -0.042), (-0.006, 0.04), (0.15, 0.036), (0.17, 0.016), (0.17, -0.034), (0.09, -0.05)]), -0.016, 0.016)
        d.plate(f"needle-{side}", f"needle-{side}", "cyan", box(-0.164, -0.01, 0.139, 0.01), -0.01, 0.01, far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.084, 0.15), (-0.03, 0.195), (0.12, 0.19)]), -0.105, 0.12)
    d.slab("lumbar", "waist", "hull", sym([(-0.059, 0.19), (0.0, 0.182), (0.1, 0.176), (0.155, 0.18)]), -0.15, 0.095)
    d.slab("lumbar", "waist-seam", "cyan", box(0.155, -0.172, 0.18, 0.172), -0.142, 0.087)
    d.slab("torso", "chest", "hull", sym([(0.018, 0.172), (0.14, 0.179), (0.23, 0.179), (0.27, 0.15), (0.294, 0.09)]), -0.168, 0.089)
    d.slab("torso", "chevron", "magenta", [(0.17, -0.065), (0.12, 0), (0.17, 0.065), (0.204, 0.065), (0.154, 0), (0.204, -0.065)], -0.182, -0.168)
    d.slab("torso", "spine-light", "cyan", box(0.07, -0.018, 0.23, 0.018), 0.089, 0.1)
    d.plate("neck", "collar", "hull", [(-0.048, -0.093), (-0.048, 0.084), (0.03, 0.084), (0.11, 0.045), (0.11, -0.055), (0.046, -0.08)], -0.096, 0.096, mat="wool-cardigan")
    d.plate("head", "helmet", "hull-lift", [(-0.088, -0.06), (-0.088, 0.04), (-0.045, 0.09), (0.07, 0.098), (0.105, 0.07), (0.124, 0.03), (0.124, -0.04), (0.1, -0.085), (0.04, -0.11), (-0.04, -0.11)], -0.044, 0.044)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", [(-0.066, -0.046), (-0.066, 0.032), (-0.032, 0.07), (0.056, 0.078), (0.084, 0.056), (0.1, 0.024), (0.1, -0.032), (0.08, -0.064), (0.03, -0.086), (-0.03, -0.086)], *span(s, 0.044, 0.07), far=False)
    d.plate("head", "knot", "hull-lift", [(0.075, 0.03), (0.075, 0.086), (0.095, 0.106), (0.124, 0.106), (0.144, 0.086), (0.144, 0.046), (0.124, 0.026)], -0.04, 0.04)
    d.plate("head", "visor", "cyan", [(0.0, -0.116), (0.0, -0.05), (0.045, -0.035), (0.057, -0.06), (0.057, -0.114)], -0.074, 0.074)
    d.plate("work", "work", "holo", box(-0.004, -0.05, 0.146, 0.05, 0.02), -0.004, 0.004)
    d.tube("yarn-ball", "orb", "holo", [(0.0, 0.014), (0.04, 0.05), (0.054, 0.05), (0.094, 0.014)], role="body")
    d.tube("torso", "companion", "holo", [(0.325, 0.012), (0.362, 0.034), (0.372, 0.034), (0.409, 0.012)], at=(0.08, 0.19), role="body", far=False)
    d.decide(
        essence=("Panel level: a seated elder in a plated suit of one shell per body part, weaving a hologram pane on two light needles from a hologram orb: thigh shells, greaves with a shin light, shoes with toe caps, a waist shell under a cyan seam, a chest shell with the magenta chevron and a cyan spine light, arm shells, gauntlets with a cuff light, flat wedge hands, a collar, a two-tier helmet with top knot and cyan visor; the bench is two strut frames with hovering cyan light bars, a seat slab with a cyan edge light and a back shield split by an open seam; the companion shard hovers at the left shoulder.", "Paneelstufe: eine sitzende ältere Person im Plattenanzug mit einer Schale je Körperteil, die an zwei Lichtnadeln aus einer Hologrammkugel eine Hologrammscheibe webt: Oberschenkelschalen, Beinschienen mit Schienbeinlicht, Schuhe mit Zehenkappen, eine Taillenschale unter cyanfarbener Fuge, eine Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Armschalen, Stulpen mit Manschettenlicht, flache Keilhände, ein Kragen, ein zweistufiger Helm mit Dutt und cyanfarbenem Visier; die Bank besteht aus zwei Strebenrahmen mit schwebenden cyanfarbenen Lichtbalken, einer Sitzplatte mit cyanfarbenem Kantenlicht und einem durch eine offene Fuge geteilten Rückenschild; der Begleitsplitter schwebt an der linken Schulter."),
        proportions=("Seated height 1.29 m, bench 1.20 m wide and 0.85 m high; struts of 0.05 m, light strips of 0.025 m, the needles widened to 0.02 m, the open seam of the back 0.03 m.", "Sitzhöhe 1,29 m, Bank 1,20 m breit und 0,85 m hoch; Streben von 0,05 m, Lichtstreifen von 0,025 m, die Nadeln auf 0,02 m verbreitert, die offene Fuge der Lehne 0,03 m."),
        simplified=("Knee plate and greave are one shell, pauldron and arm are one shell, the breast plate is part of the chest shell, neck and collar are one plate, the hand with its fingers and thumb is one flat wedge, the pane is plain.", "Knieplatte und Beinschiene sind eine Schale, Schulterstück und Arm sind eine Schale, die Brustplatte gehört zur Brustschale, Hals und Kragen sind eine Platte, die Hand mit Fingern und Daumen ist ein flacher Keil, die Scheibe ist glatt."),
        omitted=("Fingers, magenta soles and comm nodes, button seam, thigh plates, hinge pins, the light of the back slot and of the top knot, the belt of the orb, the eye of the shard, the third helmet tier.", "Finger, magentafarbene Sohlen und Funkknoten, Knopffuge, Oberschenkelplatten, Gelenkbolzen, das Licht des Lehnenschlitzes und des Dutts, der Gürtel der Kugel, das Auge des Splitters, die dritte Helmstufe."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        d.plate(f"frame-{side}", f"frame-{side}", "hull-deep", [(0, -0.05), (0, 0.073), (0.85, 0.073), (0.85, -0.05), (0.398, -0.05), (0.398, -0.465), (0, -0.465), (0, -0.395), (0.279, -0.395), (0.279, -0.05)], -0.025, 0.025, far=False)
    d.plate("seat", "seat", "hull", box(0, -0.05, 0.43, 0), -0.76, 0.44)
    d.plate("backrest", "back", "hull", box(0, -0.04, 0.29, 0), -0.76, 0.44)
    for side, s in SIDES:
        T, K, Ft, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.084), (0.45, 0.062)])
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.036, -0.06), (-0.036, 0.058), (0.39, 0.042), (0.39, -0.044), (0.12, -0.069)], -0.056, 0.056)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.33, 0), (0.589, 0), (0.589, 0.036), (0.46, 0.112), (0.33, 0.112)]), -0.049, 0.049)
        d.tube(A, f"arm-{side}", "hull", [(-0.044, 0.053), (0.08, 0.051), (0.3, 0.042)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.04), (0.235, 0.036)])
        d.slab(H, f"hand-{side}", "hull-deep", box(-0.006, -0.045, 0.165, 0.045, 0.02), -0.025, 0.025)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.084, 0.155), (-0.044, 0.195), (0.09, 0.19)]), -0.105, 0.12)
    d.slab("lumbar", "waist", "hull", sym([(-0.059, 0.19), (0.13, 0.18)]), -0.15, 0.097)
    d.slab("lumbar", "belt", "cyan", box(0.13, -0.174, 0.18, 0.174), -0.142, 0.089)
    d.slab("torso", "chest", "hull", sym([(0.018, 0.172), (0.2, 0.179), (0.294, 0.09)]), -0.168, 0.089)
    d.slab("torso", "chest-node", "magenta", octa(0.15, 0, 0.032), -0.192, -0.168)
    d.plate("neck", "collar", "hull-deep", box(-0.048, -0.09, 0.11, 0.08, (0, 0, 0.04, 0)), -0.09, 0.09, mat="wool-cardigan")
    d.plate("head", "helmet", "hull-lift", [(-0.088, -0.06), (-0.088, 0.04), (-0.04, 0.09), (0.1, 0.106), (0.144, 0.066), (0.144, 0.0), (0.104, -0.07), (0.064, -0.11), (-0.04, -0.11)], -0.07, 0.07)
    d.plate("head", "visor", "cyan", box(0.0, -0.117, 0.056, -0.05), -0.075, 0.075)
    d.plate("work", "work", "holo", box(-0.004, -0.06, 0.146, 0.06), -0.01, 0.01, role="body")
    d.tube("yarn-ball", "orb", "holo", [(0.0, 0.02), (0.047, 0.05), (0.094, 0.02)], role="body")
    d.tube("torso", "companion", "holo", [(0.32, 0.015), (0.365, 0.04), (0.41, 0.015)], at=(0.08, 0.19), role="body", far=False)
    d.decide(
        essence=("Module level: a seated elder of one module per rigid group on a bench of two dark frames, a seat slab and a back shield: thigh, shank and shoe modules, a pelvis module, a waist and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and hand modules, a collar, a helmet with top knot and cyan visor band, a hologram pane as the knitting, a hologram orb as the yarn and the companion shard hovering at the shoulder.", "Modulstufe: eine sitzende ältere Person aus einem Modul je starrer Gruppe auf einer Bank aus zwei dunklen Rahmen, einer Sitzplatte und einem Rückenschild: Oberschenkel-, Unterschenkel- und Schuhmodule, ein Beckenmodul, ein Taillen- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Kragen, ein Helm mit Dutt und cyanfarbenem Visierband, eine Hologrammscheibe als Strickzeug, eine Hologrammkugel als Wolle und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Seated height 1.29 m, bench 1.20 m wide and 0.85 m high; struts of 0.05 m, light bands of 0.05 m, chamfers of 0.04 m, the node 0.064 m, the shard 0.08 m.", "Sitzhöhe 1,29 m, Bank 1,20 m breit und 0,85 m hoch; Streben von 0,05 m, Lichtbänder von 0,05 m, Fasen von 0,04 m, der Knoten 0,064 m, der Splitter 0,08 m."),
        simplified=("Helmet and top knot are one plate, shoe and toe cap are one plate, the back shield is one plate, the trunk is two wedges, the chevron is a node, the pane is thickened to 0.02 m.", "Helm und Dutt sind eine Platte, Schuh und Zehenkappe sind eine Platte, der Rückenschild ist eine Platte, der Rumpf besteht aus zwei Keilen, der Winkel ist ein Knoten, die Scheibe ist auf 0,02 m verdickt."),
        omitted=("Needles, light bars, bench tie, seat edge light, shin, spine and cuff lights, helmet tiers, everything the panel level already left out.", "Nadeln, Lichtbalken, Bankverbinder, Sitzkantenlicht, Schienbein-, Rücken- und Manschettenlichter, Helmstufen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        d.plate(f"frame-{side}", f"frame-{side}", "hull-deep", [(0, -0.05), (0, 0.088), (0.85, 0.088), (0.85, -0.05), (0.398, -0.05), (0.398, -0.465), (0, -0.465), (0, -0.34), (0.279, -0.34), (0.279, -0.05)], -0.03, 0.03)
    d.plate("seat", "seat", "hull", box(0, -0.075, 0.43, 0), -0.76, 0.44)
    d.plate("backrest", "back", "hull", box(0, -0.06, 0.29, 0), -0.76, 0.44)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.082), (0.45, 0.066)])
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.036, 0.0625), (0.39, 0.0625)], ls=0.9)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.33, 0), (0.587, 0), (0.587, 0.036), (0.46, 0.112), (0.33, 0.112)]), -0.05, 0.05)
        d.tube(A, f"arm-{side}", "hull", [(-0.044, 0.0625), (0.3, 0.0625)], ls=0.85)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.38, 0.0625)], ls=0.7)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.084, -0.195, 0.123, 0.195), -0.107, 0.123)
    d.slab("torso", "trunk", "hull", sym([(-0.18, 0.165), (0.2, 0.179), (0.31, 0.09)]), -0.168, 0.089)
    d.plate("head", "helmet", "hull", box(-0.09, -0.11, 0.144, 0.106, 0.06), -0.07, 0.07)
    d.plate("head", "visor", "cyan", box(-0.03, -0.117, 0.07, -0.02), -0.076, 0.076)
    d.decide(
        essence=("Glyph level: a seated figure, a helmet octagon with a cyan visor band over a V trunk wedge, thigh plates lying forward over shank and shoe plates, arm plates, on a bench of two dark frames, a seat slab and a back shield.", "Glyphenstufe: eine sitzende Figur, ein Helmachteck mit cyanfarbenem Visierband über einem V-Rumpfkeil, nach vorn liegende Oberschenkelplatten über Unterschenkel- und Schuhplatten, Armplatten, auf einer Bank aus zwei dunklen Rahmen, einer Sitzplatte und einem Rückenschild."),
        proportions=("Seated height 1.29 m, bench 1.20 m wide and 0.85 m high; limb plates of 0.125 m, bench slabs thickened to 0.06 and 0.075 m, the visor band 0.1 m high.", "Sitzhöhe 1,29 m, Bank 1,20 m breit und 0,85 m hoch; Gliedplatten von 0,125 m, Bankplatten auf 0,06 und 0,075 m verdickt, das Visierband 0,1 m hoch."),
        simplified=("Trunk, waist and collar are one wedge, each hand is part of its forearm plate, shoe and toe are one plate, helmet and top knot are one octagon, far limbs are as light as near ones.", "Rumpf, Taille und Kragen sind ein Keil, jede Hand gehört zur Unterarmplatte, Schuh und Zehe sind eine Platte, Helm und Dutt sind ein Achteck, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, knitting pane, yarn orb, needles, belt, every light under 0.125 m.", "Magenta, Begleitsplitter, Strickscheibe, Wollkugel, Nadeln, Gürtel, jedes Licht unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the bench hangs on its frame, seat and backrest bones, needles, knitting and yarn on their own bones.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; die Bank hängt an ihren Rahmen-, Sitz- und Lehnenknochen, Nadeln, Strickzeug und Wolle an eigenen Knochen."))
