"""🥾️ Manga hiker with trekking poles, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a spot-black beanie with a white turned-up brim over a black spiky fringe, large eyes, a white softshell crossed by black pack straps, a screentone daypack with a black lid, screentone trousers with a black shadow plane, black boots and gloves, and two poles as black strokes at their true thickness."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the hiker with trekking poles: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Jacket, pack, limbs, fists and poles are boxy bodies bound to their bones, so standing, resting on the poles and the uphill stride are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig des Wanderers mit Trekkingstöcken gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Jacke, Rucksack, Gliedmaßen, Fäuste und Stöcke sind kantige Körper an ihren Knochen, Stehen, Ruhen auf den Stöcken und Bergaufschritt sind Projektionen einer Figur.",
)

CLOTH = {"50": "tone-dark", "100": "tone-dark", "200": "tone-dark", "500": "black"}
PACK = {"50": "tone-dark", "100": "tone-dark", "200": "black", "500": "black"}


def trunk(scale):
    """🎒️ The bodies of the trunk and the daypack as rows."""
    rich = scale in ("50", "100")
    light = {"region": "jacket", **({"shade": ("tone-light", 0.5 if scale == "200" else 0.26, 0.4 if scale == "200" else 0.2, 0.14), "keep": 0.62, "proud": 0.27} if scale != "500" else {})}
    hips = [(-0.005, 0.86, 0, 0.115, 0.158), (-0.005, 0.98, 0, 0.118, 0.16), (0.0, 1.085, 0, 0.11, 0.155)]
    jacket = [(0.002, 0.935, 0, 0.132, 0.19), (0.002, 1.1, 0, 0.13, 0.186), (0.003, 1.3, 0, 0.136, 0.196), (0.004, 1.47, 0, 0.138, 0.2), (0.004, 1.562, 0, 0.09, 0.125)]
    neck = ("neck", "neck", "white", "y", [(0.0, 1.52, 0, 0.058, 0.058), (0.016, 1.66, 0, 0.052, 0.052)], 2.5, "skin", {})
    collar = ("collar", "neck", "white", "y", [(0.0, 1.5, 0, 0.086, 0.1), (0.005, 1.602, 0, 0.07, 0.074)], 3, "softshell", {"dz": 0.004})
    pack = [(-0.2, 1.065, 0, 0.07, 0.13), (-0.215, 1.2, 0, 0.098, 0.15), (-0.217, 1.45, 0, 0.098, 0.148), (-0.202, 1.57, 0, 0.07, 0.12)]
    lid = ("daypack-lid", "daypack", "black", "y", [(-0.214, 1.47, 0, 0.101, 0.152), (-0.203, 1.572, 0, 0.073, 0.124)], 5, "pack-nylon", {"dz": 0.002})
    side = {"shade": ("black", 0, 0), "keep": 0.7, "proud": 0.19} if rich else {}
    if scale == "50":
        return [("hips", "pelvis", CLOTH[scale], "y", hips, 3, "trekking-trouser", {}), ("jacket", "torso", "white", "y", jacket, 4, "softshell", light), neck, collar, ("daypack", "daypack", PACK[scale], "y", pack, 5, "pack-nylon", side), lid]
    if scale == "100":
        return [("hips", "pelvis", CLOTH[scale], "y", [hips[0], hips[2]], 3, "trekking-trouser", {}), ("jacket", "torso", "white", "y", [jacket[0], jacket[2], jacket[3], jacket[4]], 4, "softshell", light), neck, collar, ("daypack", "daypack", PACK[scale], "y", [pack[0], pack[1], pack[3]], 5, "pack-nylon", side), lid]
    if scale == "200":
        return [("hips", "pelvis", CLOTH[scale], "y", [hips[0], hips[2]], 3, "trekking-trouser", {}), ("jacket", "torso", "white", "y", [jacket[0], jacket[3], (0.004, 1.6, 0, 0.08, 0.1)], 4, "softshell", light), neck, ("daypack", "daypack", "black", "y", [pack[1], (-0.215, 1.57, 0, 0.098, 0.14)], 5, "pack-nylon", {})]
    return [("jacket", "torso", "white", "y", [(0.002, 0.9, 0, 0.132, 0.19), jacket[3], (0.008, 1.64, 0, 0.07, 0.08)], 4, "softshell", light), ("daypack", "daypack", "black", "y", [(-0.215, 1.065, 0, 0.099, 0.15), (-0.215, 1.57, 0, 0.099, 0.15)], 5, "pack-nylon", {})]


def limbs(s, sfx, scale):
    """🦵️ The bodies of one side as rows; `s` is +1 for the left and -1 for the right."""
    z, zb, za = 0.093 * s, 0.096 * s, 0.185 * s
    ink = CLOTH[scale]
    far = s > 0
    rich = scale in ("50", "100")
    leg = {"region": f"leg-{sfx}", **({"shade": ("black", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "black"} if far and rich else {})}
    arm = {"region": f"arm-{sfx}", **({"shade": ("tone-light", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "tone-light"} if far and rich else {})}
    thigh = [(0.0, 0.985, 0.09 * s, 0.098, 0.086), (0.0, 0.75, 0.091 * s, 0.088, 0.078), (-0.004, 0.5, z, 0.07, 0.064)]
    shank = [(-0.004, 0.56, z, 0.072, 0.064), (-0.006, 0.35, z, 0.066, 0.06), (-0.004, 0.14, z, 0.056, 0.054)]
    boot = [(-0.066, 0.07, zb, 0.07, 0.046), (0.0, 0.076, zb, 0.076, 0.052), (0.09, 0.058, zb, 0.058, 0.054), (0.186, 0.04, zb, 0.04, 0.054)]
    toe = [(0.178, 0.04, zb, 0.04, 0.054), (0.225, 0.034, zb, 0.034, 0.05), (0.252, 0.026, zb, 0.026, 0.034)]
    sleeve = [(0.0, 1.545, 0.176 * s, 0.048, 0.05), (0.0, 1.49, 0.186 * s, 0.064, 0.068), (0.0, 1.33, 0.19 * s, 0.062, 0.064), (0.0, 1.13, 0.19 * s, 0.054, 0.052)]
    fore = [(0.0, 1.18, 0.188 * s, 0.054, 0.05), (-0.002, 1.04, 0.186 * s, 0.05, 0.047), (-0.002, 0.885, za, 0.045, 0.042)]
    fist = [(-0.004, 0.9, za, 0.034, 0.036), (-0.012, 0.85, za, 0.044, 0.046), (-0.014, 0.79, za, 0.042, 0.046), (-0.012, 0.757, za, 0.03, 0.036)]
    rows = []
    add = lambda id, bone, *rest: rows.append((f"{id}-{sfx}", f"{bone}-{sfx}", *rest))
    if scale == "50":
        add("thigh", "thigh", ink, "y", thigh, 3, "trekking-trouser", leg)
        add("shank", "shank", ink, "y", shank, 3, "trekking-trouser", leg)
        add("boot", "foot", "black", "x", boot, 4, "leather-hiking-boot", {})
        add("boot-toe", "toe", "black", "x", toe, 4, "leather-hiking-boot", {})
        add("boot-cuff", "shank", "white", "y", [(-0.004, 0.168, z, 0.059, 0.057), (-0.004, 0.136, z, 0.061, 0.058)], 3, "cotton-sock", {"role": "detail", "dz": 0.002})
        add("sole", "foot", "white", "x", [(-0.02, 0.008, zb, 0.008, 0.055), (0.186, 0.008, zb, 0.008, 0.056)], 6, "leather-hiking-boot", {"role": "detail", "dz": 0.003})
        add("sole-toe", "toe", "white", "x", [(0.178, 0.008, zb, 0.008, 0.056), (0.244, 0.007, zb, 0.007, 0.04)], 6, "leather-hiking-boot", {"role": "detail", "dz": 0.003})
        add("sleeve", "arm", "white", "y", sleeve, 3, "softshell", arm)
        add("sleeve-fore", "forearm", "white", "y", fore, 3, "softshell", arm)
        add("fist", "hand", "black", "y", fist, 3.5, "liner-glove", {})
        add("pole-grip", "pole", "black", "x", [(0.066, 0.839, za, 0.0165, 0.0165), (-0.066, 0.839, za, 0.015, 0.015)], 2, "cork-grip", {})
        add("pole", "pole", "black", "x", [(-0.06, 0.839, za, 0.008, 0.008), (-0.6, 0.839, za, 0.008, 0.008), (-1.02, 0.839, za, 0.006, 0.006), (-1.035, 0.839, za, 0.003, 0.003)], 2, "pole-aluminium", {})
        add("pole-basket", "pole", "black", "x", [(-0.962, 0.839, za, 0.026, 0.026), (-0.974, 0.839, za, 0.026, 0.026)], 2, "pole-aluminium", {"role": "detail"})
    elif scale == "100":
        add("thigh", "thigh", ink, "y", [thigh[0], thigh[2]], 3, "trekking-trouser", leg)
        add("shank", "shank", ink, "y", [shank[0], shank[2]], 3, "trekking-trouser", leg)
        add("boot", "foot", "black", "x", [boot[0], boot[1], boot[3]], 4, "leather-hiking-boot", {})
        add("boot-toe", "toe", "black", "x", [toe[0], toe[2]], 4, "leather-hiking-boot", {})
        add("sleeve", "arm", "white", "y", [sleeve[0], sleeve[1], sleeve[3]], 3, "softshell", arm)
        add("sleeve-fore", "forearm", "white", "y", [fore[0], fore[2]], 3, "softshell", arm)
        add("fist", "hand", "black", "y", [fist[0], fist[1], fist[3]], 3.5, "liner-glove", {})
        add("pole-grip", "pole", "black", "x", [(0.066, 0.839, za, 0.0165, 0.0165), (-0.066, 0.839, za, 0.015, 0.015)], 2, "cork-grip", {})
        add("pole", "pole", "black", "x", [(-0.06, 0.839, za, 0.008, 0.008), (-1.035, 0.839, za, 0.007, 0.007)], 2, "pole-aluminium", {})
        add("pole-basket", "pole", "black", "x", [(-0.96, 0.839, za, 0.026, 0.026), (-0.976, 0.839, za, 0.026, 0.026)], 2, "pole-aluminium", {"role": "detail"})
    elif scale == "200":
        add("thigh", "thigh", ink, "y", [thigh[0], thigh[2]], 3, "trekking-trouser", leg)
        add("shank", "shank", ink, "y", [shank[0], shank[2]], 3, "trekking-trouser", leg)
        add("boot", "foot", "black", "x", [(-0.066, 0.074, zb, 0.074, 0.05), (0.186, 0.044, zb, 0.044, 0.054)], 4, "leather-hiking-boot", {})
        add("boot-toe", "toe", "black", "x", [(0.178, 0.044, zb, 0.044, 0.054), (0.252, 0.03, zb, 0.03, 0.038)], 4, "leather-hiking-boot", {})
        add("sleeve", "arm", "white", "y", [(0.0, 1.535, 0.186 * s, 0.06, 0.068), sleeve[3]], 3, "softshell", arm)
        add("sleeve-fore", "forearm", "white", "y", [fore[0], fore[2]], 3, "softshell", arm)
        add("fist", "hand", "black", "y", [(-0.006, 0.9, za, 0.04, 0.042), (-0.014, 0.757, za, 0.04, 0.044)], 3.5, "liner-glove", {})
        add("pole", "pole", "black", "x", [(0.066, 0.839, za, 0.0165, 0.0165), (-0.066, 0.839, za, 0.012, 0.012), (-1.035, 0.839, za, 0.008, 0.008)], 2, "pole-aluminium", {})
    else:
        add("thigh", "thigh", ink, "y", [thigh[0], (-0.004, 0.5, z, 0.074, 0.07)], 3, "trekking-trouser", leg)
        add("shank", "shank", ink, "y", [(-0.004, 0.56, z, 0.074, 0.07), (-0.004, 0.14, z, 0.06, 0.058)], 3, "trekking-trouser", leg)
        add("boot", "foot", "black", "x", [(-0.066, 0.074, zb, 0.074, 0.054), (0.186, 0.05, zb, 0.05, 0.056)], 4, "leather-hiking-boot", {})
        add("boot-toe", "toe", "black", "x", [(0.176, 0.05, zb, 0.05, 0.056), (0.252, 0.04, zb, 0.04, 0.046)], 4, "leather-hiking-boot", {})
        add("sleeve", "arm", "white", "y", [(0.0, 1.535, 0.19 * s, 0.062, 0.07), (0.0, 1.13, 0.19 * s, 0.058, 0.058)], 3, "softshell", arm)
        add("sleeve-fore", "forearm", "white", "y", [(0.0, 1.18, 0.188 * s, 0.058, 0.058), (-0.002, 0.885, za, 0.05, 0.05)], 3, "softshell", arm)
        add("fist", "hand", "black", "y", [(-0.006, 0.9, za, 0.046, 0.05), (-0.014, 0.757, za, 0.044, 0.05)], 3.5, "liner-glove", {})
        add("pole", "pole", "black", "x", [(0.066, 0.839, za, 0.0165, 0.0165), (-1.035, 0.839, za, 0.01, 0.01)], 2, "pole-aluminium", {})
    reach = ("sleeve-fore", "fist", "pole", "knuckles")
    return [row[:7] + ({**row[7], "lift": {"front": 0.2}},) if row[0].startswith(reach) else row for row in rows]


def strokes(scale):
    """🖋️ The straps, zip and folds as thin bodies on the surface."""
    wide = 0.016 if scale == "50" else 0.02
    rows = []
    for sfx, s in SIDES:
        rows.append((f"strap-{sfx}", "torso", "black", "y", ribbon([(0.108, 1.556, 0.086 * s), (0.141, 1.46, 0.105 * s), (0.139, 1.3, 0.115 * s), (0.132, 1.12, 0.122 * s)], 0.005, wide), 2, "pack-nylon", {"role": "detail", "dz": 0.001}))
    if scale == "50":
        rows.append(("chest-strap", "torso", "black", "z", ribbon([(0.141, 1.38, -0.108), (0.143, 1.38, 0.0), (0.141, 1.38, 0.108)], 0.004, 0.006), 2, "pack-nylon", {"role": "texture", "dz": 0.001}))
        rows.append(("zip", "torso", "black", "y", ribbon([(0.102, 1.556, 0.0), (0.143, 1.45, 0.0), (0.139, 1.2, 0.0), (0.135, 0.95, 0.0)], 0.003, 0.004), 2, "softshell", {"role": "texture", "dz": 0.001}))
        rows.append(("lid-buckle", "daypack", "white", "y", ribbon([(-0.316, 1.52, 0.0), (-0.318, 1.48, 0.0), (-0.317, 1.44, 0.0)], 0.003, 0.012), 2, "pack-nylon", {"role": "texture", "dz": 0.001}))
        for sfx, s in SIDES:
            rows.append((f"knee-fold-{sfx}", f"shank-{sfx}", "white", "z", ribbon([(0.066, 0.542, 0.093 * s - 0.045), (0.07, 0.528, 0.093 * s), (0.066, 0.537, 0.093 * s + 0.045)], 0.004, 0.005), 2, "trekking-trouser", {"role": "texture", "dz": 0.001}))
            rows.append((f"elbow-fold-{sfx}", f"sleeve-fore-{sfx}".replace("sleeve-fore", "forearm"), "black", "z", ribbon([(-0.052, 1.165, 0.188 * s - 0.03), (-0.056, 1.15, 0.188 * s), (-0.052, 1.16, 0.188 * s + 0.03)], 0.004, 0.005), 2, "softshell", {"role": "texture", "dz": 0.001, "lift": {"front": 0.2}}))
            rows.append((f"knuckles-{sfx}", f"hand-{sfx}", "white", "z", ribbon([(0.03, 0.83, 0.185 * s - 0.03), (0.033, 0.826, 0.185 * s), (0.03, 0.83, 0.185 * s + 0.03)], 0.003, 0.004), 2, "liner-glove", {"role": "texture", "dz": 0.001, "lift": {"front": 0.2}}))
    return rows


def rows_of(scale):
    rows = trunk(scale)
    for sfx, s in SIDES:
        rows += limbs(s, sfx, scale)
    if scale in ("50", "100"):
        rows += strokes(scale)
    return rows


ZE, ZF, ZP = 3.09, 3.21, 4.82
BRIM_E = [(-0.086, 1.706), (-0.085, 1.746), (0.06, 1.757), (0.137, 1.747), (0.138, 1.71), (0.06, 1.719)]
BRIM_F = [(-0.087, 1.706), (-0.088, 1.749), (0.088, 1.749), (0.087, 1.706), (0, 1.717)]
BRIM_P = [(0.138, 0), (0.12, -0.05), (0.07, -0.084), (0.01, -0.087), (-0.05, -0.07), (-0.086, -0.03), (-0.086, 0.03), (-0.05, 0.07), (0.01, 0.087), (0.07, 0.084), (0.12, 0.05)]


def head50(a):
    a.el("chin-shadow", "neck", P([(0.016, 1.61), (0.086, 1.588), (0.07, 1.566), (0.026, 1.58)]), "black", role="texture", z=ZE - 0.001)
    a.el("face", "head", G([(0.084, 1.586), (0.012, 1.608), (-0.044, 1.648, "s"), (-0.07, 1.71, "s"), (-0.04, 1.75), (0.1, 1.75), (0.108, 1.728), (0.107, 1.714), (0.13, 1.676), (0.11, 1.667), (0.114, 1.648), (0.106, 1.64), (0.11, 1.628), (0.104, 1.604, "s")]), "white", z=ZE)
    a.el("mouth", "head", K([(0.084, 1.638), (0.098, 1.633), (0.108, 1.64)], 0.005, peak=0.7), "black", role="texture", z=ZE + 0.001)
    a.el("lash", "head", K([(0.06, 1.698), (0.084, 1.707), (0.103, 1.697)], 0.009, peak=0.45), "black", role="texture", z=ZE + 0.001)
    a.el("iris", "head", E(0.088, 1.686, 0.01, 0.016), "black", role="texture", z=ZE + 0.001)
    a.el("eye-glint", "head", E(0.085, 1.692, 0.004, 0.0045), "white", role="texture", z=ZE + 0.002)
    a.el("hair-nape", "head", P([(-0.08, 1.71), (-0.093, 1.672), (-0.068, 1.682), (-0.072, 1.64), (-0.044, 1.662), (-0.028, 1.71)]), "black", z=ZE + 0.004)
    a.el("fringe", "head", P([(0.066, 1.714), (0.082, 1.69), (0.092, 1.712), (0.103, 1.693), (0.112, 1.716)]), "black", z=ZE + 0.004)
    a.el("ear", "head", G([(-0.012, 1.71), (0.004, 1.716, "s"), (0.012, 1.694, "s"), (0.002, 1.664), (-0.01, 1.676)]), "white", role="detail", z=ZE + 0.005)
    a.el("beanie", "head", P([(-0.082, 1.74), (-0.086, 1.776), (-0.06, 1.806), (-0.01, 1.819), (0.05, 1.817), (0.1, 1.798), (0.127, 1.768), (0.13, 1.742), (0.06, 1.75)]), "black", z=ZE + 0.006)
    a.el("beanie-glint", "head", P([(-0.03, 1.786), (-0.008, 1.802), (0.014, 1.788), (0.036, 1.802), (0.058, 1.786), (0.036, 1.79), (0.014, 1.776), (-0.008, 1.79)]), "white", role="texture", z=ZE + 0.007)
    a.el("beanie-brim", "head", P(BRIM_E), "white", z=ZE + 0.008)
    for i, x in enumerate((-0.05, -0.01, 0.03, 0.07, 0.108)):
        a.el(f"brim-rib-{i + 1}", "head", K([(x, 1.712 + 0.01 * (x > 0.04)), (x + 0.002, 1.75)], 0.004, peak=0.5), "black", role="texture", z=ZE + 0.009)

    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.07, 1.714), (s * 0.087, 1.72, "s"), (s * 0.09, 1.694, "s"), (s * 0.072, 1.668)]), "white", role="detail", z=ZF - 0.0005)
    a.fr("face", "head", G([(0, 1.586), (0.044, 1.61), (0.07, 1.662, "s"), (0.074, 1.71), (0.07, 1.75), (-0.07, 1.75), (-0.074, 1.71), (-0.07, 1.662, "s"), (-0.044, 1.61)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"lash-{sfx}", "head", K([(s * 0.057, 1.697), (s * 0.035, 1.708), (s * 0.013, 1.698)], 0.009, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr(f"iris-{sfx}", "head", E(s * 0.035, 1.686, 0.012, 0.017), "black", role="texture", z=ZF + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.035 - 0.004, 1.693, 0.0045, 0.005), "white", role="texture", z=ZF + 0.002)
    a.fr("nose", "head", P([(0.0, 1.662), (0.009, 1.646), (-0.001, 1.649)]), "black", role="texture", z=ZF + 0.001)
    a.fr("mouth", "head", K([(-0.022, 1.63), (0, 1.622), (0.022, 1.63)], 0.006, peak=0.5), "black", role="texture", z=ZF + 0.001)
    a.fr("fringe", "head", P([(-0.052, 1.716), (-0.04, 1.694), (-0.028, 1.712), (-0.014, 1.69), (0, 1.712), (0.014, 1.692), (0.028, 1.712), (0.04, 1.696), (0.052, 1.716), (0, 1.724)]), "black", z=ZF + 0.003)
    a.fr("beanie", "head", P([(-0.086, 1.742), (-0.08, 1.785), (-0.045, 1.812), (0, 1.819), (0.045, 1.812), (0.08, 1.785), (0.086, 1.742)]), "black", z=ZF + 0.004)
    a.fr("beanie-glint", "head", P([(-0.04, 1.784), (-0.02, 1.798), (0, 1.784), (0.02, 1.798), (0.04, 1.784), (0.04, 1.774), (0.02, 1.788), (0, 1.774), (-0.02, 1.788), (-0.04, 1.774)]), "white", role="texture", z=ZF + 0.005)
    a.fr("beanie-brim", "head", P(BRIM_F), "white", z=ZF + 0.006)
    for i, x in enumerate((-0.06, -0.03, 0.0, 0.03, 0.06)):
        a.fr(f"brim-rib-{i + 1}", "head", K([(x, 1.716 - 0.006 * abs(x) / 0.06), (x, 1.75)], 0.004, peak=0.5), "black", role="texture", z=ZF + 0.007)

    a.pl("beanie-brim", "head", P(BRIM_P), "white", z=ZP + 0.003)
    a.pl("beanie", "head", P([(0.118, 0), (0.102, -0.042), (0.062, -0.07), (0.012, -0.072), (-0.036, -0.058), (-0.066, -0.025), (-0.066, 0.025), (-0.036, 0.058), (0.012, 0.072), (0.062, 0.07), (0.102, 0.042)]), "black", z=ZP + 0.004)
    a.pl("beanie-glint", "head", P([(0.02, 0.04), (0.036, 0.02), (0.02, 0.0), (0.036, -0.02), (0.02, -0.04), (0.008, -0.04), (0.024, -0.02), (0.008, 0.0), (0.024, 0.02), (0.008, 0.04)]), "white", role="texture", z=ZP + 0.005)


def head100(a):
    a.el("face", "head", G([(0.084, 1.586), (0.012, 1.608), (-0.044, 1.648, "s"), (-0.07, 1.71, "s"), (-0.04, 1.75), (0.1, 1.75), (0.108, 1.72), (0.13, 1.676), (0.11, 1.662), (0.104, 1.604, "s")]), "white", z=ZE)
    a.el("eye", "head", P([(0.062, 1.702), (0.104, 1.698), (0.098, 1.67), (0.078, 1.67)]), "black", role="texture", z=ZE + 0.001)
    a.el("hair-nape", "head", P([(-0.08, 1.71), (-0.096, 1.668), (-0.066, 1.676), (-0.07, 1.636), (-0.028, 1.71)]), "black", z=ZE + 0.004)
    a.el("fringe", "head", P([(0.064, 1.716), (0.086, 1.684), (0.112, 1.716)]), "black", z=ZE + 0.004)
    a.el("beanie", "head", P([(-0.082, 1.74), (-0.086, 1.776), (-0.06, 1.806), (-0.01, 1.819), (0.05, 1.817), (0.1, 1.798), (0.13, 1.742), (0.06, 1.75)]), "black", z=ZE + 0.006)
    a.el("beanie-brim", "head", P(BRIM_E), "white", z=ZE + 0.008)
    a.fr("face", "head", G([(0, 1.586), (0.044, 1.61), (0.07, 1.662, "s"), (0.074, 1.71), (0.07, 1.75), (-0.07, 1.75), (-0.074, 1.71), (-0.07, 1.662, "s"), (-0.044, 1.61)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.702), (s * 0.012, 1.7), (s * 0.02, 1.67), (s * 0.048, 1.668)]), "black", role="texture", z=ZF + 0.001)
    a.fr("nose", "head", P([(0.0, 1.664), (0.011, 1.644), (-0.002, 1.648)]), "black", role="texture", z=ZF + 0.001)
    a.fr("fringe", "head", P([(-0.052, 1.716), (-0.03, 1.69), (-0.012, 1.712), (0.01, 1.686), (0.03, 1.712), (0.052, 1.716), (0, 1.724)]), "black", z=ZF + 0.003)
    a.fr("beanie", "head", P([(-0.086, 1.742), (-0.08, 1.785), (-0.045, 1.812), (0, 1.819), (0.045, 1.812), (0.08, 1.785), (0.086, 1.742)]), "black", z=ZF + 0.004)
    a.fr("beanie-brim", "head", P(BRIM_F), "white", z=ZF + 0.006)
    a.pl("beanie-brim", "head", P(BRIM_P), "white", z=ZP + 0.003)
    a.pl("beanie", "head", P([(0.116, 0), (0.094, -0.05), (0.03, -0.072), (-0.04, -0.056), (-0.066, 0.0), (-0.04, 0.056), (0.03, 0.072), (0.094, 0.05)]), "black", z=ZP + 0.004)


def head200(a):
    a.el("face", "head", P([(0.084, 1.586), (0.012, 1.608), (-0.06, 1.66), (-0.07, 1.72), (0.1, 1.74), (0.13, 1.676), (0.104, 1.606)]), "white", z=ZE)
    a.el("eye", "head", P([(0.042, 1.704), (0.112, 1.704), (0.118, 1.676), (0.044, 1.674)]), "black", role="texture", z=ZE + 0.001)
    a.el("beanie", "head", P([(-0.086, 1.712), (-0.096, 1.668), (-0.066, 1.69), (-0.04, 1.722), (0.06, 1.722), (0.138, 1.712), (0.13, 1.77), (0.09, 1.806), (0.02, 1.819), (-0.05, 1.808), (-0.086, 1.776)]), "black", z=ZE + 0.006)
    a.fr("face", "head", P([(0, 1.586), (0.048, 1.614), (0.074, 1.69), (0.07, 1.74), (-0.07, 1.74), (-0.074, 1.69), (-0.048, 1.614)]), "white", z=ZF)
    a.fr("eye", "head", P([(-0.07, 1.704), (0.07, 1.704), (0.066, 1.676), (-0.066, 1.676)]), "black", role="texture", z=ZF + 0.001)
    a.fr("beanie", "head", P([(-0.087, 1.712), (-0.086, 1.78), (-0.045, 1.814), (0.045, 1.814), (0.086, 1.78), (0.087, 1.712), (0, 1.724)]), "black", z=ZF + 0.004)
    a.pl("beanie", "head", P([(0.138, 0), (0.1, -0.07), (0.01, -0.087), (-0.06, -0.06), (-0.094, 0.0), (-0.06, 0.06), (0.01, 0.087), (0.1, 0.07)]), "black", z=ZP + 0.004)


def head500(a):
    a.el("face", "head", P([(0.084, 1.59), (-0.02, 1.62), (-0.06, 1.72), (0.11, 1.73), (0.13, 1.676)]), "white", z=ZE)
    a.el("beanie", "head", P([(-0.086, 1.72), (-0.1, 1.66), (-0.05, 1.716), (0.138, 1.716), (0.12, 1.79), (0.03, 1.821), (-0.06, 1.8)]), "black", z=ZE + 0.006)
    a.fr("face", "head", P([(0, 1.59), (0.068, 1.64), (0.074, 1.73), (-0.074, 1.73), (-0.068, 1.64)]), "white", z=ZF)
    a.fr("beanie", "head", P([(-0.087, 1.716), (-0.084, 1.79), (-0.03, 1.821), (0.03, 1.821), (0.084, 1.79), (0.087, 1.716)]), "black", z=ZF + 0.004)
    a.pl("beanie", "head", P([(0.138, 0), (0.09, -0.08), (-0.03, -0.08), (-0.1, 0.0), (-0.03, 0.08), (0.09, 0.08)]), "black", z=ZP + 0.004)


def draw(a, scale):
    k = Kit(a.slug)
    lay(a, k, rows_of(scale))
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a)


def model(m, scale):
    k = Kit(m.slug)
    build(m, k, rows_of(scale), scale)
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.07, 1.592, 0, 0.03, 0.03), (0.026, 1.67, 0, 0.1, 0.074), (0.022, 1.73, 0, 0.09, 0.072)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.08, 1.59, 0, 0.02, 0.016), (0.052, 1.62, 0, 0.056, 0.05), (0.024, 1.68, 0, 0.086, 0.074), (0.02, 1.745, 0, 0.09, 0.076)], exponent=2.3)
        m.cap("nose", "head", "white", (0.102, 1.682, 0), (0.13, 1.676, 0), 0.012, 0, role="detail")
    if scale in ("50", "100"):
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.1, 1.686, 0.035 * s), (0.007, 0.016, 0.012) if scale == "50" else (0.009, 0.017, 0.021), rot=[("y", -22 * s)], role="detail")
            if scale == "50":
                m.ball(f"eye-glint-{sfx}", "head", "white", (0.106, 1.693, 0.035 * s - 0.004), (0.0035, 0.0045, 0.004), role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (0.0, 1.692, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
        if scale == "50":
            m.ball("mouth", "head", "black", (0.1, 1.632, 0), (0.006, 0.003, 0.02), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.066, 1.676, 0, 0.05, 0.068), (0.066, 1.704, 0, 0.05, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    if scale in ("50", "100"):
        m.ball("hair-nape", "head", "black", (-0.046, 1.692, 0), (0.036, 0.04, 0.068))
        spikes(m, "head", "black", (-0.04, 1.7, 0), [((-0.093, 1.672, 0.024), 0.02), ((-0.072, 1.64, -0.02), 0.02), ((-0.088, 1.655, -0.03), 0.016)] if scale == "50" else [((-0.096, 1.668, 0.02), 0.026), ((-0.07, 1.636, -0.02), 0.026)], prefix="hair-spike")
        for i, z in enumerate((-0.036, -0.012, 0.012, 0.036) if scale == "50" else (-0.026, 0.0, 0.026)):
            m.cap(f"fringe-{i + 1}", "head", "black", (0.098, 1.716, z), (0.108, 1.69 + 0.004 * (i % 2), z * 1.1), 0.011 if scale == "50" else 0.015, 0)
    else:
        spikes(m, "head", "black", (-0.03, 1.72, 0), [((-0.098, 1.664, 0.0), 0.034)], prefix="hair-spike", start=0.3)
    m.material = "wool-cap"
    rich = scale in ("50", "100")
    m.loft("beanie-brim", "head", "white" if rich else "black", "y", [(0.026, 1.708, 0, 0.112, 0.087), (0.026, 1.75, 0, 0.112, 0.088)], exponent=2.2)
    m.ball("beanie", "head", "black", (0.024, 1.752, 0), (0.106, 0.067, 0.084))
    if scale == "50":
        for i in range(8):
            c, s_ = math.cos(i * math.pi / 4 + 0.39), math.sin(i * math.pi / 4 + 0.39)
            m.cap(f"brim-rib-{i + 1}", "head", "black", (0.026 + 0.113 * c, 1.712, 0.088 * s_), (0.026 + 0.113 * c, 1.748, 0.089 * s_), 0.003, 0.003, role="texture")


DECISIONS = {
    "50": {
        "essence": text(
            "A manga hiker between two poles: a spot-black beanie with a ribbed white brim and a zigzag glint, a black spiky fringe and nape, large eyes with a glint, a white softshell whose side away from the upper-left light is 20 % screentone, crossed by two black pack straps and a chest strap, a daypack in 50 % screentone with a black lid, trousers in 50 % with a black shadow plane, black boots on white soles under a white sock cuff, black glove fists and two poles drawn as black strokes with grip and basket.",
            "Ein Manga-Wanderer zwischen zwei Stöcken: schwarze Mütze mit geripptem weißem Umschlag und Zickzack-Glanz, schwarzer Stachelpony und Nacken, große Augen mit Glanzpunkt, weiße Softshelljacke, deren lichtabgewandte Seite in 20-%-Rasterfolie liegt, gekreuzt von zwei schwarzen Rucksackgurten und einem Brustgurt, Tagesrucksack in 50-%-Rasterfolie mit schwarzem Deckel, Hose in 50 % mit schwarzer Schattenfläche, schwarze Stiefel auf weißen Sohlen unter weißem Sockenrand, schwarze Handschuhfäuste und zwei Stöcke als schwarze Striche mit Griff und Teller.",
        ),
        "proportions": text(
            "Stature, shoulder width, joints, limb lengths, the pack and the 1.10 m poles are the measured ones; the beanie sits 12 % larger than the skull, the eye band lies at 45 % of the face height.",
            "Körpergröße, Schulterbreite, Gelenke, Gliedmaßenlängen, Rucksack und die 1,10-m-Stöcke sind die gemessenen; die Mütze sitzt 12 % größer als der Schädel, das Augenband liegt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Jacket, pack, sleeves, legs and boots are boxy tapered bodies, the same in all three views; each hand is one gloved fist around the grip; straps, zip, knee and elbow folds are single tapered strokes; the poles keep their 16 mm.",
            "Jacke, Rucksack, Ärmel, Beine und Stiefel sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; jede Hand ist eine Handschuhfaust um den Griff; Gurte, Reißverschluss, Knie- und Ellbogenfalten sind einzelne auslaufende Striche; die Stöcke behalten ihre 16 mm.",
        ),
        "omitted": text("Single fingers, wrist loops, laces, pockets, the hip belt, the knit pattern but five ribs, brows under the brim.", "Einzelne Finger, Handschlaufen, Schnürsenkel, Taschen, der Hüftgurt, das Strickmuster bis auf fünf Rippen, die Brauen unter dem Umschlag."),
    },
    "100": {
        "essence": text(
            "The hiker in fewer, bolder shapes: black beanie with a white brim, a black fringe wedge and nape, a black eye wedge, white softshell with one 20 % shadow plane and two black straps, 50 % pack with a black lid, 50 % trousers with a black plane, black boots and fists, the poles black strokes at true width with their baskets.",
            "Der Wanderer in weniger, kräftigeren Formen: schwarze Mütze mit weißem Umschlag, schwarzer Ponykeil und Nacken, schwarzer Augenkeil, weiße Softshelljacke mit einer 20-%-Schattenfläche und zwei schwarzen Gurten, Rucksack in 50 % mit schwarzem Deckel, Hose in 50 % mit schwarzer Fläche, schwarze Stiefel und Fäuste, die Stöcke schwarze Striche in wahrer Breite mit ihren Tellern.",
        ),
        "proportions": text("Measured stature, widths, joints, pack and poles; eye band at 45 % of the face height.", "Gemessene Größe, Breiten, Gelenke, Rucksack und Stöcke; Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; boot and sole are one black wedge; the fist is one block.", "Zwei oder drei Schnitte je Körper; Stiefel und Sohle sind ein schwarzer Keil; die Faust ist ein Block."),
        "omitted": text("Ears, mouth, eye glints, zip, chest strap, sock cuffs, brim ribs and every fold.", "Ohren, Mund, Augenglanz, Reißverschluss, Brustgurt, Sockenränder, Umschlagrippen und jede Falte."),
    },
    "200": {
        "essence": text(
            "A small bold figure: black beanie with one nape spike, the eyes one black dash across the white face, white jacket with one 20 % shadow plane, a spot-black pack, 50 % legs, black boots and fists, two black pole strokes.",
            "Eine kleine, kräftige Figur: schwarze Mütze mit einem Nackenstachel, die Augen ein schwarzer Strich quer über das weiße Gesicht, weiße Jacke mit einer 20-%-Schattenfläche, tiefschwarzer Rucksack, Beine in 50 %, schwarze Stiefel und Fäuste, zwei schwarze Stockstriche.",
        ),
        "proportions": text("Measured stature, widths, joints, pack and poles.", "Gemessene Größe, Breiten, Gelenke, Rucksack und Stöcke."),
        "simplified": text("One body per part; grip and shaft of a pole are one tapering stroke.", "Ein Körper je Teil; Griff und Schaft eines Stocks sind ein sich verjüngender Strich."),
        "omitted": text("Nose stroke, fringe, brim, straps, collar, baskets, soles and every fold.", "Nasenstrich, Pony, Umschlag, Gurte, Kragen, Teller, Sohlen und jede Falte."),
    },
    "500": {
        "essence": text(
            "The hiker as a sign: black beanie with a nape spike on a white face wedge, white jacket, black pack on the back, black legs, feet and fists, the poles two black strokes.",
            "Der Wanderer als Zeichen: schwarze Mütze mit Nackenstachel auf weißem Gesichtskeil, weiße Jacke, schwarzer Rucksack auf dem Rücken, Beine, Füße und Fäuste schwarz, die Stöcke zwei schwarze Striche.",
        ),
        "proportions": text("Measured stature and widths; the poles at their true thickness, never thickened.", "Gemessene Größe und Breiten; die Stöcke in wahrer Dicke, nie verdickt."),
        "simplified": text("Head, jacket, pack and per side sleeve, forearm, fist, thigh, shank, foot, toe and pole.", "Kopf, Jacke, Rucksack und je Seite Ärmel, Unterarm, Faust, Oberschenkel, Unterschenkel, Fuß, Zehen und Stock."),
        "omitted": text("Face, neck, every screentone and every stroke.", "Gesicht, Hals, jede Rasterfolie und jeder Strich."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy white softshell with a 20 % shadow plane standing proud on the faces turned ahead and left, black strap, zip and fold strokes on it, a boxy 50 % pack with a black lid and a black shadow corner, 50 % legs with black planes, a pointed face with inset eyes, a black beanie dome on a ribbed white brim, fringe and nape cones, black boots on white soles, black fists and round poles with grip and basket.",
            "Die Figur der Zeichnung als Körper: kantige weiße Softshelljacke mit 20-%-Schattenfläche, die auf den nach vorn und links gewandten Seiten vorsteht, darauf schwarze Gurt-, Reißverschluss- und Faltenstriche, kantiger Rucksack in 50 % mit schwarzem Deckel und schwarzer Schattenecke, Beine in 50 % mit schwarzen Flächen, spitzes Gesicht mit eingesetzten Augen, schwarze Mützenkuppel auf geripptem weißem Umschlag, Pony- und Nackenkegel, schwarze Stiefel auf weißen Sohlen, schwarze Fäuste und runde Stöcke mit Griff und Teller.",
        ),
        "proportions": text("The measured joints, lengths and widths; beanie, hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Mütze, Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; each hand one fist loft.", "Ein Loft je Abschnitt, an den Gelenken überlappend; jede Hand ein Faust-Loft."),
        "omitted": text("Single fingers, wrist loops, laces, pockets and the hip belt.", "Einzelne Finger, Handschlaufen, Schnürsenkel, Taschen und der Hüftgurt."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy white jacket with one 20 % plane and two strap strokes, 50 % pack with black lid, 50 % legs with black planes, black beanie on a white brim, three fringe cones and two nape cones, inset eyes, black boots, fists and poles with baskets.", "Die 1:100-Zeichnung als Körper: kantige weiße Jacke mit einer 20-%-Fläche und zwei Gurtstrichen, Rucksack in 50 % mit schwarzem Deckel, Beine in 50 % mit schwarzen Flächen, schwarze Mütze auf weißem Umschlag, drei Ponykegel und zwei Nackenkegel, eingesetzte Augen, schwarze Stiefel, Fäuste und Stöcke mit Tellern."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm except the poles at their true section.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm außer den Stöcken in wahrem Querschnitt."),
        "omitted": text("Ears, mouth, glints, zip, chest strap, cuffs, soles and ribs.", "Ohren, Mund, Glanzpunkte, Reißverschluss, Brustgurt, Sockenränder, Sohlen und Rippen."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, black beanie with one nape cone, one black eye band, one 20 % plane on the jacket, black pack, 50 % legs, black boots, fists and poles.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, schwarze Mütze mit einem Nackenkegel, ein schwarzes Augenband, eine 20-%-Fläche an der Jacke, schwarzer Rucksack, Beine in 50 %, schwarze Stiefel, Fäuste und Stöcke."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft; a pole is one loft of three sections.", "Zwei Schnitte je Loft; ein Stock ist ein Loft aus drei Schnitten."),
        "omitted": text("Fringe, brim, straps, collar, baskets and soles.", "Pony, Umschlag, Gurte, Kragen, Teller und Sohlen."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under the black beanie with one nape cone, white jacket and sleeves, black pack, legs, feet, fists and poles.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Mütze mit einem Nackenkegel, Jacke und Ärmel weiß, Rucksack, Beine, Füße, Fäuste und Stöcke schwarz."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Twenty-two bodies of two or three sections.", "Zweiundzwanzig Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, neck and every shadow plane.", "Gesicht, Hals und jede Schattenfläche."),
    },
}
