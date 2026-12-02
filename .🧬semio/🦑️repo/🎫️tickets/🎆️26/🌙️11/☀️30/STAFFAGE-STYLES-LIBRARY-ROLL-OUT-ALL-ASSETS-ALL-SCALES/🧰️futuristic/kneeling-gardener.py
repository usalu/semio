"""🌱️ The kneeling gardener, handcrafted futuristic at 1:50 and 1:100 (the asset has no drawing at 1:200 and 1:500, so the style has none there): a gardener in a plated work suit with knee plates and glove cuffs, an octagonal brim hat with a cyan band over a cyan visor, a trowel with a light blade, a kneeling pad with a cyan edge light and a faceted trug holding hologram shards, with a companion shard behind the back."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/kneeling-gardener", {"hull-deep": "linen", "hull": "linen", "hull-lift": "linen", "visor": "polyethylene", "holo": "polyethylene", "cyan": "linen", "magenta": "linen", "glow": "linen"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "canvas", "shank": "canvas", "foot": "rubber-clog", "toe": "rubber-clog", "hand": "glove"}.items()}, "head": "straw", "neck": "skin", "pelvis": "canvas", "pad": "eva-foam", "trug": "polyethylene", "trowel": "steel"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def mw(s, prof):
    return prof if s > 0 else [(u, -w) for u, w in reversed(prof)]


def scale50():
    d = F.at(50)
    d.plate("pad", "pad", "hull-deep", box(-0.56, 0, 0.2, 0.04, 0.012), -0.2, 0.2)
    d.plate("pad", "pad-light", "cyan", box(-0.55, 0.013, 0.19, 0.027), -0.203, 0.203)
    d.plate("trug", "trug", "hull", [(-0.19, 0), (0.19, 0), (0.25, 0.2), (-0.248, 0.2)], -0.19, 0.19)
    d.plate("trug", "trug-rim-front", "cyan", box(0.222, 0.2, 0.252, 0.212), -0.192, 0.192)
    d.plate("trug", "trug-rim-back", "cyan", box(-0.25, 0.2, -0.22, 0.212), -0.192, 0.192)
    d.plate("trug", "trug-fill", "hull-deep", box(-0.22, 0.2, 0.222, 0.208), -0.19, 0.19)
    d.plate("trug", "weed-0", "visor", [(-0.2, 0.212), (-0.03, 0.212), (-0.11, 0.31)], 0.02, 0.12, role="body")
    d.plate("trug", "weed-1", "holo", [(0.0, 0.212), (0.2, 0.212), (0.12, 0.3)], -0.14, -0.02, role="body")
    d.plate("trug", "weed-2", "holo", [(-0.06, 0.212), (0.08, 0.212), (-0.02, 0.339)], -0.09, 0.0, role="body")
    d.tube("trowel", "trowel-handle", "hull-lift", [(-0.056, 0.016), (0.076, 0.016)])
    d.plate("trowel", "trowel-neck", "hull-deep", [(0.07, -0.006), (0.07, 0.005), (0.116, -0.01), (0.116, -0.022)], -0.006, 0.006)
    d.slab("trowel", "trowel-blade", "cyan", [(0.106, -0.04), (0.106, 0.04), (0.21, 0.04), (0.26, 0.0), (0.21, -0.04)], -0.022, -0.008)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.plate("trug", f"trug-side-{side}", "hull", [(-0.13, 0.03), (0.13, 0.03), (0.19, 0.2), (-0.19, 0.2)], *span(s, 0.19, 0.25), far=s > 0)
        d.plate("trug", f"trug-handle-{side}", "hull-lift", box(-0.069, 0.2, 0.069, 0.258, 0.012), *span(s, 0.233, 0.25), far=s > 0)
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.085), (0.03, 0.095), (0.33, 0.08), (0.46, 0.062)], ls=0.9)
        d.plate(T, f"knee-patch-{side}", "hull-lift", [(0.325, 0.06), (0.325, 0.108), (0.42, 0.1), (0.444, 0.08), (0.444, 0.05)], -0.045, 0.045)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.042), -0.046, 0.046)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.07), (0.03, 0.062), (0.3, 0.05), (0.35, 0.04), (0.35, -0.04), (0.3, -0.05), (0.12, -0.072)], -0.055, 0.055)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.08, 0.06), (0.08, 0.072), (0.28, 0.063), (0.28, 0.051)], -0.012, 0.012)
        d.tube(K, f"ankle-{side}", "hull-deep", [(0.325, 0.038), (0.42, 0.036)], mat="rubber-clog")
        d.plate(Ft, f"clog-{side}", "hull-deep", [(-0.069, -0.06), (-0.069, -0.015), (-0.05, 0.0), (0.05, 0.0), (0.13, -0.02), (0.13, -0.06)], -0.05, 0.05)
        d.plate(Ft, f"sole-{side}", "magenta", box(-0.072, -0.075, 0.13, -0.06), -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0.014), (-0.004, 0.066), (0.04, 0.066), (0.087, 0.035), (0.087, 0.014)], -0.05, 0.05)
        d.plate(To, f"toe-sole-{side}", "magenta", box(-0.004, 0, 0.087, 0.014), -0.052, 0.052)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.054, 0.03), (-0.028, 0.054), (0.03, 0.054), (0.06, 0.04)])
        d.tube(A, f"sleeve-{side}", "hull", [(0.045, 0.052), (0.192, 0.05)])
        d.tube(A, f"sleeve-roll-{side}", "hull-lift", [(0.192, 0.056), (0.234, 0.056)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.234, 0.046), (0.31, 0.042), (0.33, 0.032)], mat="skin")
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.03), -0.034, 0.034, mat="skin")
        d.tube(Fa, f"forearm-{side}", "hull-deep", [(0.02, 0.038), (0.205, 0.036)], mat="skin")
        d.tube(Fa, f"glove-cuff-{side}", "hull-lift", [(0.205, 0.036), (0.24, 0.044)], mat="glove")
        d.tube(Fa, f"glove-light-{side}", "cyan", [(0.24, 0.046), (0.264, 0.046)], mat="glove")
        d.slab(H, f"glove-{side}", "hull-deep", mw(s, [(-0.012, -0.07), (-0.012, 0.008), (0.106, 0.008), (0.106, -0.06), (0.09, -0.082), (0.02, -0.082)]), -0.021, 0.021)
        d.slab(H, f"glove-thumb-{side}", "hull", mw(s, [(0.016, -0.082), (0.016, -0.1), (0.06, -0.114), (0.108, -0.106), (0.108, -0.09), (0.06, -0.082)]), -0.022, 0.006)
        d.plate("head", f"face-cheek-{side}", "hull-lift", [(-0.115, -0.05), (-0.115, 0.014), (-0.078, 0.056), (0.0, 0.062), (0.0, -0.095), (-0.05, -0.095), (-0.094, -0.08)], *span(s, 0.046, 0.073), mat="hair", far=False)
        d.plate("head", f"comm-{side}", "magenta", octa(-0.06, 0.01, 0.018), *span(s, 0.073, 0.081), mat="skin")
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.1, 0.11), (-0.04, 0.171), (0.09, 0.168)]), -0.099, 0.134)
    d.slab("lumbar", "waist", "hull", sym([(-0.07, 0.168), (0.05, 0.162), (0.15, 0.168)]), -0.138, 0.118)
    d.slab("lumbar", "waist-seam", "cyan", box(0.15, -0.162, 0.163, 0.162), -0.13, 0.11)
    d.slab("torso", "chest", "hull", sym([(0.005, 0.166), (0.12, 0.169), (0.22, 0.169), (0.27, 0.14), (0.3, 0.08)]), -0.138, 0.13)
    d.slab("torso", "breast", "hull-lift", sym([(0.03, 0.12), (0.12, 0.135), (0.2, 0.135), (0.245, 0.1), (0.265, 0.05)]), -0.151, -0.138)
    d.slab("torso", "chevron", "magenta", [(0.15, -0.05), (0.115, 0), (0.15, 0.05), (0.172, 0.05), (0.137, 0), (0.172, -0.05)], -0.158, -0.151)
    d.slab("torso", "spine-light", "cyan", box(0.06, -0.018, 0.2, 0.018), 0.13, 0.136)
    d.slab("torso", "collar", "hull", sym([(0.244, 0.067), (0.329, 0.06)]), -0.044, 0.068)
    d.plate("neck", "neck", "hull-deep", box(-0.075, -0.05, 0.08, 0.07), -0.05, 0.05)
    d.plate("head", "face", "hull-lift", [(-0.135, -0.06), (-0.135, 0.02), (-0.09, 0.07), (0.0, 0.078), (0.0, -0.113), (-0.06, -0.113), (-0.11, -0.095)], -0.046, 0.046, mat="hair")
    d.plate("head", "visor", "cyan", [(-0.07, -0.117), (-0.07, -0.055), (-0.02, -0.045), (-0.01, -0.117)], -0.075, 0.075, mat="skin")
    d.bar("head", "hat-brim", "hull", octa(-0.016, 0, 0.198), -0.003, 0.016)
    d.tube("head", "hat-crown", "hull-lift", [(0.016, 0.098), (0.09, 0.092), (0.112, 0.07)], ls=0.85, at=(-0.016, 0))
    d.tube("head", "hat-band", "cyan", [(0.016, 0.101), (0.041, 0.1)], ls=0.85, at=(-0.016, 0))
    d.tube("torso", "companion", "holo", [(0.28, 0.01), (0.312, 0.03), (0.322, 0.03), (0.354, 0.01)], at=(0.2, 0.12), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.311, 0.032), (0.323, 0.032)], at=(0.2, 0.12), far=False)
    d.decide(
        essence=("A gardener in a plated work suit kneeling on a pad: thigh shells with raised knee patch plates, greaves with a cyan shin light, ankle cuffs and clogs on magenta soles, a waist ring under a glowing seam, a chest shell with breast plate, magenta chevron, cyan spine light and collar, pauldrons, short sleeves with a raised roll over dark arms, flared glove cuffs with a cyan band, flat gloves with a thumb, a face shell with a cyan visor under an octagonal brim hat with a faceted crown and a cyan hat band, a trowel with a light blade, a chamfered kneeling pad with a cyan edge light, a faceted trug with cyan rim lights, two handles and three hologram shards for the weeds, and a companion shard hovering behind the back.", "Eine Gärtnerin im Platten-Arbeitsanzug, kniend auf einem Kissen: Oberschenkelschalen mit erhabenen Knieflickenplatten, Beinschienen mit cyanfarbenem Schienbeinlicht, Knöchelmanschetten und Clogs auf magentafarbenen Sohlen, ein Taillenring unter leuchtender Fuge, eine Brustschale mit Brustplatte, magentafarbenem Winkel, cyanfarbenem Rückenlicht und Kragen, Schulterstücke, kurze Ärmel mit erhabenem Aufschlag über dunklen Armen, ausgestellte Handschuhstulpen mit Cyanband, flache Handschuhe mit Daumen, eine Gesichtsschale mit cyanfarbenem Visier unter einem achteckigen Krempenhut mit facettierter Krone und cyanfarbenem Hutband, eine Kelle mit Lichtblatt, ein gefastes Kniekissen mit cyanfarbenem Kantenlicht, ein facettierter Korb mit cyanfarbenen Randlichtern, zwei Griffen und drei Hologrammsplittern für das Unkraut und ein Begleitsplitter, der hinter dem Rücken schwebt."),
        proportions=("Kneeling height about 1.03 m, the hat brim 0.4 m across, the pad 0.76 m by 0.4 m, the trug 0.5 m across and 0.21 m high; every joint, the trowel and the trug bone are the measured ones, so digging and reaching to the trug move on the same pivots.", "Kniehöhe etwa 1,03 m, die Hutkrempe 0,4 m breit, das Kissen 0,76 m mal 0,4 m, der Korb 0,5 m breit und 0,21 m hoch; jedes Gelenk, die Kelle und der Korbknochen sind die gemessenen, sodass Graben und Greifen zum Korb um dieselben Punkte bewegen."),
        simplified=("Shirt and trousers are suit plates, the straw hat is an octagonal brim with a faceted crown, the round trug is a faceted tub in three tiers, the weeds are three hologram shards, each glove is a flat plate with a thumb, the trowel blade is a light blade.", "Hemd und Hose sind Anzugplatten, der Strohhut ist eine achteckige Krempe mit facettierter Krone, der runde Korb ist eine facettierte Wanne in drei Stufen, das Unkraut sind drei Hologrammsplitter, jeder Handschuh ist eine flache Platte mit Daumen, das Kellenblatt ist ein Lichtblatt."),
        omitted=("Face, ears, hair, single fingers, clog straps, socks, single leaves and stalks, folds.", "Gesicht, Ohren, Haar, einzelne Finger, Clogriemen, Socken, einzelne Blätter und Stängel, Falten."))


def scale100():
    d = F.at(100)
    d.plate("pad", "pad", "hull-deep", box(-0.56, 0, 0.2, 0.04), -0.2, 0.2)
    d.plate("pad", "pad-light", "cyan", box(-0.55, 0.008, 0.19, 0.033), -0.204, 0.204)
    d.plate("trug", "trug", "hull", [(-0.19, 0), (0.19, 0), (0.25, 0.212), (-0.248, 0.212)], -0.19, 0.19)
    d.plate("trug", "weed-0", "visor", [(-0.2, 0.212), (-0.02, 0.212), (-0.11, 0.31)], 0.0, 0.12, role="body")
    d.plate("trug", "weed-1", "holo", [(-0.04, 0.212), (0.2, 0.212), (0.06, 0.339)], -0.13, 0.0, role="body")
    d.tube("trowel", "trowel-handle", "hull-lift", [(-0.056, 0.018), (0.106, 0.018)])
    d.slab("trowel", "trowel-blade", "cyan", [(0.106, -0.04), (0.106, 0.04), (0.21, 0.04), (0.26, 0.0), (0.21, -0.04)], -0.03, -0.005)
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "upper-arm", "forearm", "hand"))
        d.plate("trug", f"trug-side-{side}", "hull", [(-0.13, 0.03), (0.13, 0.03), (0.19, 0.212), (-0.19, 0.212)], *span(s, 0.19, 0.25), far=s > 0)
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.085), (0.03, 0.096), (0.33, 0.082), (0.46, 0.064)], ls=0.9)
        d.plate(T, f"knee-patch-{side}", "hull-lift", [(0.3, 0.05), (0.3, 0.11), (0.42, 0.102), (0.444, 0.08), (0.444, 0.05)], -0.046, 0.046)
        d.plate(K, f"shank-{side}", "hull", [(-0.036, -0.06), (-0.036, 0.062), (0.3, 0.05), (0.42, 0.038), (0.42, -0.038), (0.3, -0.05), (0.12, -0.072)], -0.056, 0.056)
        d.plate(Ft, f"clog-{side}", "hull-deep", [(-0.072, -0.075), (-0.072, -0.015), (-0.05, 0.0), (0.05, 0.0), (0.13, -0.02), (0.13, -0.075)], -0.052, 0.052)
        d.plate(To, f"toe-{side}", "hull-deep", [(-0.004, 0), (-0.004, 0.066), (0.04, 0.066), (0.087, 0.03), (0.087, 0)], -0.052, 0.052)
        d.tube(A, f"sleeve-{side}", "hull", [(-0.054, 0.032), (-0.028, 0.054), (0.03, 0.056), (0.234, 0.054)])
        d.tube(A, f"arm-{side}", "hull-deep", [(0.234, 0.046), (0.33, 0.04)], mat="skin")
        d.tube(Fa, f"forearm-{side}", "hull-deep", [(-0.02, 0.038), (0.2, 0.036)], mat="skin")
        d.tube(Fa, f"glove-cuff-{side}", "hull-lift", [(0.2, 0.038), (0.24, 0.046)], mat="glove")
        d.tube(Fa, f"glove-light-{side}", "cyan", [(0.24, 0.048), (0.266, 0.048)], mat="glove")
        d.slab(H, f"glove-{side}", "hull-deep", mw(s, [(-0.012, -0.07), (-0.012, 0.008), (0.106, 0.008), (0.106, -0.07), (0.07, -0.11), (0.02, -0.1)]), -0.022, 0.022)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.1, 0.11), (-0.04, 0.171), (0.09, 0.168)]), -0.099, 0.134)
    d.slab("lumbar", "waist", "hull", sym([(-0.07, 0.168), (0.05, 0.162), (0.14, 0.168)]), -0.14, 0.12)
    d.slab("lumbar", "waist-seam", "cyan", box(0.14, -0.162, 0.165, 0.162), -0.132, 0.112)
    d.slab("torso", "chest", "hull", sym([(0.005, 0.166), (0.12, 0.169), (0.22, 0.169), (0.27, 0.14), (0.324, 0.07)]), -0.151, 0.136)
    d.slab("torso", "chevron", "magenta", [(0.155, -0.06), (0.11, 0), (0.155, 0.06), (0.189, 0.06), (0.144, 0), (0.189, -0.06)], -0.165, -0.151)
    d.plate("neck", "neck", "hull-deep", box(-0.075, -0.05, 0.08, 0.07), -0.055, 0.055)
    d.plate("head", "face", "hull-lift", [(-0.135, -0.06), (-0.135, 0.02), (-0.09, 0.07), (0.0, 0.078), (0.0, -0.113), (-0.06, -0.113), (-0.11, -0.095)], -0.073, 0.073, mat="hair")
    d.plate("head", "visor", "cyan", [(-0.075, -0.118), (-0.075, -0.055), (-0.02, -0.045), (-0.01, -0.118)], -0.077, 0.077, mat="skin")
    d.bar("head", "hat-brim", "hull", octa(-0.016, 0, 0.198), -0.006, 0.016)
    d.tube("head", "hat-crown", "hull-lift", [(0.041, 0.098), (0.09, 0.092), (0.112, 0.07)], ls=0.85, at=(-0.016, 0))
    d.tube("head", "hat-band", "cyan", [(0.016, 0.102), (0.041, 0.1)], ls=0.85, at=(-0.016, 0))
    d.tube("torso", "companion", "holo", [(0.275, 0.012), (0.312, 0.034), (0.322, 0.034), (0.359, 0.012)], at=(0.21, 0.12), role="body", far=False)
    d.decide(
        essence=("Panel level: a gardener in a plated work suit of one shell per body part kneeling on a pad: thigh shells with knee patch plates, greaves, clogs with toe caps, a waist shell under a cyan seam, a chest shell with the magenta chevron, sleeve shells over dark arms, glove cuffs with a cyan band, flat gloves, a face shell with a cyan visor under the octagonal brim hat with crown and cyan band, a trowel with a light blade, the pad with its cyan edge light, a faceted trug with two hologram shards, and the companion shard hovering behind the back.", "Paneelstufe: eine Gärtnerin im Platten-Arbeitsanzug mit einer Schale je Körperteil, kniend auf einem Kissen: Oberschenkelschalen mit Knieflickenplatten, Beinschienen, Clogs mit Zehenkappen, eine Taillenschale unter cyanfarbener Fuge, eine Brustschale mit magentafarbenem Winkel, Ärmelschalen über dunklen Armen, Handschuhstulpen mit Cyanband, flache Handschuhe, eine Gesichtsschale mit cyanfarbenem Visier unter dem achteckigen Krempenhut mit Krone und cyanfarbenem Band, eine Kelle mit Lichtblatt, das Kissen mit cyanfarbenem Kantenlicht, ein facettierter Korb mit zwei Hologrammsplittern und der Begleitsplitter, der hinter dem Rücken schwebt."),
        proportions=("Kneeling height about 1.03 m, the hat brim 0.4 m across, the pad 0.76 m by 0.4 m, the trug 0.5 m across; no plate under 0.06 m, light strips of 0.025 m, the trowel blade thickened to 0.025 m.", "Kniehöhe etwa 1,03 m, die Hutkrempe 0,4 m breit, das Kissen 0,76 m mal 0,4 m, der Korb 0,5 m breit; keine Platte unter 0,06 m, Lichtstreifen von 0,025 m, das Kellenblatt auf 0,025 m verdickt."),
        simplified=("Knee joint, greave and ankle cuff are one shell, clog and sole are one plate, pauldron, sleeve and roll are one shell, breast plate and collar are part of the chest shell, glove and thumb are one plate, the face is one shell, the trug has two tiers, the trowel is handle and blade.", "Kniegelenk, Beinschiene und Knöchelmanschette sind eine Schale, Clog und Sohle sind eine Platte, Schulterstück, Ärmel und Aufschlag sind eine Schale, Brustplatte und Kragen gehören zur Brustschale, Handschuh und Daumen sind eine Platte, das Gesicht ist eine Schale, der Korb hat zwei Stufen, die Kelle ist Griff und Blatt."),
        omitted=("Magenta soles and comm nodes, shin and spine lights, trug rim and handles, the third weed shard, hinge pins, the eye of the shard.", "Magentafarbene Sohlen und Funkknoten, Schienbein- und Rückenlichter, Korbrand und Griffe, der dritte Unkrautsplitter, Gelenkbolzen, das Auge des Splitters."))


scale50()
scale100()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset, at 1:50 and 1:100 (the asset is not drawn at 1:200 and 1:500): every part is one solid on its bone, the same in the body and in the three drawings; pad, trug and trowel hang on their own bones.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert, in 1:50 und 1:100 (das Asset ist in 1:200 und 1:500 nicht gezeichnet): jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; Kissen, Korb und Kelle hängen an eigenen Knochen."))
