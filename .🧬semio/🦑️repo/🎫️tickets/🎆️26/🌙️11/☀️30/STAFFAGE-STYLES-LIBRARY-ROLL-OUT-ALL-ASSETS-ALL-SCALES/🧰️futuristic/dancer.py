"""🩰️ The dancer, handcrafted futuristic at every scale: a slim kinetic suit of light plates over a dark under-suit, a helmet with a cyan visor under a cyan halo band, a magenta chest chevron, an arm display on the left upper arm and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/dancer", {"hull-deep": "nylon-clothing", "hull": "nylon-clothing", "hull-lift": "nylon-clothing", "visor": "nylon-clothing", "holo": "nylon-clothing", "cyan": "nylon-clothing", "magenta": "nylon-clothing", "glow": "nylon-clothing"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"shank": "skin", "forearm": "skin", "hand": "skin", "fingers": "skin", "foot": "leather-shoe", "toe": "leather-shoe"}.items()}, "head": "hair", "neck": "skin"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H, Fi = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand", "fingers"))
        d.tube(T, f"hip-{side}", "hull", [(-0.03, 0.088), (0.02, 0.106), (0.15, 0.1), (0.175, 0.084)], ls=0.9)
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.175, 0.09), (0.4, 0.074), (0.485, 0.058)], ls=0.9, mat="skin")
        d.plate(T, f"thigh-plate-{side}", "hull-lift", [(0.2, 0.066), (0.2, 0.104), (0.42, 0.083), (0.42, 0.052)], -0.04, 0.04, mat="skin")
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.044), -0.05, 0.05)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.038, 0.03), (-0.038, 0.05), (-0.024, 0.064), (0.014, 0.064), (0.03, 0.045), (0.014, 0.03)], -0.03, 0.03)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.076), (0.03, 0.054), (0.1, 0.06), (0.38, 0.044), (0.398, 0.03), (0.398, -0.038), (0.38, -0.05), (0.13, -0.081)], -0.056, 0.056)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.12, 0.059), (0.12, 0.071), (0.34, 0.058), (0.34, 0.046)], -0.012, 0.012)
        d.tube(K, f"ankle-{side}", "hull-deep", [(0.392, 0.043), (0.456, 0.041)], mat="cotton-clothing")
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.068), (-0.076, -0.012), (-0.056, 0.006), (0.06, 0.006), (0.138, -0.036), (0.138, -0.068)], -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", box(-0.078, -0.083, 0.138, -0.068), -0.053, 0.053)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0.015), (-0.004, 0.047), (0.05, 0.044), (0.085, 0.03), (0.089, 0.015)], -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", box(-0.004, 0, 0.089, 0.015), -0.053, 0.053)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.031, 0.03), (-0.008, 0.06), (0.05, 0.06), (0.081, 0.038)])
        d.tube(A, f"sleeve-{side}", "hull", [(0.067, 0.055), (0.149, 0.053)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.149, 0.047), (0.33, 0.042), (0.352, 0.03)], mat="skin")
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.032), -0.036, 0.036)
        d.tube(Fa, f"bracer-{side}", "hull-lift", [(0.02, 0.039), (0.07, 0.047), (0.22, 0.04), (0.245, 0.03)])
        d.tube(Fa, f"bracer-light-{side}", "cyan", [(0.09, 0.0495), (0.115, 0.0485)])
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.245, 0.027), (0.274, 0.026)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.04), (-0.008, 0.036), (0.06, 0.04), (0.102, 0.034), (0.102, -0.036), (0.06, -0.042)], -0.018, 0.018)
        d.plate(H, f"thumb-{side}", "hull", [(0.008, 0.034), (0.03, 0.052), (0.108, 0.05), (0.108, 0.032), (0.06, 0.036)], *span(s, -0.036, -0.014))
        d.slab(Fi, f"fingers-{side}", "hull", mw(s, [(-0.009, -0.036), (-0.009, 0.019), (0.066, 0.019), (0.066, -0.016), (0.052, -0.036)]), -0.024, 0.008)
        d.slab(Fi, f"index-{side}", "hull", mw(s, [(-0.009, 0.022), (-0.009, 0.039), (0.058, 0.039), (0.064, 0.03), (0.064, 0.022)]), -0.024, 0.008)
        d.plate("head", f"comm-{side}", "magenta", F.sag("head", octa(-0.052, 0.752, 0.02)), *span(s, 0.078, 0.087))
        d.slab("chest", f"chest-seam-{side}", "cyan", mw(s, [(0.06, 0.07), (0.06, 0.084), (0.2, 0.084), (0.262, 0.123), (0.262, 0.109), (0.205, 0.07)]), -0.187, -0.181)
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.105), (-0.04, 0.168), (0.055, 0.166)]), -0.104, 0.158)
    d.slab("pelvis", "belt", "cyan", box(0.055, -0.158, 0.068, 0.158), -0.105, 0.122)
    d.slab("pelvis", "hem", "hull", sym([(0.068, 0.166), (0.186, 0.164)]), -0.114, 0.128)
    d.slab("torso", "waist", "hull", sym([(0.0, 0.16), (0.1, 0.152), (0.19, 0.162)]), -0.172, 0.08)
    d.slab("torso", "waist-seam", "cyan", box(0.19, -0.152, 0.205, 0.152), -0.164, 0.074)
    d.slab("torso", "waist-core", "hull-deep", box(0.02, -0.14, 0.215, 0.14), -0.15, 0.066)
    d.slab("chest", "chest", "hull", sym([(0.012, 0.165), (0.12, 0.186), (0.24, 0.186), (0.285, 0.15), (0.306, 0.09)]), -0.165, 0.085)
    d.slab("chest", "breast", "hull-lift", sym([(0.05, 0.13), (0.1, 0.15), (0.22, 0.15), (0.262, 0.11), (0.28, 0.05)]), -0.181, -0.165)
    d.slab("chest", "chevron", "magenta", [(0.15, -0.06), (0.105, 0), (0.15, 0.06), (0.176, 0.06), (0.131, 0), (0.176, -0.06)], -0.188, -0.181)
    d.slab("chest", "spine-light", "cyan", box(0.08, -0.02, 0.22, 0.02), 0.085, 0.092)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.06), (-0.03, 0.045), (0.1, 0.04), (0.1, -0.05)], -0.05, 0.05)
    helmet = [(-0.06, 0.628), (0.04, 0.628), (0.085, 0.67), (0.085, 0.775), (0.065, 0.825), (0.02, 0.869), (-0.085, 0.869), (-0.137, 0.82), (-0.137, 0.7)]
    cheek = [(-0.052, 0.652), (0.032, 0.652), (0.07, 0.688), (0.07, 0.768), (0.052, 0.808), (0.012, 0.846), (-0.08, 0.846), (-0.12, 0.808), (-0.12, 0.71)]
    ear = [(-0.042, 0.682), (0.022, 0.682), (0.05, 0.708), (0.05, 0.76), (0.036, 0.79), (0.004, 0.82), (-0.074, 0.82), (-0.1, 0.794), (-0.1, 0.722)]
    d.plate("head", "helmet", "hull-lift", F.sag("head", helmet), -0.048, 0.048)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", cheek), *span(s, 0.048, 0.066), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", F.sag("head", ear), *span(s, 0.066, 0.078), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(-0.01, 0.722), (0.089, 0.708), (0.089, 0.762), (0.07, 0.792), (0.005, 0.792)]), -0.08, 0.08, mat="skin")
    d.bar("head", "halo", "cyan", octa(-0.022, 0, 0.115, 0.084), 0.1, 0.113, mat="nylon-clothing")
    d.tube("upper-arm-l", "armband", "hull-lift", [(0.187, 0.056), (0.244, 0.056)], far=False)
    d.plate("upper-arm-l", "arm-display", "holo", box(0.155, -0.03, 0.278, 0.038, 0.012), 0.05, 0.061, role="body", far=False)
    d.plate("upper-arm-l", "arm-display-light", "cyan", box(0.17, -0.016, 0.184, 0.024), 0.061, 0.064, far=False)
    d.tube("chest", "companion", "holo", [(0.42, 0.01), (0.452, 0.03), (0.462, 0.03), (0.494, 0.01)], at=(0.07, 0.165), role="body", far=False)
    d.tube("chest", "companion-eye", "magenta", [(0.451, 0.032), (0.463, 0.032)], at=(0.07, 0.165), far=False)
    d.decide(
        essence=("A dancer in a slim kinetic suit: hip shells and raised thigh plates over a dark under-suit, knee plates, greaves with a cyan shin light, ankle cuffs and shoes on magenta soles, short shorts under a glowing belt, a hem ring, a waist ring and a chest shell with a breast plate, a magenta chevron and two cyan seams, small pauldrons, short sleeves, bracers with a cyan band, hands of palm, thumb, index and finger block, a three-tier helmet with a cyan visor under a cyan halo band, an arm display on the left upper arm and a companion shard hovering at the left shoulder.", "Eine Tänzerin im schlanken Bewegungsanzug: Hüftschalen und erhabene Oberschenkelplatten über dunklem Unteranzug, Knieplatten, Beinschienen mit cyanfarbenem Schienbeinlicht, Knöchelmanschetten und Schuhe auf magentafarbenen Sohlen, kurze Hose unter leuchtendem Gürtel, ein Saumring, ein Taillenring und eine Brustschale mit Brustplatte, magentafarbenem Winkel und zwei cyanfarbenen Fugen, kleine Schulterstücke, kurze Ärmel, Armschienen mit Cyanband, Hände aus Handfläche, Daumen, Zeigefinger und Fingerblock, ein dreistufiger Helm mit cyanfarbenem Visier unter einem cyanfarbenen Haloband, eine Armanzeige am linken Oberarm und ein Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the pauldrons, slim limbs of 0.08 to 0.2 m; every joint is the measured pivot, so arabesque, relevé and pirouette turn about the same points; straight edges, 45° chamfers, octagonal limbs.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schulterstücke, schlanke Glieder von 0,08 bis 0,2 m; jedes Gelenk ist der gemessene Drehpunkt, sodass Arabesque, Relevé und Pirouette um dieselben Punkte drehen; gerade Kanten, 45°-Fasen, achteckige Glieder."),
        simplified=("Shirt and shorts are suit plates, bare skin is the dark under-suit with raised plates, the headband is a halo band, the armband with its pouch is an arm display, the four fingers are an index and a block on the finger bone, hair and face are the helmet.", "Shirt und Hose sind Anzugplatten, nackte Haut ist der dunkle Unteranzug mit erhabenen Platten, das Stirnband ist ein Haloband, das Armband mit Tasche ist eine Armanzeige, die vier Finger sind ein Zeigefinger und ein Block am Fingerknochen, Haar und Gesicht sind der Helm."),
        omitted=("Face, ears, hair, finger joints, collar, sock ribs, laces.", "Gesicht, Ohren, Haar, Fingergelenke, Kragen, Sockenrippen, Schnürsenkel."))


def scale100():
    d = F.at(100)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"hip-{side}", "hull", [(-0.03, 0.088), (0.02, 0.106), (0.15, 0.1), (0.175, 0.084)], ls=0.9)
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.175, 0.092), (0.4, 0.076), (0.485, 0.06)], ls=0.9, mat="skin")
        d.plate(K, f"shank-{side}", "hull", [(-0.03, -0.07), (-0.03, 0.04), (-0.005, 0.064), (0.1, 0.062), (0.4, 0.042), (0.455, 0.042), (0.455, -0.042), (0.38, -0.05), (0.13, -0.081)], -0.057, 0.057)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.12, 0.06), (0.12, 0.078), (0.34, 0.066), (0.34, 0.048)], -0.014, 0.014)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, -0.014), (-0.056, 0.006), (0.06, 0.006), (0.138, -0.036), (0.138, -0.083)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0), (-0.004, 0.047), (0.05, 0.047), (0.089, 0.02), (0.089, 0)], -0.052, 0.052)
        d.tube(A, f"shoulder-{side}", "hull", [(-0.031, 0.036), (-0.01, 0.06), (0.12, 0.058), (0.149, 0.05)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.149, 0.047), (0.352, 0.04)], mat="skin")
        d.tube(Fa, f"bracer-{side}", "hull-lift", [(-0.02, 0.036), (0.06, 0.048), (0.274, 0.036)])
        d.tube(Fa, f"bracer-light-{side}", "cyan", [(0.085, 0.052), (0.115, 0.05)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.04), (-0.008, 0.04), (0.1, 0.04), (0.158, 0.012), (0.158, -0.02), (0.1, -0.042)], -0.02, 0.02)
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.11), (-0.04, 0.168), (0.07, 0.166)]), -0.104, 0.158)
    d.slab("pelvis", "belt", "cyan", box(0.07, -0.16, 0.095, 0.16), -0.108, 0.124)
    d.slab("pelvis", "hem", "hull", sym([(0.095, 0.166), (0.186, 0.164)]), -0.114, 0.128)
    d.slab("torso", "waist", "hull", sym([(0.0, 0.16), (0.1, 0.152), (0.205, 0.164)]), -0.172, 0.08)
    d.slab("chest", "chest", "hull", sym([(0.0, 0.166), (0.12, 0.186), (0.24, 0.186), (0.285, 0.15), (0.306, 0.09)]), -0.181, 0.087)
    d.slab("chest", "chevron", "magenta", [(0.15, -0.07), (0.098, 0), (0.15, 0.07), (0.186, 0.07), (0.134, 0), (0.186, -0.07)], -0.196, -0.181)
    d.slab("chest", "spine-light", "cyan", box(0.07, -0.02, 0.23, 0.02), 0.087, 0.098)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.06), (-0.03, 0.045), (0.1, 0.04), (0.1, -0.05)], -0.05, 0.05)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.06, 0.628), (0.04, 0.628), (0.085, 0.67), (0.085, 0.775), (0.065, 0.825), (0.02, 0.869), (-0.085, 0.869), (-0.137, 0.82), (-0.137, 0.7)]), -0.05, 0.05)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", [(-0.05, 0.66), (0.03, 0.66), (0.064, 0.694), (0.064, 0.768), (0.046, 0.806), (0.01, 0.84), (-0.078, 0.84), (-0.114, 0.804), (-0.114, 0.712)]), *span(s, 0.05, 0.078), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(-0.01, 0.72), (0.09, 0.706), (0.09, 0.764), (0.07, 0.796), (0.005, 0.796)]), -0.082, 0.082, mat="skin")
    d.bar("head", "halo", "cyan", octa(-0.022, 0, 0.116, 0.088), 0.094, 0.119, mat="nylon-clothing")
    d.tube("upper-arm-l", "armband", "hull-lift", [(0.16, 0.06), (0.27, 0.06)], far=False)
    d.tube("chest", "companion", "holo", [(0.415, 0.012), (0.452, 0.034), (0.462, 0.034), (0.499, 0.012)], at=(0.07, 0.17), role="body", far=False)
    d.decide(
        essence=("Panel level: a dancer in a kinetic suit of one shell per body part: hip shells, dark thighs, greaves with a shin light, shoes with toe caps, shorts under a cyan belt, hem, waist and chest shells with the magenta chevron and a cyan spine light, shoulder shells, dark arms, bracers with a cyan band, wedge hands, a two-tier helmet with a cyan visor under the halo band, the arm module and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Tänzerin im Bewegungsanzug mit einer Schale je Körperteil: Hüftschalen, dunkle Oberschenkel, Beinschienen mit Schienbeinlicht, Schuhe mit Zehenkappen, Hose unter cyanfarbenem Gürtel, Saum-, Taillen- und Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Schulterschalen, dunkle Arme, Armschienen mit Cyanband, Keilhände, ein zweistufiger Helm mit cyanfarbenem Visier unter dem Haloband, das Armmodul und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the shoulders; no plate under 0.06 m, light strips of 0.025 m and more, chamfers of 0.02 m and more.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schultern; keine Platte unter 0,06 m, Lichtstreifen ab 0,025 m, Fasen ab 0,02 m."),
        simplified=("Knee plate, greave and ankle cuff are one shell, pauldron and sleeve are one shell, the breast plate is part of the chest shell, the hand with its fingers is one wedge, the arm display is a plain module.", "Knieplatte, Beinschiene und Knöchelmanschette sind eine Schale, Schulterstück und Ärmel sind eine Schale, die Brustplatte gehört zur Brustschale, die Hand mit ihren Fingern ist ein Keil, die Armanzeige ist ein glattes Modul."),
        omitted=("Fingers and thumb, magenta soles and comm nodes, chest seams, waist seam, thigh plates, hinge pins, the third helmet tier, the eye of the shard.", "Finger und Daumen, magentafarbene Sohlen und Funkknoten, Brustfugen, Taillenfuge, Oberschenkelplatten, Gelenkbolzen, die dritte Helmstufe, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.1), (0.15, 0.1), (0.485, 0.064)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.03, -0.07), (-0.03, 0.062), (0.455, 0.044), (0.455, -0.044), (0.13, -0.081)], -0.058, 0.058)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, 0.004), (0.06, 0.004), (0.138, -0.036), (0.138, -0.083)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0), (-0.004, 0.047), (0.049, 0.047), (0.089, 0.007), (0.089, 0)], -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.031, 0.06), (0.12, 0.058), (0.352, 0.044)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.044), (0.274, 0.04)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.008, -0.042), (-0.008, 0.042), (0.158, 0.03), (0.158, -0.03)], -0.025, 0.025)
    d.slab("pelvis", "shorts", "hull-deep", sym([(-0.118, 0.128), (-0.078, 0.168), (0.135, 0.166)]), -0.104, 0.138)
    d.slab("chest", "waist", "hull", sym([(-0.243, 0.162), (-0.05, 0.16)]), -0.172, 0.082)
    d.slab("chest", "belt", "cyan", box(-0.05, -0.154, 0.0, 0.154), -0.164, 0.076)
    d.slab("chest", "chest", "hull", sym([(0.0, 0.166), (0.12, 0.186), (0.24, 0.186), (0.306, 0.12)]), -0.181, 0.092)
    d.slab("chest", "chest-node", "magenta", octa(0.15, 0, 0.034), -0.21, -0.181)
    d.plate("neck", "neck", "hull-deep", [(-0.03, -0.07), (-0.03, 0.05), (0.1, 0.045), (0.1, -0.06)], -0.06, 0.06)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.06, 0.628), (0.04, 0.628), (0.085, 0.67), (0.085, 0.825), (0.041, 0.869), (-0.09, 0.869), (-0.137, 0.822), (-0.137, 0.7)]), -0.08, 0.08)
    d.plate("head", "visor", "cyan", F.sag("head", box(0.0, 0.716, 0.092, 0.772)), -0.086, 0.086, mat="skin")
    d.tube("chest", "companion", "holo", [(0.41, 0.015), (0.455, 0.04), (0.5, 0.015)], at=(0.07, 0.175), role="body", far=False)
    d.decide(
        essence=("Module level: a dancer of one module per rigid group: thigh, shank, shoe and toe modules, a pelvis module, a waist and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and hand modules, a neck, a helmet with a cyan visor band and the companion shard hovering at the shoulder.", "Modulstufe: eine Tänzerin aus einem Modul je starrer Gruppe: Oberschenkel-, Unterschenkel-, Schuh- und Zehenmodule, ein Beckenmodul, ein Taillen- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Hals, ein Helm mit cyanfarbenem Visierband und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Stature 1.83 m from sole to helmet, 0.46 m over the shoulders; chamfers of 0.04 m, light bands of 0.05 m, the node 0.07 m, the shard 0.08 m; two navy steps and the lit helmet.", "1,83 m von der Sohle bis zum Helm, 0,46 m über die Schultern; Fasen von 0,04 m, Lichtbänder von 0,05 m, der Knoten 0,07 m, der Splitter 0,08 m; zwei Marinestufen und der belichtete Helm."),
        simplified=("Hip shell and thigh are one module, the trunk is two wedges on the chest bone, the toe cap stays a module of its own so the relevé still bends, the helmet is one plate, the chevron is a node.", "Hüftschale und Oberschenkel sind ein Modul, der Rumpf besteht aus zwei Keilen am Brustknochen, die Zehenkappe bleibt ein eigenes Modul, damit das Relevé weiterhin knickt, der Helm ist eine Platte, der Winkel ist ein Knoten."),
        omitted=("Halo band, arm module, shin, spine and bracer lights, helmet tiers, hem ring, everything the panel level already left out.", "Haloband, Armmodul, Schienbein-, Rücken- und Armschienenlichter, Helmstufen, Saumring, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.03, 0.1), (0.485, 0.07)], ls=0.9)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.03, 0.068), (0.455, 0.063)], ls=0.9)
        d.plate(Ft, f"shoe-{side}", "hull-deep", [(-0.076, -0.083), (-0.076, 0.004), (0.06, 0.004), (0.138, -0.036), (0.138, -0.083)], -0.056, 0.056)
        d.plate(To, f"toe-{side}", "hull-deep", box(-0.004, 0, 0.089, 0.047), -0.056, 0.056)
        d.tube(A, f"arm-{side}", "hull", [(-0.031, 0.062), (0.352, 0.062)], ls=0.9)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.40, 0.053)], ls=0.8)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.118, -0.168, 0.135, 0.168), -0.104, 0.138)
    d.slab("chest", "trunk", "hull", sym([(-0.243, 0.15), (0.2, 0.186), (0.34, 0.1)]), -0.181, 0.092)
    d.plate("head", "helmet", "hull", F.sag("head", box(-0.137, 0.628, 0.085, 0.869, 0.07)), -0.08, 0.08)
    d.plate("head", "visor", "cyan", F.sag("head", box(-0.02, 0.695, 0.092, 0.8)), -0.088, 0.088, mat="skin")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a V trunk wedge on a dark pelvis block, two leg plates over dark shanks and shoes, and arm plates.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem V-Rumpfkeil auf dunklem Beckenblock, zwei Beinplatten über dunklen Unterschenkeln und Schuhen sowie Armplatten."),
        proportions=("Stature 1.83 m from sole to helmet, 0.44 m over the shoulders; limb plates of 0.125 m, the visor band 0.105 m high, one chamfer of 0.07 m on the helmet.", "1,83 m von der Sohle bis zum Helm, 0,44 m über die Schultern; Gliedplatten von 0,125 m, das Visierband 0,105 m hoch, eine Fase von 0,07 m am Helm."),
        simplified=("Waist, chest and neck are one wedge, each hand is part of its forearm plate, the toe cap is a plain block so the relevé still bends, far limbs are as light as near ones.", "Taille, Brust und Hals sind ein Keil, jede Hand gehört zur Unterarmplatte, die Zehenkappe ist ein schlichter Block, damit das Relevé weiterhin knickt, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, every strip under 0.125 m, seams.", "Magenta, Begleitsplitter, Gürtel, jeder Streifen unter 0,125 m, Fugen."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings, so every turn of the dance reads right in every view.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen, sodass jede Drehung des Tanzes in jeder Ansicht stimmt."))
