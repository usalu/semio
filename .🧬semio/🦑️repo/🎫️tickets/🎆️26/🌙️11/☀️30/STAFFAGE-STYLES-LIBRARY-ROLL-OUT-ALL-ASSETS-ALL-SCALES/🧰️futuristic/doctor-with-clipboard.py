"""🩺️ The doctor with clipboard, handcrafted futuristic at every scale: a medic in a plated long coat whose skirt panels swing with the thighs, a visor helmet, a magenta chest chevron, a cyan scanner yoke with a white scanner node, a holographic data slate in the right hand and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/doctor-with-clipboard", {"hull-deep": "lab-coat", "hull": "lab-coat", "hull-lift": "lab-coat", "visor": "paper", "holo": "paper", "cyan": "cotton-shirt", "magenta": "cotton-shirt", "glow": "stainless-steel"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"shank": "cotton-chino", "foot": "leather-shoe", "toe": "leather-shoe", "hand": "skin", "thumb-metacarpal": "skin", "index-proximal": "skin", "index-middle": "skin", "middle-proximal": "skin", "middle-middle": "skin"}.items()}, "head": "hair", "neck": "skin", "clipboard": "hardboard"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.03, 0.082), (0.3, 0.07), (0.47, 0.054)], mat="cotton-chino")
        d.plate(T, f"skirt-{side}", "hull", F.sag(T, box(-0.15, 0.575, 0.15, 0.995, 0.026)), *span(s, -0.085, 0.112))
        d.plate(T, f"skirt-panel-{side}", "hull-lift", F.sag(T, [(-0.09, 0.62), (0.105, 0.62), (0.122, 0.64), (0.122, 0.9), (0.095, 0.945), (-0.09, 0.945), (-0.11, 0.92), (-0.11, 0.64)]), *span(s, 0.112, 0.122))
        d.plate(T, f"hem-light-{side}", "cyan", F.sag(T, box(-0.15, 0.558, 0.15, 0.573)), *span(s, -0.08, 0.116))
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.044), -0.046, 0.046)
        d.plate(K, f"shank-{side}", "hull", F.sag(K, [(-0.055, 0.505), (0.05, 0.505), (0.064, 0.44), (0.046, 0.13), (0.03, 0.112), (-0.046, 0.112), (-0.062, 0.128), (-0.076, 0.38), (-0.07, 0.47)]), -0.056, 0.056)
        d.plate(K, f"knee-{side}", "hull-lift", F.sag(K, [(0.03, 0.56), (0.066, 0.54), (0.072, 0.49), (0.056, 0.462), (0.03, 0.472)]), -0.04, 0.04)
        d.plate(K, f"shin-light-{side}", "cyan", F.sag(K, [(0.056, 0.42), (0.07, 0.42), (0.054, 0.17), (0.04, 0.17)]), -0.012, 0.012)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.06, 0.014), (0.168, 0.014), (0.168, 0.046), (0.08, 0.097), (-0.044, 0.097), (-0.06, 0.08)]), -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(-0.063, 0, 0.162, 0.016)), -0.053, 0.053)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.158, 0.014), (0.222, 0.014), (0.234, 0.024), (0.234, 0.034), (0.158, 0.05)]), -0.048, 0.048)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.16, 0, 0.228, 0.014)), -0.051, 0.051)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.036, 0.04), (-0.008, 0.072), (0.056, 0.072), (0.086, 0.042)])
        d.tube(A, f"arm-{side}", "hull", [(0.07, 0.057), (0.3, 0.051), (0.326, 0.036)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.036), -0.042, 0.042)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.018, 0.046), (0.086, 0.057), (0.224, 0.05), (0.244, 0.037)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.108, 0.0595), (0.134, 0.058)])
        d.tube(Fa, f"wrist-{side}", "hull-deep", [(0.244, 0.03), (0.276, 0.028)], mat="skin")
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.004, -0.036), (-0.004, 0.036), (0.06, 0.041), (0.098, 0.037), (0.098, -0.033), (0.068, -0.039)], -0.018, 0.018)
        d.plate(f"thumb-metacarpal-{side}", f"thumb-{side}", "hull", [(0, -0.012), (0, 0.012), (0.05, 0.011), (0.083, 0.008), (0.083, -0.008)], -0.011, 0.011)
        d.plate(f"middle-proximal-{side}", f"fingers-{side}", "hull", [(-0.004, -0.05), (-0.004, 0.011), (0.046, 0.011), (0.046, -0.046)], -0.01, 0.01)
        d.plate(f"middle-middle-{side}", f"fingertips-{side}", "hull", [(0, -0.047), (0, 0.011), (0.03, 0.01), (0.046, 0), (0.036, -0.035), (0.012, -0.047)], -0.01, 0.01)
        d.plate(f"index-proximal-{side}", f"index-{side}", "hull", [(-0.002, -0.01), (-0.002, 0.01), (0.042, 0.009), (0.042, -0.009)], -0.01, 0.01)
        d.plate(f"index-middle-{side}", f"index-tip-{side}", "hull", [(0, -0.009), (0, 0.009), (0.03, 0.007), (0.042, 0), (0.03, -0.006)], -0.01, 0.01)
        d.plate("head", f"comm-{side}", "magenta", F.sag("head", octa(-0.012, 1.69, 0.02)), *span(s, 0.08, 0.089))
        d.slab("torso", f"yoke-{side}", "cyan", [(0.302, s * 0.07), (0.302, s * 0.086), (0.196, s * 0.016), (0.196, 0)][:: s], -0.1465, -0.128)
    d.plate("pelvis", "pelvis", "hull-deep", F.sag("pelvis", box(-0.118, 0.86, 0.112, 0.992, 0.024)), -0.15, 0.15, mat="cotton-chino")
    d.plate("pelvis", "coat-centre", "hull-deep", F.sag("pelvis", box(-0.142, 0.585, 0.142, 0.975, 0.022)), -0.03, 0.03)
    d.slab("lumbar", "waist", "hull", sym([(-0.082, 0.186), (0.05, 0.192), (0.19, 0.184)])[1:-1] + [], -0.134, 0.136)
    d.slab("lumbar", "waist-seam", "cyan", box(0.192, -0.176, 0.204, 0.176), -0.127, 0.129)
    d.slab("lumbar", "waist-core", "hull-deep", box(-0.07, -0.16, 0.215, 0.16), -0.11, 0.112)
    d.slab("torso", "chest", "hull", [(-0.03, -0.184), (-0.03, 0.184), (0.07, 0.206), (0.225, 0.213), (0.278, 0.19), (0.31, 0.118), (0.31, -0.118), (0.278, -0.19), (0.225, -0.213), (0.07, -0.206)], -0.128, 0.138)
    d.slab("torso", "breast", "hull-lift", [(0.0, -0.14), (0.0, 0.14), (0.06, 0.165), (0.2, 0.165), (0.25, 0.135), (0.275, 0.07), (0.275, -0.07), (0.25, -0.135), (0.2, -0.165), (0.06, -0.165)], -0.142, -0.128)
    d.slab("torso", "chevron", "magenta", [(0.118, -0.07), (0.066, 0), (0.118, 0.07), (0.146, 0.07), (0.094, 0), (0.146, -0.07)], -0.149, -0.142)
    d.slab("torso", "scanner", "glow", octa(0.196, 0.008, 0.02), -0.153, -0.142)
    d.plate("torso", "pack", "hull", F.sag("torso", [(-0.15, 1.292), (-0.132, 1.275), (-0.132, 1.5), (-0.15, 1.483)]), -0.1, 0.1)
    d.plate("torso", "spine-light", "cyan", F.sag("torso", box(-0.157, 1.31, -0.15, 1.46)), -0.02, 0.02)
    d.plate("neck", "neck", "hull-deep", F.sag("neck", [(-0.05, 1.5), (0.036, 1.5), (0.062, 1.61), (-0.03, 1.61)]), -0.05, 0.05)
    d.plate("neck", "collar", "hull", F.sag("neck", [(-0.098, 1.47), (0.076, 1.47), (0.096, 1.5), (0.086, 1.562), (-0.084, 1.584), (-0.098, 1.56)]), -0.106, 0.106, mat="lab-coat")
    helmet = [(-0.03, 1.575), (0.09, 1.575), (0.137, 1.62), (0.137, 1.71), (0.115, 1.76), (0.065, 1.804), (-0.04, 1.804), (-0.092, 1.752), (-0.092, 1.64)]
    cheek = [(-0.02, 1.6), (0.08, 1.6), (0.121, 1.64), (0.121, 1.702), (0.1, 1.742), (0.055, 1.78), (-0.035, 1.78), (-0.076, 1.74), (-0.076, 1.65)]
    d.plate("head", "helmet", "hull-lift", F.sag("head", helmet), -0.05, 0.05)
    brow = [(-0.01, 1.63), (0.07, 1.63), (0.1, 1.66), (0.1, 1.7), (0.085, 1.728), (0.045, 1.755), (-0.03, 1.755), (-0.056, 1.728), (-0.056, 1.665)]
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", cheek), *span(s, 0.05, 0.07), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", F.sag("head", brow), *span(s, 0.07, 0.082), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.04, 1.672), (0.141, 1.656), (0.141, 1.712), (0.12, 1.745), (0.055, 1.745)]), -0.084, 0.084, mat="skin")
    d.plate("head", "helmet-crest", "cyan", F.sag("head", [(-0.04, 1.8), (0.065, 1.8), (0.061, 1.81), (-0.037, 1.81)]), -0.007, 0.007)
    d.tube("torso", "companion", "holo", [(0.4, 0.01), (0.434, 0.032), (0.444, 0.032), (0.478, 0.01)], at=(0.113, 0.19), role="body", mat="stainless-steel", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.433, 0.034), (0.445, 0.034)], at=(0.113, 0.19), mat="stainless-steel", far=False)
    d.slab("clipboard", "slate", "hull-deep", box(-0.085, 0.05, 0.235, 0.3, 0.03), -0.003, 0.003)
    d.slab("clipboard", "slate-pane", "holo", box(-0.067, 0.068, 0.217, 0.282, 0.022), 0.003, 0.006, hatch="scanline", mat="paper")
    d.slab("clipboard", "slate-clip", "cyan", box(0.18, 0.125, 0.228, 0.225, 0.012), 0.003, 0.012, mat="stainless-steel")
    for i, (u, w1) in enumerate(((0.12, 0.25), (0.075, 0.2), (0.03, 0.235), (-0.015, 0.16))):
        d.slab("clipboard", f"slate-line-{i}", "cyan", box(u, 0.09, u + 0.014, w1), 0.006, 0.008, mat="paper")
    d.plate("hand-l", "stylus", "cyan", box(0.072, 0.0, 0.086, 0.012), -0.16, -0.01, mat="pen-plastic", far=False)
    d.decide(
        essence=("A medic in a plated long coat: skirt panels with a cyan hem light that swing with the thighs, a waist ring over a glowing belt seam, a chest shell with a raised breast plate, a magenta chevron and a cyan scanner yoke meeting in a white scanner node, octagonal pauldrons, gauntlets with a cyan band, greaves with a shin light, boots on magenta soles, a high collar under a helmet whose face is one cyan visor, a holographic data slate with light lines in the right hand, a light stylus in the left and a companion shard hovering at the left shoulder.", "Eine Medizinerin im Plattenmantel: Schoßplatten mit cyanfarbenem Saumlicht, die mit den Oberschenkeln schwingen, ein Taillenring über leuchtender Gürtelfuge, eine Brustschale mit erhabener Brustplatte, magentafarbenem Winkel und cyanfarbenem Scannerjoch, das in einem weißen Scannerknoten endet, achteckige Schulterstücke, Stulpen mit Cyanband, Beinschienen mit Schienbeinlicht, Stiefel auf magentafarbenen Sohlen, ein hoher Kragen unter einem Helm, dessen Gesicht ein cyanfarbenes Visier ist, eine holografische Datentafel mit Lichtzeilen in der rechten Hand, ein Lichtstift in der linken und ein Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.80 m, 0.53 m over the pauldrons, coat hem at 0.56 m, slate 0.32 m by 0.25 m; hip, knee, ankle, shoulder, elbow and wrist are the measured pivots; every edge is straight, every corner a 45° chamfer, limbs are octagonal.", "Körperhöhe 1,80 m, 0,53 m über die Schulterstücke, Mantelsaum auf 0,56 m, Tafel 0,32 m mal 0,25 m; Hüfte, Knie, Knöchel, Schulter, Ellbogen und Handgelenk sind die gemessenen Drehpunkte; jede Kante ist gerade, jede Ecke eine 45°-Fase, die Glieder sind achteckig."),
        simplified=("Lab coat, pullover and shirt are coat plates; lapels are the breast plate, the stethoscope is the scanner yoke with its node, the clipboard with paper and clip is a slate with a pane, a light bar and four light lines, the pen a light stylus; each hand is a palm, a thumb, an index of two parts and a finger block of two parts.", "Laborkittel, Pullover und Hemd sind Mantelplatten; die Revers sind die Brustplatte, das Stethoskop ist das Scannerjoch mit seinem Knoten, das Klemmbrett mit Papier und Klemme ist eine Tafel mit Scheibe, Lichtbalken und vier Lichtzeilen, der Stift ein Lichtstift; jede Hand ist Handfläche, Daumen, zweiteiliger Zeigefinger und zweiteiliger Fingerblock."),
        omitted=("Face, hair, ears, buttons, pockets, ring and little finger as parts of their own, distal phalanges, socks, folds.", "Gesicht, Haare, Ohren, Knöpfe, Taschen, Ring- und kleiner Finger als eigene Teile, Endglieder, Socken, Falten."))



def scale100():
    d = F.at(100)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.plate(T, f"skirt-{side}", "hull", F.sag(T, box(-0.15, 0.585, 0.15, 0.995, (0, 0, 0.03, 0.03))), *span(s, -0.085, 0.12))
        d.plate(T, f"hem-light-{side}", "cyan", F.sag(T, box(-0.15, 0.558, 0.15, 0.585)), *span(s, -0.083, 0.118))
        d.plate(K, f"shank-{side}", "hull", F.sag(K, [(-0.062, 0.6), (0.056, 0.6), (0.068, 0.45), (0.048, 0.118), (-0.05, 0.118), (-0.078, 0.38)]), -0.058, 0.058)
        d.plate(K, f"knee-{side}", "hull-lift", F.sag(K, [(0.02, 0.57), (0.074, 0.548), (0.078, 0.47), (0.02, 0.45)]), -0.045, 0.045)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.062, 0), (0.168, 0), (0.168, 0.046), (0.082, 0.097), (-0.042, 0.097), (-0.062, 0.077)]), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.158, 0), (0.214, 0), (0.234, 0.02), (0.234, 0.034), (0.158, 0.05)]), -0.05, 0.05)
        d.tube(A, f"arm-{side}", "hull", [(-0.034, 0.046), (-0.004, 0.072), (0.07, 0.072), (0.1, 0.055), (0.328, 0.046)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.0, 0.044), (0.08, 0.058), (0.25, 0.046)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.105, 0.062), (0.135, 0.061)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.004, -0.04), (-0.004, 0.04), (0.1, 0.04), (0.165, 0.008), (0.165, -0.02), (0.1, -0.04)], -0.02, 0.02)
    d.plate("pelvis", "coat-centre", "hull-deep", F.sag("pelvis", box(-0.142, 0.585, 0.142, 0.985, 0.024)), -0.03, 0.03)
    d.slab("pelvis", "waist", "hull", sym([(0.018, 0.186), (0.15, 0.192), (0.291, 0.184)]), -0.134, 0.136)
    d.slab("pelvis", "waist-seam", "cyan", box(0.291, -0.178, 0.316, 0.178), -0.128, 0.13)
    d.slab("torso", "chest", "hull", sym([(0.036, 0.19), (0.1, 0.208), (0.225, 0.213), (0.28, 0.19), (0.31, 0.118)]), -0.142, 0.146)
    d.slab("torso", "chevron", "magenta", [(0.112, -0.08), (0.05, 0), (0.112, 0.08), (0.152, 0.08), (0.09, 0), (0.152, -0.08)], -0.16, -0.142)
    d.slab("torso", "scanner", "glow", octa(0.212, 0, 0.022), -0.16, -0.142)
    d.plate("torso", "spine-light", "cyan", F.sag("torso", box(-0.16, 1.31, -0.146, 1.46)), -0.02, 0.02)
    d.plate("neck", "collar", "hull", F.sag("neck", [(-0.098, 1.47), (0.076, 1.47), (0.096, 1.5), (0.086, 1.565), (-0.084, 1.59), (-0.098, 1.56)]), -0.106, 0.106, mat="lab-coat")
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.03, 1.575), (0.09, 1.575), (0.137, 1.62), (0.137, 1.71), (0.115, 1.76), (0.065, 1.804), (-0.04, 1.804), (-0.092, 1.752), (-0.092, 1.64)]), -0.052, 0.052)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", [(-0.015, 1.61), (0.075, 1.61), (0.112, 1.645), (0.112, 1.705), (0.09, 1.745), (0.05, 1.774), (-0.03, 1.774), (-0.068, 1.736), (-0.068, 1.66)]), *span(s, 0.052, 0.082), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.04, 1.668), (0.142, 1.654), (0.142, 1.714), (0.12, 1.748), (0.055, 1.748)]), -0.086, 0.086, mat="skin")
    d.tube("torso", "companion", "holo", [(0.395, 0.012), (0.434, 0.036), (0.444, 0.036), (0.483, 0.012)], at=(0.11, 0.196), role="body", mat="stainless-steel", far=False)
    d.slab("clipboard", "slate", "hull-deep", box(-0.085, 0.05, 0.235, 0.3, 0.03), -0.003, 0.003)
    d.slab("clipboard", "slate-pane", "holo", box(-0.06, 0.075, 0.17, 0.275, 0.02), 0.003, 0.007, mat="paper")
    d.slab("clipboard", "slate-clip", "cyan", box(0.18, 0.11, 0.228, 0.24), 0.003, 0.014, mat="stainless-steel")
    d.decide(
        essence=("Panel level: a medic in a plated long coat with one shell per body part: skirt panels over a cyan hem band, greaves with a knee plate, boots, a waist shell over a cyan belt seam, a chest shell with the magenta chevron and the white scanner node, a cyan spine light, arm shells with merged pauldrons, gauntlets with a cyan band, wedge hands, a collar, a two-tier helmet with a cyan visor, the data slate with pane and light bar, and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Medizinerin im Plattenmantel mit einer Schale je Körperteil: Schoßplatten über cyanfarbenem Saumband, Beinschienen mit Knieplatte, Stiefel, eine Taillenschale über cyanfarbener Gürtelfuge, eine Brustschale mit magentafarbenem Winkel und weißem Scannerknoten, ein cyanfarbenes Rückenlicht, Armschalen mit eingeschmolzenen Schulterstücken, Stulpen mit Cyanband, Keilhände, ein Kragen, ein zweistufiger Helm mit cyanfarbenem Visier, die Datentafel mit Scheibe und Lichtbalken und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Stature 1.80 m, 0.53 m over the shoulders, hem at 0.56 m, slate 0.32 m by 0.25 m; no plate under 0.06 m, chamfers of 0.02 m and more, light strips of 0.025 m and more.", "Körperhöhe 1,80 m, 0,53 m über die Schultern, Saum auf 0,56 m, Tafel 0,32 m mal 0,25 m; keine Platte unter 0,06 m, Fasen ab 0,02 m, Lichtstreifen ab 0,025 m."),
        simplified=("Pauldron and upper arm are one shell, breast plate and back pack are part of the chest shell, the waist shell hangs on the pelvis, neck and collar are one plate, the hand is one wedge, the slate pane is plain.", "Schulterstück und Oberarm sind eine Schale, Brustplatte und Rückenmodul gehören zur Brustschale, die Taillenschale hängt am Becken, Hals und Kragen sind eine Platte, die Hand ist ein Keil, die Scheibe der Tafel ist glatt."),
        omitted=("Fingers, thumb, stylus, scanner yoke, shin lights, magenta soles and comm nodes, helmet crest, light lines of the slate, the thigh under the coat, hinge pins.", "Finger, Daumen, Lichtstift, Scannerjoch, Schienbeinlichter, magentafarbene Sohlen und Funkknoten, Helmkamm, Lichtzeilen der Tafel, der Oberschenkel unter dem Mantel, Gelenkbolzen."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        T, K, Ft, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand"))
        d.plate(T, f"skirt-{side}", "hull", F.sag(T, box(-0.15, 0.56, 0.15, 0.995, (0, 0, 0.04, 0.04))), *span(s, -0.085, 0.12))
        d.plate(K, f"shank-{side}", "hull-deep", F.sag(K, [(-0.07, 0.6), (0.066, 0.6), (0.05, 0.097), (-0.056, 0.097)]), -0.06, 0.06)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.062, 0), (0.234, 0), (0.234, 0.04), (0.11, 0.1), (-0.062, 0.1)]), -0.052, 0.052)
        d.tube(A, f"arm-{side}", "hull", [(-0.03, 0.07), (0.1, 0.07), (0.33, 0.05)])
        d.tube(Fa, f"forearm-{side}", "hull", [(0.0, 0.05), (0.25, 0.052)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.004, -0.042), (-0.004, 0.042), (0.14, 0.03), (0.14, -0.03)], -0.025, 0.025)
    d.plate("pelvis", "coat-centre", "hull-deep", F.sag("pelvis", box(-0.142, 0.585, 0.142, 0.985)), -0.03, 0.03)
    d.slab("torso", "waist", "hull", sym([(-0.264, 0.186), (-0.03, 0.19)]), -0.136, 0.14)
    d.slab("torso", "belt", "cyan", box(-0.03, -0.184, 0.02, 0.184), -0.13, 0.134)
    d.slab("torso", "chest", "hull", sym([(0.02, 0.19), (0.225, 0.213), (0.31, 0.12)]), -0.142, 0.148)
    d.slab("torso", "chest-node", "magenta", octa(0.165, 0, 0.036), -0.172, -0.142)
    d.plate("neck", "collar", "hull-deep", F.sag("neck", [(-0.098, 1.47), (0.096, 1.47), (0.086, 1.59), (-0.098, 1.59)]), -0.106, 0.106, mat="lab-coat")
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.03, 1.575), (0.09, 1.575), (0.137, 1.62), (0.137, 1.76), (0.093, 1.804), (-0.04, 1.804), (-0.092, 1.752), (-0.092, 1.64)]), -0.082, 0.082)
    d.plate("head", "visor", "cyan", F.sag("head", box(0.05, 1.664, 0.144, 1.722)), -0.09, 0.09, mat="skin")
    d.tube("torso", "companion", "holo", [(0.4, 0.015), (0.445, 0.04), (0.49, 0.015)], at=(0.108, 0.2), role="body", mat="stainless-steel", far=False)
    d.slab("clipboard", "slate", "holo", box(-0.085, 0.05, 0.235, 0.3, 0.04), -0.003, 0.006, role="body")
    d.slab("clipboard", "slate-clip", "cyan", box(0.18, 0.1, 0.235, 0.25), 0.006, 0.014, mat="stainless-steel")
    d.decide(
        essence=("Module level: a coat figure of one module per rigid group: two skirt modules, shank and boot plates, a waist and a chest wedge parted by a cyan belt band, a magenta chest node, arm, forearm and hand modules, a collar, a helmet with a cyan visor band, a hologram slate with a cyan light bar and the companion shard hovering at the shoulder.", "Modulstufe: eine Mantelfigur aus einem Modul je starrer Gruppe: zwei Schoßmodule, Unterschenkel- und Stiefelplatten, ein Taillen- und ein Brustkeil, getrennt durch ein cyanfarbenes Gürtelband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handmodule, ein Kragen, ein Helm mit cyanfarbenem Visierband, eine Hologrammtafel mit cyanfarbenem Lichtbalken und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Stature 1.80 m, 0.53 m over the shoulders, hem at 0.56 m; chamfers of 0.04 m, light bands of 0.05 m, the node 0.07 m, the shard 0.08 m at a gap of 0.06 m and more; two navy steps and the lit helmet.", "Körperhöhe 1,80 m, 0,53 m über die Schultern, Saum auf 0,56 m; Fasen von 0,04 m, Lichtbänder von 0,05 m, der Knoten 0,07 m, der Splitter 0,08 m mit mindestens 0,06 m Abstand; zwei Marinestufen und der belichtete Helm."),
        simplified=("Boot and toe cap are one plate, the trunk is two wedges on the chest bone, the helmet is one plate, the slate is one hologram plate, the chevron is a node.", "Stiefel und Zehenkappe sind eine Platte, der Rumpf besteht aus zwei Keilen am Brustknochen, der Helm ist eine Platte, die Tafel ist eine Hologrammplatte, der Winkel ist ein Knoten."),
        omitted=("Knee plates, hem, spine and gauntlet lights, scanner node, helmet tiers, open seams, everything the panel level already left out.", "Knieplatten, Saum-, Rücken- und Stulpenlichter, Scannerknoten, Helmstufen, offene Fugen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.plate(T, f"skirt-{side}", "hull", F.sag(T, box(-0.15, 0.56, 0.15, 0.995)), *span(s, -0.085, 0.12))
        d.plate(K, f"shank-{side}", "hull-deep", F.sag(K, box(-0.07, 0.097, 0.07, 0.6)), -0.062, 0.062)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.062, 0), (0.235, 0), (0.235, 0.03), (0.15, 0.1), (-0.062, 0.1)]), -0.062, 0.062)
        d.tube(A, f"arm-{side}", "hull", [(-0.03, 0.068), (0.33, 0.068)])
        d.tube(Fa, f"forearm-{side}", "hull", [(0.0, 0.063), (0.355, 0.063)])
    d.slab("torso", "trunk", "hull", sym([(-0.264, 0.168), (0.2, 0.213), (0.336, 0.12)]), -0.142, 0.148)
    d.plate("head", "helmet", "hull", F.sag("head", box(-0.092, 1.575, 0.137, 1.804, 0.07)), -0.082, 0.082)
    d.plate("head", "visor", "cyan", F.sag("head", box(0.03, 1.645, 0.144, 1.75)), -0.09, 0.09, mat="skin")
    d.slab("clipboard", "slate", "holo", box(-0.085, 0.05, 0.235, 0.3), -0.003, 0.008, role="body")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a V trunk wedge, two coat plates over shank and boot plates, arm plates and the hologram slate held out in front.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem V-Rumpfkeil, zwei Mantelplatten über Unterschenkel- und Stiefelplatten, Armplatten und die nach vorn gehaltene Hologrammtafel."),
        proportions=("Stature 1.80 m, 0.53 m over the shoulders, hem at 0.56 m; limb plates of 0.125 m and more, the visor band 0.105 m high across the whole face, one chamfer of 0.07 m on the helmet.", "Körperhöhe 1,80 m, 0,53 m über die Schultern, Saum auf 0,56 m; Gliedplatten ab 0,125 m, das Visierband 0,105 m hoch über das ganze Gesicht, eine Fase von 0,07 m am Helm."),
        simplified=("Trunk, waist and collar are one wedge, each hand is part of its forearm plate, boot and toe are one plate, far limbs are as light as near ones.", "Rumpf, Taille und Kragen sind ein Keil, jede Hand gehört zur Unterarmplatte, Stiefel und Zehe sind eine Platte, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, belt, light bar of the slate, coat centre, seams, every strip under 0.125 m.", "Magenta, Begleitsplitter, Gürtel, Lichtbalken der Tafel, Mantelmitte, Fugen, jeder Streifen unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen."))
