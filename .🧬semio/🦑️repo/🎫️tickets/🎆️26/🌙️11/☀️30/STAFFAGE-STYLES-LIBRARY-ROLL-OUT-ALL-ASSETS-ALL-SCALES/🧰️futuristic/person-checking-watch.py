"""⌚️ The person checking the watch, handcrafted futuristic at every scale: a plated hood suit with a pouch plate and a magenta chevron, a comm yoke with two cup plates round the neck (the headphones), a hovering tail fin behind the helmet (the ponytail), a cyan wrist band with a hologram display hovering over the left forearm (the watch) and a companion shard at the left shoulder."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/person-checking-watch", {"hull-deep": "fleece-sweatshirt", "hull": "fleece-sweatshirt", "hull-lift": "fleece-sweatshirt", "visor": "brushed-steel", "holo": "brushed-steel", "cyan": "headphone-polymer", "magenta": "fleece-sweatshirt", "glow": "brushed-steel"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "denim", "shank": "denim", "foot": "canvas-sneaker", "toe": "canvas-sneaker", "hand": "skin"}.items()}, "head": "hair", "ponytail": "hair", "neck": "skin", "pelvis": "denim"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def scale50():
    d = F.at(50)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull-deep", [(0.03, 0.085), (0.3, 0.072), (0.45, 0.056)])
        d.plate(T, f"quad-{side}", "hull", F.sag(T, [(-0.01, 0.89), (0.072, 0.89), (0.092, 0.86), (0.084, 0.61), (0.064, 0.575), (-0.01, 0.575)]), -0.062, 0.062)
        d.plate(T, f"hip-pocket-{side}", "hull-lift", F.sag(T, [(-0.06, 0.9), (0.02, 0.9), (0.02, 0.8), (-0.02, 0.76), (-0.06, 0.8)]), *span(s, 0.084, 0.094))
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.044), -0.046, 0.046)
        d.plate(K, f"shank-{side}", "hull", F.sag(K, [(-0.05, 0.49), (0.046, 0.49), (0.06, 0.43), (0.044, 0.125), (0.028, 0.108), (-0.042, 0.108), (-0.058, 0.124), (-0.072, 0.37), (-0.066, 0.455)]), -0.055, 0.055)
        d.plate(K, f"knee-{side}", "hull-lift", F.sag(K, [(0.028, 0.545), (0.062, 0.527), (0.068, 0.478), (0.052, 0.452), (0.028, 0.462)]), -0.04, 0.04)
        d.plate(K, f"calf-light-{side}", "cyan", F.sag(K, [(-0.08, 0.36), (-0.066, 0.36), (-0.054, 0.16), (-0.068, 0.16)]), -0.012, 0.012)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.058, 0.016), (0.16, 0.016), (0.16, 0.05), (0.085, 0.098), (-0.04, 0.098), (-0.058, 0.08)]), -0.05, 0.05)
        d.plate(Ft, f"boot-cuff-{side}", "hull-lift", F.sag(Ft, [(-0.05, 0.098), (0.06, 0.098), (0.05, 0.128), (-0.044, 0.128)]), -0.044, 0.044)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(-0.061, 0, 0.156, 0.016)), -0.053, 0.053)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.152, 0.016), (0.2, 0.016), (0.212, 0.026), (0.212, 0.036), (0.152, 0.052)]), -0.048, 0.048)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.154, 0, 0.206, 0.016)), -0.051, 0.051)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.036, 0.04), (-0.008, 0.07), (0.056, 0.07), (0.086, 0.042)])
        d.tube(A, f"arm-{side}", "hull", [(0.07, 0.055), (0.3, 0.05), (0.326, 0.036)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.036), -0.042, 0.042)
        d.tube(Fa, f"sleeve-{side}", "hull", [(0.018, 0.044), (0.08, 0.054), (0.196, 0.047), (0.21, 0.036)])
        d.tube(Fa, f"cuff-{side}", "hull-lift", [(0.2, 0.036), (0.21, 0.04), (0.25, 0.038), (0.262, 0.03)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.006, -0.034), (-0.006, 0.034), (0.05, 0.042), (0.086, 0.042), (0.118, 0.024), (0.132, 0.0), (0.118, -0.03), (0.06, -0.04)], -0.018, 0.018)
        d.plate(H, f"knuckle-{side}", "hull", [(0.026, -0.03), (0.026, 0.034), (0.066, 0.034), (0.08, 0.02), (0.08, -0.03)], *span(s, 0.018, 0.025))
        d.plate(H, f"thumb-{side}", "hull", [(0.01, 0.018), (0.01, 0.046), (0.076, 0.046), (0.1, 0.034), (0.1, 0.018)], *span(s, -0.044, -0.018))
        d.slab("torso", f"cup-{side}", "hull-lift", octa(0.43, s * 0.1, 0.046), -0.158, -0.134, mat="headphone-polymer")
        d.slab("torso", f"cup-light-{side}", "cyan", octa(0.43, s * 0.1, 0.02), -0.164, -0.158)
    d.tube("forearm-l", "watch-band", "cyan", [(0.224, 0.042), (0.26, 0.041)], mat="leather-strap", far=False)
    d.plate("forearm-l", "watch-display", "holo", box(0.2, -0.036, 0.288, 0.036, 0.012), 0.056, 0.06, hatch="scanline", far=False)
    d.plate("forearm-l", "watch-hand", "magenta", [(0.238, -0.004), (0.238, 0.004), (0.266, 0.02), (0.27, 0.014)], 0.06, 0.062, mat="brushed-steel", far=False)
    d.plate("pelvis", "pelvis", "hull-deep", F.sag("pelvis", box(-0.118, 0.85, 0.104, 0.99, 0.024)), -0.16, 0.16)
    d.slab("torso", "hem", "hull-deep", box(-0.14, -0.18, -0.085, 0.18, 0.014), -0.142, 0.1)
    d.slab("torso", "hem-seam", "cyan", box(-0.085, -0.17, -0.073, 0.17), -0.138, 0.094)
    d.slab("torso", "chest", "hull", sym([(-0.073, 0.186), (0.1, 0.194), (0.3, 0.2), (0.4, 0.192), (0.456, 0.136), (0.484, 0.07)]), -0.134, 0.1)
    d.slab("torso", "pouch", "hull-lift", [(-0.06, -0.138), (-0.06, 0.138), (0.03, 0.138), (0.094, 0.084), (0.094, -0.084), (0.03, -0.138)], -0.15, -0.134)
    d.slab("torso", "pouch-light", "cyan", box(0.094, -0.07, 0.104, 0.07), -0.146, -0.134)
    d.slab("torso", "chevron", "magenta", [(0.276, -0.07), (0.224, 0), (0.276, 0.07), (0.304, 0.07), (0.252, 0), (0.304, -0.07)], -0.142, -0.134)
    d.plate("torso", "hood", "hull", F.sag("torso", [(-0.172, 1.372), (-0.148, 1.348), (-0.118, 1.348), (-0.118, 1.535), (-0.15, 1.535), (-0.172, 1.513)]), -0.105, 0.105)
    d.plate("torso", "hood-light", "cyan", F.sag("torso", box(-0.179, 1.4, -0.172, 1.485)), -0.02, 0.02)
    d.bar("torso", "yoke", "hull-deep", octa(-0.012, 0, 0.098, 0.106), 0.452, 0.492, mat="headphone-polymer")
    d.plate("neck", "neck", "hull-deep", F.sag("neck", [(-0.052, 1.5), (0.03, 1.5), (0.056, 1.6), (-0.03, 1.6)]), -0.05, 0.05)
    helmet = [(-0.02, 1.552), (0.075, 1.552), (0.12, 1.596), (0.12, 1.69), (0.1, 1.737), (0.052, 1.778), (-0.03, 1.778), (-0.078, 1.73), (-0.078, 1.615)]
    cheek = [(-0.01, 1.576), (0.066, 1.576), (0.104, 1.614), (0.104, 1.684), (0.086, 1.722), (0.044, 1.756), (-0.026, 1.756), (-0.062, 1.72), (-0.062, 1.626)]
    ear = [(0.0, 1.61), (0.05, 1.61), (0.08, 1.64), (0.08, 1.68), (0.066, 1.706), (0.03, 1.73), (-0.02, 1.73), (-0.044, 1.706), (-0.044, 1.65)]
    d.plate("head", "helmet", "hull-lift", F.sag("head", helmet), -0.05, 0.05)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", cheek), *span(s, 0.05, 0.07), far=False)
        d.plate("head", f"helmet-ear-{side}", "hull-lift", F.sag("head", ear), *span(s, 0.07, 0.084), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.03, 1.648), (0.124, 1.632), (0.124, 1.69), (0.104, 1.722), (0.045, 1.722)]), -0.086, 0.086, mat="skin")
    d.plate("ponytail", "fin", "hull-lift", F.sag("ponytail", [(-0.093, 1.682), (-0.128, 1.662), (-0.128, 1.6), (-0.112, 1.552), (-0.093, 1.57)]), -0.014, 0.014)
    d.plate("ponytail", "fin-light", "cyan", F.sag("ponytail", [(-0.112, 1.552), (-0.106, 1.536), (-0.093, 1.548), (-0.093, 1.57)]), -0.014, 0.014)
    d.tube("torso", "companion", "holo", [(0.6, 0.01), (0.634, 0.032), (0.644, 0.032), (0.678, 0.01)], at=(0.1, 0.19), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.633, 0.034), (0.645, 0.034)], at=(0.1, 0.19), mat="brushed-steel", far=False)
    d.decide(
        essence=("A waiting figure in a plated hood suit who reads a hologram over the wrist: thigh plates with hip pockets, greaves with a cyan calf light, cuffed boots on magenta soles, a chest shell over a cyan hem seam with a raised pouch plate and a magenta chevron, a folded hood module with a cyan light on the back, a dark comm yoke round the neck whose two cup plates carry cyan nodes, octagonal pauldrons, sleeves with raised cuffs, mitten gauntlets, a three-tier helmet whose face is one cyan visor, a tail fin with a lit tip hovering behind the helmet, a cyan band on the left wrist under a hovering hologram display with a magenta hand, and a companion shard at the left shoulder.", "Eine wartende Figur im Platten-Kapuzenanzug, die ein Hologramm über dem Handgelenk abliest: Oberschenkelplatten mit Hüfttaschen, Beinschienen mit cyanfarbenem Wadenlicht, Stulpenstiefel auf magentafarbenen Sohlen, eine Brustschale über cyanfarbener Saumfuge mit erhabener Bauchtaschenplatte und magentafarbenem Winkel, ein gefaltetes Kapuzenmodul mit Cyanlicht am Rücken, ein dunkles Funkjoch um den Hals, dessen zwei Muschelplatten cyanfarbene Knoten tragen, achteckige Schulterstücke, Ärmel mit erhabenen Bündchen, Fausthandschuh-Stulpen, ein dreistufiger Helm, dessen Gesicht ein cyanfarbenes Visier ist, eine Schweifflosse mit leuchtender Spitze, die hinter dem Helm schwebt, ein Cyanband am linken Handgelenk unter einer schwebenden Hologrammanzeige mit magentafarbenem Zeiger und ein Begleitsplitter an der linken Schulter."),
        proportions=("Stature 1.78 m, 0.46 m over the pauldrons, 0.38 m from hood to toe; hip, knee, ankle, shoulder, elbow and wrist are the measured pivots; every edge is straight, every corner a 45° chamfer, limbs are octagonal; the display hovers 15 mm over the cuff.", "Körperhöhe 1,78 m, 0,46 m über die Schulterstücke, 0,38 m von der Kapuze bis zur Zehe; Hüfte, Knie, Knöchel, Schulter, Ellbogen und Handgelenk sind die gemessenen Drehpunkte; jede Kante ist gerade, jede Ecke eine 45°-Fase, die Glieder sind achteckig; die Anzeige schwebt 15 mm über dem Bündchen."),
        simplified=("Hoodie, hem rib and pocket are chest shell, hem band and pouch plate; the hood is one module, the headphones a yoke with two cup plates, the ponytail a fin, the watch a light band with a display; each hand is a mitten with a knuckle plate and a thumb.", "Kapuzenpullover, Saumbund und Tasche sind Brustschale, Saumband und Taschenplatte; die Kapuze ist ein Modul, der Kopfhörer ein Joch mit zwei Muschelplatten, der Pferdeschwanz eine Flosse, die Uhr ein Lichtband mit Anzeige; jede Hand ist ein Fäustling mit Knöchelplatte und Daumen."),
        omitted=("Face, hair, ears, single fingers, drawstrings, socks, laces, folds, the headphone cushions.", "Gesicht, Haare, Ohren, einzelne Finger, Kordeln, Socken, Schnürsenkel, Falten, die Kopfhörerpolster."))


def scale100():
    d = F.at(100)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.088), (0.3, 0.074), (0.45, 0.06)])
        d.plate(K, f"shank-{side}", "hull", F.sag(K, [(-0.058, 0.5), (0.05, 0.5), (0.064, 0.43), (0.046, 0.108), (-0.046, 0.108), (-0.074, 0.37)]), -0.057, 0.057)
        d.plate(K, f"knee-{side}", "hull-lift", F.sag(K, [(0.02, 0.555), (0.07, 0.533), (0.074, 0.47), (0.02, 0.45)]), -0.045, 0.045)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.06, 0), (0.16, 0), (0.16, 0.05), (0.085, 0.12), (-0.044, 0.12), (-0.06, 0.1)]), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.152, 0), (0.192, 0), (0.212, 0.02), (0.212, 0.036), (0.152, 0.052)]), -0.05, 0.05)
        d.tube(A, f"arm-{side}", "hull", [(-0.034, 0.046), (-0.004, 0.072), (0.07, 0.072), (0.1, 0.054), (0.328, 0.046)])
        d.tube(Fa, f"sleeve-{side}", "hull", [(0.0, 0.044), (0.08, 0.056), (0.2, 0.046), (0.262, 0.038)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.004, -0.04), (-0.004, 0.044), (0.09, 0.044), (0.132, 0.01), (0.132, -0.02), (0.09, -0.04)], -0.022, 0.022)
        d.slab("torso", f"cup-{side}", "cyan", octa(0.43, s * 0.1, 0.046), -0.164, -0.136)
    d.tube("forearm-l", "watch-band", "cyan", [(0.215, 0.047), (0.262, 0.044)], mat="leather-strap", far=False)
    d.plate("forearm-l", "watch-display", "holo", box(0.19, -0.04, 0.29, 0.04, 0.02), 0.058, 0.064, far=False)
    d.plate("pelvis", "pelvis", "hull-deep", F.sag("pelvis", box(-0.118, 0.85, 0.104, 0.99, 0.024)), -0.16, 0.16)
    d.slab("torso", "chest", "hull", sym([(-0.14, 0.18), (0.1, 0.194), (0.3, 0.2), (0.4, 0.192), (0.456, 0.136), (0.484, 0.07)]), -0.136, 0.1)
    d.slab("torso", "hem-seam", "cyan", box(-0.092, -0.176, -0.07, 0.176), -0.142, 0.106)
    d.slab("torso", "pouch", "hull-lift", [(-0.05, -0.138), (-0.05, 0.138), (0.03, 0.138), (0.094, 0.084), (0.094, -0.084), (0.03, -0.138)], -0.156, -0.136)
    d.slab("torso", "chevron", "magenta", [(0.272, -0.08), (0.21, 0), (0.272, 0.08), (0.312, 0.08), (0.25, 0), (0.312, -0.08)], -0.154, -0.136)
    d.plate("torso", "hood", "hull", F.sag("torso", [(-0.16, 1.376), (-0.134, 1.35), (-0.118, 1.35), (-0.118, 1.535), (-0.134, 1.535), (-0.16, 1.509)]), -0.105, 0.105)
    d.plate("torso", "hood-light", "cyan", F.sag("torso", box(-0.175, 1.4, -0.16, 1.485)), -0.022, 0.022)
    d.plate("neck", "collar", "hull-deep", F.sag("neck", [(-0.1, 1.49), (0.07, 1.49), (0.09, 1.51), (0.08, 1.56), (-0.085, 1.58), (-0.1, 1.56)]), -0.106, 0.106, mat="headphone-polymer")
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.02, 1.552), (0.075, 1.552), (0.12, 1.596), (0.12, 1.69), (0.1, 1.737), (0.052, 1.778), (-0.03, 1.778), (-0.078, 1.73), (-0.078, 1.615)]), -0.052, 0.052)
    for side, s in SIDES:
        d.plate("head", f"helmet-cheek-{side}", "hull-lift", F.sag("head", [(-0.008, 1.584), (0.062, 1.584), (0.098, 1.62), (0.098, 1.684), (0.078, 1.722), (0.04, 1.75), (-0.024, 1.75), (-0.056, 1.718), (-0.056, 1.632)]), *span(s, 0.052, 0.084), far=False)
    d.plate("head", "visor", "cyan", F.sag("head", [(0.03, 1.644), (0.126, 1.63), (0.126, 1.692), (0.104, 1.726), (0.045, 1.726)]), -0.088, 0.088, mat="skin")
    d.plate("ponytail", "fin", "hull-lift", F.sag("ponytail", [(-0.108, 1.682), (-0.132, 1.662), (-0.132, 1.6), (-0.116, 1.552), (-0.108, 1.57)]), -0.03, 0.03)
    d.tube("torso", "companion", "holo", [(0.595, 0.012), (0.634, 0.036), (0.644, 0.036), (0.683, 0.012)], at=(0.096, 0.194), role="body", far=False)
    d.decide(
        essence=("Panel level: a waiting figure in a plated hood suit with one shell per body part: thigh shells, greaves with a knee plate, boots, a chest shell over a cyan hem seam with the pouch plate and the magenta chevron, the hood module with its cyan light, a dark collar with two cyan cup plates, arm shells with merged pauldrons, sleeves, wedge hands, a two-tier helmet with a cyan visor, the tail fin hovering behind it, the cyan wrist band under the hovering hologram display, and the companion shard at the left shoulder.", "Paneelstufe: eine wartende Figur im Platten-Kapuzenanzug mit einer Schale je Körperteil: Oberschenkelschalen, Beinschienen mit Knieplatte, Stiefel, eine Brustschale über cyanfarbener Saumfuge mit Taschenplatte und magentafarbenem Winkel, das Kapuzenmodul mit seinem Cyanlicht, ein dunkler Kragen mit zwei cyanfarbenen Muschelplatten, Armschalen mit eingeschmolzenen Schulterstücken, Ärmel, Keilhände, ein zweistufiger Helm mit cyanfarbenem Visier, die dahinter schwebende Schweifflosse, das cyanfarbene Handgelenkband unter der schwebenden Hologrammanzeige und der Begleitsplitter an der linken Schulter."),
        proportions=("Stature 1.78 m, 0.46 m over the shoulders; no plate under 0.06 m, chamfers of 0.02 m and more, light strips of 0.02 m and more, the display hovers 0.015 m over the band.", "Körperhöhe 1,78 m, 0,46 m über die Schultern; keine Platte unter 0,06 m, Fasen ab 0,02 m, Lichtstreifen ab 0,02 m, die Anzeige schwebt 0,015 m über dem Band."),
        simplified=("Pauldron and upper arm are one shell, sleeve and cuff are one shell, hem band and chest are one shell, yoke and neck are one collar, the cup plates are the lights themselves, the hand is one wedge, the display is plain.", "Schulterstück und Oberarm sind eine Schale, Ärmel und Bündchen sind eine Schale, Saumband und Brust sind eine Schale, Joch und Hals sind ein Kragen, die Muschelplatten sind selbst die Lichter, die Hand ist ein Keil, die Anzeige ist glatt."),
        omitted=("Thumb, knuckle plates, hip pockets, calf lights, magenta soles, boot cuffs, pouch light, fin tip, display hand, companion eye, hinge pins.", "Daumen, Knöchelplatten, Hüfttaschen, Wadenlichter, magentafarbene Sohlen, Stiefelstulpen, Taschenlicht, Flossenspitze, Zeiger der Anzeige, Auge des Begleiters, Gelenkbolzen."))


def scale200():
    d = F.at(200)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.088), (0.44, 0.066)])
        d.plate(K, f"shank-{side}", "hull-deep", F.sag(K, [(-0.066, 0.52), (0.064, 0.52), (0.05, 0.1), (-0.054, 0.1)]), -0.06, 0.06)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.06, 0), (0.156, 0), (0.156, 0.06), (0.1, 0.11), (-0.06, 0.11)]), -0.054, 0.054)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.15, 0), (0.212, 0), (0.212, 0.03), (0.15, 0.062)]), -0.054, 0.054)
        d.tube(A, f"arm-{side}", "hull", [(-0.03, 0.07), (0.1, 0.07), (0.33, 0.05)])
        d.tube(Fa, f"sleeve-{side}", "hull", [(0.0, 0.048), (0.26, 0.048)])
        d.plate(H, f"hand-{side}", "hull-deep", [(-0.004, -0.042), (-0.004, 0.044), (0.132, 0.03), (0.132, -0.03)], -0.025, 0.025)
    d.tube("forearm-l", "watch-band", "cyan", [(0.19, 0.055), (0.262, 0.055)], mat="leather-strap", far=False)
    d.plate("pelvis", "pelvis", "hull-deep", F.sag("pelvis", box(-0.118, 0.85, 0.104, 0.99)), -0.16, 0.16)
    d.slab("torso", "chest", "hull", sym([(-0.14, 0.18), (0.3, 0.2), (0.4, 0.2), (0.484, 0.116)]), -0.14, 0.1)
    d.slab("torso", "chest-node", "magenta", octa(0.25, 0, 0.036), -0.18, -0.14)
    d.plate("torso", "hood", "hull-deep", F.sag("torso", [(-0.172, 1.39), (-0.132, 1.35), (-0.118, 1.35), (-0.118, 1.535), (-0.132, 1.535), (-0.172, 1.495)]), -0.11, 0.11)
    d.slab("torso", "yoke", "cyan", box(0.4, -0.15, 0.46, 0.15), -0.17, -0.14)
    d.plate("head", "helmet", "hull-lift", F.sag("head", [(-0.02, 1.535), (0.075, 1.535), (0.12, 1.58), (0.12, 1.722), (0.064, 1.778), (-0.03, 1.778), (-0.078, 1.73), (-0.078, 1.593)]), -0.084, 0.084)
    d.plate("head", "visor", "cyan", F.sag("head", box(0.036, 1.642, 0.128, 1.702)), -0.092, 0.092, mat="skin")
    d.plate("ponytail", "fin", "hull-lift", F.sag("ponytail", [(-0.138, 1.682), (-0.138, 1.58), (-0.118, 1.54), (-0.118, 1.682)]), -0.03, 0.03)
    d.tube("torso", "companion", "holo", [(0.6, 0.015), (0.645, 0.04), (0.69, 0.015)], at=(0.09, 0.192), role="body", far=False)
    d.decide(
        essence=("Module level: one module per rigid group: thigh, shank, boot and toe plates, a pelvis block under a trunk wedge with a magenta chest node and a cyan yoke band, a dark hood module, arm, sleeve and hand modules, a cyan band on the left wrist, a helmet with a cyan visor band, the tail fin hovering behind it and the companion shard at the shoulder.", "Modulstufe: ein Modul je starrer Gruppe: Oberschenkel-, Unterschenkel-, Stiefel- und Zehenplatten, ein Beckenblock unter einem Rumpfkeil mit magentafarbenem Brustknoten und cyanfarbenem Jochband, ein dunkles Kapuzenmodul, Oberarm-, Ärmel- und Handmodule, ein Cyanband am linken Handgelenk, ein Helm mit cyanfarbenem Visierband, die dahinter schwebende Schweifflosse und der Begleitsplitter an der Schulter."),
        proportions=("Stature 1.78 m, 0.46 m over the shoulders; chamfers of 0.04 m, light bands of 0.06 m, the node 0.07 m, the shard 0.08 m, the fin 0.04 m behind the helmet; two navy steps and the lit helmet.", "Körperhöhe 1,78 m, 0,46 m über die Schultern; Fasen von 0,04 m, Lichtbänder von 0,06 m, der Knoten 0,07 m, der Splitter 0,08 m, die Flosse 0,04 m hinter dem Helm; zwei Marinestufen und der belichtete Helm."),
        simplified=("The trunk is one wedge on the chest bone, the helmet one plate, the chevron a node, the headphones one light band across the chest, the watch only its light band.", "Der Rumpf ist ein Keil am Brustknochen, der Helm eine Platte, der Winkel ein Knoten, der Kopfhörer ein Lichtband über der Brust, die Uhr nur ihr Lichtband."),
        omitted=("Knee plates, pouch, hem and hood lights, hologram display, collar, helmet tiers, open seams, everything the panel level already left out.", "Knieplatten, Bauchtasche, Saum- und Kapuzenlicht, Hologrammanzeige, Kragen, Helmstufen, offene Fugen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(0.0, 0.086), (0.44, 0.07)], role="body")
        d.plate(K, f"shank-{side}", "hull-deep", F.sag(K, box(-0.068, 0.1, 0.066, 0.52)), -0.064, 0.064)
        d.plate(Ft, f"boot-{side}", "hull-deep", F.sag(Ft, [(-0.06, 0), (0.212, 0), (0.212, 0.03), (0.13, 0.11), (-0.06, 0.11)]), -0.064, 0.064)
        d.tube(A, f"arm-{side}", "hull", [(-0.03, 0.068), (0.33, 0.068)], ls=0.82, role="body")
        d.tube(Fa, f"forearm-{side}", "hull", [(0.0, 0.063), (0.26, 0.063)], ls=0.82, role="body")
        d.plate(f"hand-{side}", f"hand-{side}", "hull-deep", box(-0.004, -0.045, 0.13, 0.045), -0.03, 0.03, role="body")
    d.slab("torso", "trunk", "hull", sym([(-0.19, 0.17), (0.38, 0.2), (0.484, 0.1)]), -0.15, 0.115, role="body")
    d.plate("head", "helmet", "hull", F.sag("head", box(-0.078, 1.535, 0.12, 1.786, 0.066)), -0.084, 0.084, role="body")
    d.plate("head", "visor", "cyan", F.sag("head", box(0.02, 1.62, 0.128, 1.724)), -0.092, 0.092, mat="skin", role="body")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a trunk wedge, arm and forearm plates, thigh, shank and boot plates.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem Rumpfkeil, Oberarm- und Unterarmplatten, Oberschenkel-, Unterschenkel- und Stiefelplatten."),
        proportions=("Stature 1.79 m, 0.46 m over the shoulders; limb plates of 0.125 m and more, the visor band 0.10 m high across the whole face, one chamfer of 0.066 m on the helmet.", "Körperhöhe 1,79 m, 0,46 m über die Schultern; Gliedplatten ab 0,125 m, das Visierband 0,10 m hoch über das ganze Gesicht, eine Fase von 0,066 m am Helm."),
        simplified=("Trunk, pelvis, hood and collar are one wedge, each hand is one block, boot and toe are one plate, far limbs are as light as near ones.", "Rumpf, Becken, Kapuze und Kragen sind ein Keil, jede Hand ist ein Block, Stiefel und Zehe sind eine Platte, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, tail fin, wrist band, yoke, seams, every strip under 0.125 m.", "Magenta, Begleitsplitter, Schweifflosse, Handgelenkband, Joch, Fugen, jeder Streifen unter 0,125 m."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen."))
