"""🌱️ Manga kneeling gardener, drawn and modelled by hand at 1:50 and 1:100 (and as a body at 1:200 and 1:500, where the asset has no drawing): a wide white straw hat with a black band over black side locks and a spiky nape knot, large eyes in the brim shadow, a white linen shirt with rolled sleeves, screentone canvas trousers with a black shadow plane, black gloves and clogs, a black kneeling pad, a trowel and a white trug heaped with black spiky weeds."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
VOLUME_ONLY = ("200", "500")
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the kneeling gardener: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Shirt, trousers, limbs, hands, trowel, pad and trug are boxy bodies bound to their bones, so weeding, digging and reaching to the trug are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der knienden Gärtnerin gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Hemd, Hose, Gliedmaßen, Hände, Schaufel, Kniekissen und Korb sind kantige Körper an ihren Knochen, Jäten, Graben und Griff zum Korb sind Projektionen einer Figur.",
)

CANVAS = {"50": "tone-dark", "100": "tone-dark", "200": "tone-dark", "500": "black"}
ARM = {"lift": {"front": 0.2}}
FOOT = {"lift": {"plan": 0.4}}
TROWEL_AXES = ((0.643, 0.766, 0), (0, 0, 1))
TX, TY = 1.02, 0.316


def trunk(scale):
    """👚️ The bodies of the trunk, the pad and the trug as rows."""
    rich = scale in ("50", "100")
    light = {"region": "shirt", **({"shade": ("tone-light", 0.5 if scale == "200" else 0.26, 0.4 if scale == "200" else 0.2, 0.14), "keep": 0.62, "proud": 0.27} if scale != "500" else {})}
    seat = [(-0.027, 0.72, 0, 0.126, 0.168), (-0.027, 0.84, 0, 0.126, 0.17), (-0.02, 0.942, 0, 0.115, 0.162)]
    waist = [(0.01, 0.84, 0, 0.13, 0.164), (0.01, 0.97, 0, 0.128, 0.162), (0.008, 1.11, 0, 0.134, 0.166)]
    shirt = [(0.008, 1.07, 0, 0.134, 0.166), (0.007, 1.22, 0, 0.14, 0.168), (0.007, 1.32, 0, 0.136, 0.166), (-0.004, 1.396, 0, 0.09, 0.11)]
    neck = ("neck", "neck", "white", "y", [(-0.01, 1.36, 0, 0.056, 0.056), (-0.012, 1.45, 0, 0.052, 0.052)], 2.5, "skin", {})
    pad = ("pad", "pad", "black", "x", [(-0.56, 0.336, 0, 0.02, 0.2), (0.2, 0.336, 0, 0.02, 0.2)], 12, "eva-foam", {})
    bowl = [(TX, TY + 0.002, 0, 0.15, 0.16), (TX, TY + 0.084, 0, 0.215, 0.215), (TX, TY + 0.211, 0, 0.249, 0.245)]
    trug = ("trug", "trug", "white", "y", bowl if rich else [bowl[0], bowl[2]], 2.5, "polyethylene", {"shade": ("tone-light", 0.26, 0.2), "keep": 0.7, "proud": 0.19} if rich else {})
    rim = ("trug-rim", "trug", "black", "y", [(TX, TY + 0.184, 0, 0.236, 0.232), (TX, TY + 0.213, 0, 0.24, 0.236)], 2.5, "polyethylene", {"role": "detail", "dz": 0.002, "flat": False})
    heap = ("weeds", "trug", "black", "y", [(TX, TY + 0.19, 0, 0.2, 0.19), (TX + 0.01, TY + 0.255, 0.01, 0.13, 0.13), (TX + 0.01, TY + 0.285, 0.01, 0.05, 0.05)], 2, "still-air", {"dz": 0.004})
    handles = [(f"trug-handle-{sfx}", "trug", "black", "x", [(0.951, TY + 0.204, 0.241 * s, 0.012, 0.009), (TX, TY + 0.249, 0.241 * s, 0.012, 0.009), (1.089, TY + 0.204, 0.241 * s, 0.012, 0.009)], 2, "polyethylene", {}) for sfx, s in SIDES]
    if scale == "50":
        return [pad, ("seat", "pelvis", CANVAS[scale], "y", seat, 3, "canvas", {}), ("shirt-waist", "lumbar", "white", "y", waist, 4, "linen", light), ("shirt", "torso", "white", "y", shirt, 4, "linen", light), neck, trug, rim, heap, *handles]
    if scale == "100":
        return [pad, ("seat", "pelvis", CANVAS[scale], "y", [seat[0], seat[2]], 3, "canvas", {}), ("shirt-waist", "lumbar", "white", "y", [waist[0], waist[2]], 4, "linen", light), ("shirt", "torso", "white", "y", [shirt[0], shirt[2], shirt[3]], 4, "linen", light), neck, trug, rim, heap, *handles]
    return [pad, ("seat", "pelvis", CANVAS[scale], "y", [seat[0], seat[2]], 3, "canvas", {}), ("shirt-waist", "lumbar", "white", "y", [waist[0], waist[2]], 4, "linen", light), ("shirt", "torso", "white", "y", [shirt[0], shirt[2], shirt[3]], 4, "linen", light), neck, trug, heap, *handles]


def limbs(s, sfx, scale):
    """🦵️ The bodies of one side as rows; `s` is +1 for the left and -1 for the right."""
    z, zc, za = 0.09 * s, 0.091 * s, 0.152 * s
    ink = CANVAS[scale]
    far = s > 0
    rich = scale in ("50", "100")
    leg = {"region": f"leg-{sfx}", **({"shade": ("black", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "black"} if far and rich else {})}
    skin = {**({"shade": ("tone-light", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "tone-light"} if far and rich else {})}
    thigh = [(0.006, 0.864, 0.089 * s, 0.098, 0.087), (0.006, 0.62, 0.089 * s, 0.086, 0.077), (0.0, 0.4, z, 0.068, 0.06)]
    shank = [(-0.003, 0.46, z, 0.068, 0.057), (-0.004, 0.27, z, 0.06, 0.054), (-0.003, 0.07, z, 0.05, 0.048)]
    clog = [(-0.07, -0.026, zc, 0.035, 0.044), (0.0, -0.022, zc, 0.039, 0.05), (0.126, -0.03, zc, 0.031, 0.051)]
    toe = [(0.118, -0.03, zc, 0.031, 0.051), (0.175, -0.032, zc, 0.029, 0.048), (0.209, -0.038, zc, 0.023, 0.034)]
    sleeve = [(0.0, 1.35, 0.152 * s, 0.046, 0.048), (0.0, 1.3, 0.16 * s, 0.06, 0.06), (0.0, 1.07, 0.163 * s, 0.056, 0.056)]
    upper = [(0.0, 1.08, 0.162 * s, 0.046, 0.042), (0.0, 0.96, 0.162 * s, 0.044, 0.04)]
    fore = [(0.002, 1.036, za, 0.042, 0.046), (0.002, 0.9, za, 0.04, 0.042), (0.002, 0.79, 0.15 * s, 0.032, 0.034)]
    zg = 0.13 if s > 0 else -0.16
    cuff = [(0.0, 0.802, zg, 0.028, 0.034), (0.0, 0.74, zg, 0.027, 0.034)]
    rows = []
    add = lambda id, bone, *rest: rows.append((f"{id}-{sfx}", f"{bone}-{sfx}", *rest))
    add("thigh", "thigh", ink, "y", thigh if scale == "50" else [thigh[0], thigh[2]], 3, "canvas", leg)
    add("shank", "shank", ink, "y", shank if scale == "50" else [shank[0], shank[2]], 3, "canvas", leg)
    if rich:
        add("sock", "shank", "white", "y", [(-0.002, 0.086, z, 0.04, 0.035), (-0.002, -0.005, z, 0.038, 0.034)], 3, "linen", FOOT)
    add("clog", "foot", "black", "x", clog if rich else [clog[0], clog[2]], 4, "rubber-clog", FOOT)
    add("clog-toe", "toe", "black", "x", toe if scale == "50" else [toe[0], toe[2]], 4, "rubber-clog", FOOT)
    if rich:
        add("upper-arm", "upper-arm", "white", "y", upper, 3, "skin", {**skin, "region": f"arm-{sfx}"})
        add("sleeve", "upper-arm", "white", "y", sleeve if scale == "50" else [sleeve[0], sleeve[1], sleeve[2]], 3, "linen", {**skin, "dz": 0.002, "region": f"sleeve-{sfx}"})
        add("forearm", "forearm", "white", "y", fore if scale == "50" else [fore[0], fore[2]], 3, "skin", {**skin, **ARM, "region": f"arm-{sfx}"})
        add("glove-cuff", "forearm", "black", "y", cuff, 3, "glove", {**ARM, "dz": 0.002})
    else:
        add("sleeve", "upper-arm", "white", "y", [(0.0, 1.345, 0.156 * s, 0.054, 0.056), (0.0, 0.96, 0.162 * s, 0.05, 0.048)], 3, "linen", {})
        add("forearm", "forearm", "white", "y", [(0.002, 1.036, za, 0.046, 0.048), (0.002, 0.77, 0.15 * s, 0.038, 0.04)], 3, "skin", ARM)
    if scale == "50":
        add("sleeve-roll", "upper-arm", "black", "y", [(0.0, 1.088, 0.163 * s, 0.058, 0.058), (0.0, 1.066, 0.163 * s, 0.058, 0.058)], 3, "linen", {"role": "detail", "dz": 0.003})
        add("knee-pad", "shank", "white", "z", ribbon([(0.064, 0.444, z - 0.04), (0.069, 0.428, z), (0.064, 0.444, z + 0.04)], 0.004, 0.006), 2, "canvas", {"role": "texture", "dz": 0.001})
    if s > 0:
        hand = [(-0.003, 0.762, 0.128, 0.022, 0.04), (-0.003, 0.68, 0.124, 0.024, 0.046), (-0.003, 0.6, 0.122, 0.022, 0.04), (-0.003, 0.566, 0.122, 0.014, 0.024)]
        add("hand", "hand", "black", "y", hand if scale == "50" else [hand[0], hand[1], hand[3]] if scale == "100" else [(-0.003, 0.77, 0.128, 0.026, 0.042), (-0.003, 0.566, 0.122, 0.022, 0.034)], 4, "glove", ARM)
        if scale == "50":
            add("thumb", "hand", "black", "y", [(-0.006, 0.732, 0.094, 0.014, 0.012), (-0.006, 0.66, 0.062, 0.011, 0.01)], 3, "glove", ARM)
    else:
        fist = [(-0.004, 0.764, -0.172, 0.034, 0.022), (-0.004, 0.7, -0.174, 0.042, 0.024), (-0.002, 0.64, -0.168, 0.04, 0.028)]
        add("hand", "hand", "black", "y", fist if rich else [(-0.004, 0.77, -0.172, 0.04, 0.026), (-0.002, 0.64, -0.17, 0.042, 0.028)], 4, "glove", ARM)
    return rows


def trowel(scale):
    """🪛️ The trowel in the right hand as rows."""
    handle = ("trowel-handle", "trowel", "black", TROWEL_AXES, [(-0.045, 0.72, -0.16, 0.016, 0.016), (0.06, 0.632, -0.16, 0.014, 0.014)], 2, "polyethylene", ARM)
    blade = [(0.062, 0.63, -0.16, 0.004, 0.012), (0.085, 0.61, -0.16, 0.005, 0.04), (0.14, 0.565, -0.16, 0.005, 0.04), (0.182, 0.53, -0.16, 0.003, 0.004)]
    if scale in ("50", "100"):
        return [handle, ("trowel-blade", "trowel", "white", TROWEL_AXES, blade, 3, "steel", ARM)]
    return [handle, ("trowel-blade", "trowel", "black", TROWEL_AXES, [(0.062, 0.63, -0.16, 0.008, 0.03), (0.14, 0.565, -0.16, 0.008, 0.04), (0.182, 0.53, -0.16, 0.006, 0.01)], 3, "steel", ARM)]


def rows_of(scale):
    rows = trunk(scale)
    for sfx, s in SIDES:
        rows += limbs(s, sfx, scale)
    rows += trowel(scale)
    if scale == "50":
        rows.append(("placket", "torso", "black", "y", ribbon([(0.1, 1.39, 0.0), (0.146, 1.3, 0.0), (0.141, 1.12, 0.0)], 0.003, 0.004), 2, "linen", {"role": "texture", "dz": 0.001}))
        rows.append(("back-fold", "torso", "black", "y", ribbon([(-0.128, 1.33, 0.03), (-0.134, 1.24, 0.02), (-0.127, 1.14, 0.04)], 0.004, 0.005), 2, "linen", {"role": "texture", "dz": 0.001}))
        rows.append(("waist-fold", "lumbar", "black", "x", ribbon([(-0.1, 1.0, -0.166), (-0.03, 0.96, -0.165), (0.05, 0.95, -0.165)], 0.006, 0.004), 2, "linen", {"role": "texture", "dz": 0.001}))
    return rows


WEEDS = {
    "50": [((1.262, TY + 0.25, 0.02), 0.022), ((0.9, TY + 0.3, 0.15), 0.022), ((0.85, TY + 0.25, -0.19), 0.022), ((1.0, TY + 0.34, -0.02), 0.02), ((1.12, TY + 0.315, 0.1), 0.02), ((1.1, TY + 0.29, -0.14), 0.02), ((0.94, TY + 0.31, -0.06), 0.018), ((1.16, TY + 0.27, 0.19), 0.02)],
    "100": [((1.262, TY + 0.25, 0.02), 0.03), ((0.9, TY + 0.3, 0.15), 0.03), ((0.85, TY + 0.25, -0.19), 0.03), ((1.0, TY + 0.34, -0.02), 0.028), ((1.12, TY + 0.31, 0.1), 0.028)],
    "200": [((1.26, TY + 0.25, 0.02), 0.04), ((0.9, TY + 0.3, 0.14), 0.04), ((1.0, TY + 0.34, -0.04), 0.04)],
    "500": [((1.0, TY + 0.34, 0.0), 0.06)],
}
HEAP = (TX, TY + 0.2, 0)
ZE, ZF, ZP = 3.19, 3.2, 4.57
ZTE, ZTF, ZTP = 3.26, 4.28, 3.61


def leaves(scale):
    """🌿️ The weed leaves as spikes from the heap: rows like the bodies."""
    rows = []
    for i, (tip, r) in enumerate(WEEDS[scale]):
        axes, sections = cone(tuple(HEAP[j] + (tip[j] - HEAP[j]) * 0.3 for j in range(3)), tip, r)
        rows.append((f"weed-leaf-{i + 1}", "trug", "black", axes, sections, 2, "still-air", {"dz": 0.004}))
    return rows


def hat(scale):
    """👒️ The straw hat as bodies on the head: `(id, swatch, sections, role, paint order)`."""
    crown = [(-0.002, 1.5, 0, 0.099, 0.081), (-0.002, 1.53, 0, 0.098, 0.08), (-0.002, 1.56, 0, 0.07, 0.058), (-0.002, 1.568, 0, 0.03, 0.025)]
    rows = [("hat-brim", "white", [(-0.002, 1.449, 0, 0.19, 0.19), (-0.002, 1.472, 0, 0.185, 0.185)], "body", 2), ("hat-band", "black", [(-0.002, 1.468, 0, 0.104, 0.086), (-0.002, 1.504, 0, 0.103, 0.085)], "detail", 3), ("hat-crown", "white", crown if scale in ("50", "100") else [crown[0], crown[1], crown[3]], "body", 4)]
    if scale != "500":
        rows.insert(0, ("hat-under", "black", [(-0.002, 1.442, 0, 0.168, 0.168), (-0.002, 1.45, 0, 0.184, 0.184)], "texture", 1))
    return rows


def weeds2d(a, scale):
    a.pl("trug-rim", "trug", E(TX, 0, 0.24, 0.236), "black", role="detail", z=ZTP - 0.066)
    if scale == "50":
        a.pl("weed-vein", "trug", K([(0.9, -0.1), (1.0, 0.0), (1.14, 0.06)], 0.012, peak=0.5), "white", role="texture", z=ZTP + 0.05)


def head(a, scale):
    rich = scale == "50"
    if rich:
        a.el("chin-shadow", "neck", P([(-0.01, 1.344), (0.066, 1.322), (0.05, 1.3), (0.0, 1.314)]), "black", role="texture", z=ZE - 0.001)
        a.el("face", "head", G([(0.066, 1.32), (0.0, 1.342), (-0.06, 1.38, "s"), (-0.086, 1.44, "s"), (-0.06, 1.48), (0.076, 1.48), (0.088, 1.45), (0.09, 1.436), (0.115, 1.404), (0.096, 1.396), (0.099, 1.378), (0.092, 1.37), (0.095, 1.358), (0.088, 1.336, "s")]), "white", z=ZE)
        a.el("mouth", "head", K([(0.066, 1.366), (0.08, 1.362), (0.091, 1.368)], 0.005, peak=0.7), "black", role="texture", z=ZE + 0.001)
        a.el("lash", "head", K([(0.044, 1.43), (0.066, 1.438), (0.086, 1.428)], 0.009, peak=0.45), "black", role="texture", z=ZE + 0.001)
        a.el("iris", "head", E(0.07, 1.418, 0.01, 0.016), "black", role="texture", z=ZE + 0.001)
        a.el("eye-glint", "head", E(0.067, 1.424, 0.004, 0.0045), "white", role="texture", z=ZE + 0.002)
        a.el("hair", "head", P([(0.04, 1.478), (0.03, 1.44), (0.02, 1.462), (0.004, 1.42), (-0.01, 1.455), (-0.03, 1.44), (-0.05, 1.4), (-0.075, 1.372), (-0.1, 1.38), (-0.112, 1.41), (-0.098, 1.44), (-0.108, 1.462), (-0.085, 1.478)]), "black", z=ZE + 0.004)
        a.el("brim-shadow", "head", P([(-0.06, 1.452), (0.09, 1.452), (0.088, 1.44), (0.03, 1.446), (-0.06, 1.446)]), "black", role="texture", z=ZE + 0.005)
    else:
        a.el("face", "head", G([(0.066, 1.32), (0.0, 1.342), (-0.06, 1.38, "s"), (-0.086, 1.44, "s"), (-0.06, 1.48), (0.076, 1.48), (0.09, 1.44), (0.115, 1.404), (0.096, 1.39), (0.088, 1.336, "s")]), "white", z=ZE)
        a.el("eye", "head", P([(0.046, 1.434), (0.088, 1.43), (0.082, 1.402), (0.062, 1.402)]), "black", role="texture", z=ZE + 0.001)
        a.el("hair", "head", P([(0.04, 1.478), (0.022, 1.43), (0.0, 1.46), (-0.04, 1.42), (-0.075, 1.37), (-0.112, 1.404), (-0.098, 1.44), (-0.108, 1.464), (-0.085, 1.478)]), "black", z=ZE + 0.004)
    if rich:
        a.el("straw-1", "head", K([(-0.06, 1.517), (-0.02, 1.548), (0.03, 1.556)], 0.004, peak=0.5), "black", role="texture", z=ZE + 0.009)
        a.el("straw-2", "head", K([(0.02, 1.514), (0.05, 1.535), (0.076, 1.54)], 0.004, peak=0.5), "black", role="texture", z=ZE + 0.009)

    a.fr("face", "head", G([(0, 1.32), (0.042, 1.344), (0.068, 1.396, "s"), (0.073, 1.44), (0.07, 1.48), (-0.07, 1.48), (-0.073, 1.44), (-0.068, 1.396, "s"), (-0.042, 1.344)]), "white", z=ZF)
    for sfx, s in SIDES:
        if rich:
            a.fr(f"lash-{sfx}", "head", K([(s * 0.055, 1.429), (s * 0.034, 1.439), (s * 0.013, 1.43)], 0.009, peak=0.5), "black", role="texture", z=ZF + 0.001)
            a.fr(f"iris-{sfx}", "head", E(s * 0.034, 1.418, 0.012, 0.017), "black", role="texture", z=ZF + 0.001)
            a.fr(f"eye-glint-{sfx}", "head", E(s * 0.034 - 0.004, 1.425, 0.0045, 0.005), "white", role="texture", z=ZF + 0.002)
        else:
            a.fr(f"eye-{sfx}", "head", P([(s * 0.057, 1.434), (s * 0.012, 1.432), (s * 0.02, 1.402), (s * 0.047, 1.4)]), "black", role="texture", z=ZF + 0.001)
        a.fr(f"hair-{sfx}", "head", P([(s * 0.074, 1.478), (s * 0.084, 1.43), (s * 0.07, 1.4), (s * 0.076, 1.37), (s * 0.058, 1.4), (s * 0.052, 1.44), (s * 0.04, 1.478)] if rich else [(s * 0.074, 1.478), (s * 0.084, 1.43), (s * 0.076, 1.366), (s * 0.052, 1.43), (s * 0.04, 1.478)]), "black", z=ZF + 0.004)
    a.fr("nose", "head", P([(0.0, 1.394), (0.009, 1.378), (-0.001, 1.381)] if rich else [(0.0, 1.396), (0.011, 1.376), (-0.002, 1.38)]), "black", role="texture", z=ZF + 0.001)
    if rich:
        a.fr("mouth", "head", K([(-0.02, 1.362), (0, 1.355), (0.02, 1.362)], 0.006, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr("fringe", "head", P([(-0.04, 1.478), (-0.028, 1.452), (-0.014, 1.47), (0, 1.448), (0.014, 1.47), (0.028, 1.452), (0.04, 1.478)]), "black", z=ZF + 0.004)
    a.fr("brim-shadow", "head", P([(-0.072, 1.452), (0.072, 1.452), (0.07, 1.44), (0, 1.446), (-0.07, 1.44)]), "black", role="texture", z=ZF + 0.005)

    if rich:
        a.pl("straw-1", "head", K([(-0.06, -0.03), (-0.01, -0.05), (0.05, -0.02)], 0.005, peak=0.5), "black", role="texture", z=ZP + 0.003)
        a.pl("straw-2", "head", K([(-0.14, 0.08), (-0.06, 0.14), (0.04, 0.15)], 0.006, peak=0.5), "black", role="texture", z=ZP + 0.003)
        a.pl("straw-3", "head", K([(0.12, -0.1), (0.16, -0.02), (0.15, 0.06)], 0.006, peak=0.5), "black", role="texture", z=ZP + 0.003)


def draw(a, scale):
    k = Kit(a.slug)
    lay(a, k, rows_of(scale) + leaves(scale))
    weeds2d(a, scale)
    head(a, scale)
    for id, swatch, sections, role, order in hat(scale):
        for view, z in (("elevation", ZE), ("front", ZF), ("plan", ZP)):
            k.flat(a, (view,), id, "head", swatch, "y", sections, 2, role=role, z=z - 3 + 0.006 + order * 0.001)


def model(m, scale):
    k = Kit(m.slug)
    build(m, k, rows_of(scale) + leaves(scale), scale)
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.05, 1.326, 0, 0.03, 0.03), (0.004, 1.41, 0, 0.09, 0.073), (0.002, 1.47, 0, 0.088, 0.073)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.06, 1.324, 0, 0.02, 0.016), (0.03, 1.352, 0, 0.056, 0.05), (0.004, 1.41, 0, 0.086, 0.073), (0.002, 1.47, 0, 0.088, 0.073)], exponent=2.3)
        m.cap("nose", "head", "white", (0.088, 1.41, 0), (0.115, 1.404, 0), 0.012, 0, role="detail")
    if scale in ("50", "100"):
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.082, 1.418, 0.034 * s), (0.007, 0.016, 0.012) if scale == "50" else (0.009, 0.017, 0.021), rot=[("y", -22 * s)], role="detail")
            if scale == "50":
                m.ball(f"eye-glint-{sfx}", "head", "white", (0.088, 1.425, 0.034 * s - 0.004), (0.0035, 0.0045, 0.004), role="texture")
        if scale == "50":
            m.ball("mouth", "head", "black", (0.084, 1.362, 0), (0.006, 0.003, 0.02), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.05, 1.404, 0, 0.05, 0.066), (0.05, 1.434, 0, 0.05, 0.068)], exponent=3, role="texture")
    m.material = "hair"
    m.ball("hair", "head", "black", (-0.03, 1.45, 0), (0.08, 0.045, 0.077))
    if scale != "500":
        spikes(m, "head", "black", (-0.04, 1.43, 0), {"50": [((-0.112, 1.41, 0.0), 0.03), ((-0.1, 1.38, 0.03), 0.024), ((-0.1, 1.376, -0.03), 0.024), ((-0.075, 1.372, 0.0), 0.022)], "100": [((-0.112, 1.406, 0.0), 0.034), ((-0.08, 1.37, 0.0), 0.03)], "200": [((-0.11, 1.39, 0.0), 0.04)]}[scale], prefix="hair-knot")
        for sfx, s in SIDES:
            m.cap(f"hair-lock-{sfx}", "head", "black", (0.01, 1.458, 0.068 * s), (0.014, 1.372, 0.075 * s), 0.018 if scale == "50" else 0.024, 0)
    for id, swatch, sections, role, _ in hat(scale):
        k.solid(m, id, "head", swatch, "y", sections, 2, material="straw", role=role)


DECISIONS = {
    "50": {
        "essence": text(
            "A manga gardener on her knees: a wide white straw hat with a black band whose brim throws one black shadow stroke across the brow, black side locks and a spiky nape knot, large eyes with a glint, a white linen shirt with black rolled-sleeve bands and a 20 % shadow plane, canvas trousers in 50 % screentone with a black shadow plane and white knee strokes, white socks in black clogs, black gloves, a black-handled trowel with a white blade, a black kneeling pad and a white trug with a black rim heaped with black spiky weeds.",
            "Eine Manga-Gärtnerin auf den Knien: breiter weißer Strohhut mit schwarzem Band, dessen Krempe einen schwarzen Schattenstrich über die Stirn wirft, schwarze Seitensträhnen und stacheliger Nackenknoten, große Augen mit Glanzpunkt, weißes Leinenhemd mit schwarzen Krempelbändern und 20-%-Schattenfläche, Segeltuchhose in 50-%-Rasterfolie mit schwarzer Schattenfläche und weißen Kniestrichen, weiße Socken in schwarzen Clogs, schwarze Handschuhe, Schaufel mit schwarzem Griff und weißem Blatt, schwarzes Kniekissen und ein weißer Korb mit schwarzem Rand, gehäuft mit schwarzem Stachelunkraut.",
        ),
        "proportions": text(
            "Stature, widths, joints and limb lengths are the measured ones, as are hat brim (38 cm), pad (76 by 40 cm) and trug (50 cm); the eye sits at 45 % of the face height.",
            "Körpergröße, Breiten, Gelenke und Gliedmaßenlängen sind die gemessenen, ebenso Hutkrempe (38 cm), Kniekissen (76 mal 40 cm) und Korb (50 cm); das Auge sitzt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Shirt, trousers, limbs and clogs are boxy tapered bodies, the same in all three views; the left hand is one open glove with a thumb, the right a fist round the trowel; the weeds are one jagged black mass with a white vein; folds are single tapered strokes.",
            "Hemd, Hose, Gliedmaßen und Clogs sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die linke Hand ist ein offener Handschuh mit Daumen, die rechte eine Faust um die Schaufel; das Unkraut ist eine gezackte schwarze Masse mit weißer Ader; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, the straw weave but two strokes, buttons, pockets, single weed stalks, ears under the hair.", "Einzelne Finger, das Strohgeflecht bis auf zwei Striche, Knöpfe, Taschen, einzelne Unkrautstängel, die Ohren unter dem Haar."),
    },
    "100": {
        "essence": text(
            "The gardener in fewer, bolder shapes: white hat with black band and under-brim shadow, black locks and knot, a black eye wedge, white shirt with one 20 % plane, 50 % trousers with a black plane, black gloves and clogs, trowel, black pad, white trug with black rim and a jagged black weed mass.",
            "Die Gärtnerin in weniger, kräftigeren Formen: weißer Hut mit schwarzem Band und Krempenschatten, schwarze Strähnen und Knoten, schwarzer Augenkeil, weißes Hemd mit einer 20-%-Fläche, Hose in 50 % mit schwarzer Fläche, schwarze Handschuhe und Clogs, Schaufel, schwarzes Kniekissen, weißer Korb mit schwarzem Rand und gezackter schwarzer Unkrautmasse.",
        ),
        "proportions": text("Measured stature, widths, joints, hat, pad and trug; eye band at 45 % of the face height.", "Gemessene Größe, Breiten, Gelenke, Hut, Kniekissen und Korb; Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; each hand one block; the weeds one mass of nine cusps.", "Zwei oder drei Schnitte je Körper; jede Hand ein Block; das Unkraut eine Masse mit neun Spitzen."),
        "omitted": text("Thumb, mouth, fringe, glints, sleeve bands, knee strokes, straw strokes and every fold.", "Daumen, Mund, Pony, Glanzpunkte, Krempelbänder, Kniestriche, Strohstriche und jede Falte."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy white shirt with a 20 % shadow plane standing proud on the faces turned ahead and left, 50 % trousers with black planes, a pointed face with inset eyes under a white brim disc with a black underside, a crown with a black band, black hair with four knot cones and two lock cones, bare forearms, black gloves and clogs, white socks, a trowel of handle and blade, a black pad slab and a white trug bowl with black rim, arched handles and eight black weed cones on a heap.",
            "Die Figur der Zeichnung als Körper: kantiges weißes Hemd mit 20-%-Schattenfläche, die auf den nach vorn und links gewandten Seiten vorsteht, Hose in 50 % mit schwarzen Flächen, spitzes Gesicht mit eingesetzten Augen unter weißer Krempenscheibe mit schwarzer Unterseite, Hutkopf mit schwarzem Band, schwarzes Haar mit vier Knotenkegeln und zwei Strähnenkegeln, nackte Unterarme, schwarze Handschuhe und Clogs, weiße Socken, Schaufel aus Griff und Blatt, schwarze Kissenplatte und weiße Korbschale mit schwarzem Rand, gebogenen Griffen und acht schwarzen Unkrautkegeln auf einem Haufen.",
        ),
        "proportions": text("The measured joints, lengths and widths; hat, hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Hut, Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; the left hand a glove slab with thumb, the right a fist.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die linke Hand eine Handschuhscheibe mit Daumen, die rechte eine Faust."),
        "omitted": text("Single fingers, buttons, pockets and weed stalks.", "Einzelne Finger, Knöpfe, Taschen und Unkrautstängel."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy white shirt with one 20 % plane, 50 % trousers with black planes, hat of brim, black underside, crown and band, hair with two knot cones and two locks, inset eyes, black gloves and clogs, trowel, pad, trug with rim, handles and five weed cones.", "Die 1:100-Zeichnung als Körper: kantiges weißes Hemd mit einer 20-%-Fläche, Hose in 50 % mit schwarzen Flächen, Hut aus Krempe, schwarzer Unterseite, Kopf und Band, Haar mit zwei Knotenkegeln und zwei Strähnen, eingesetzte Augen, schwarze Handschuhe und Clogs, Schaufel, Kissen, Korb mit Rand, Griffen und fünf Unkrautkegeln."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm except the trowel blade at its true thickness.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm außer dem Schaufelblatt in wahrer Dicke."),
        "omitted": text("Thumb, mouth, glints, sleeve bands and knee strokes.", "Daumen, Mund, Glanzpunkte, Krempelbänder und Kniestriche."),
    },
    "200": {
        "essence": text("A body only (the asset has no drawing at 1:200): one boxy loft per part, white hat with black underside and band, one knot cone and two locks, one black eye band, one 20 % plane on the shirt, 50 % trousers, black gloves, clogs, trowel and pad, white trug with three black weed cones.", "Nur ein Körper (das Asset hat bei 1:200 keine Zeichnung): ein kantiger Loft je Teil, weißer Hut mit schwarzer Unterseite und Band, ein Knotenkegel und zwei Strähnen, ein schwarzes Augenband, eine 20-%-Fläche am Hemd, Hose in 50 %, Handschuhe, Clogs, Schaufel und Kissen schwarz, weißer Korb mit drei schwarzen Unkrautkegeln."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft; sleeve and upper arm are one, each hand one wedge.", "Zwei Schnitte je Loft; Ärmel und Oberarm sind eins, jede Hand ein Keil."),
        "omitted": text("Nose stroke, socks, glove cuffs, trug rim and every fold.", "Nasenstrich, Socken, Handschuhstulpen, Korbrand und jede Falte."),
    },
    "500": {
        "essence": text("A body only (the asset has no drawing at 1:500), the sign: white hat disc and crown with a black band over a black hair cap and a white head wedge, white shirt and arms, black trousers, gloves, clogs, trowel and pad, white trug under a black weed heap with one cone.", "Nur ein Körper (das Asset hat bei 1:500 keine Zeichnung), das Zeichen: weiße Hutscheibe und Hutkopf mit schwarzem Band über schwarzer Haarkappe und weißem Kopfkeil, Hemd und Arme weiß, Hose, Handschuhe, Clogs, Schaufel und Kissen schwarz, weißer Korb unter schwarzem Unkrauthaufen mit einem Kegel."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Bodies of two or three sections; the trowel at its true section.", "Körper aus zwei oder drei Schnitten; die Schaufel in wahrem Querschnitt."),
        "omitted": text("Face, every screentone and every shadow plane.", "Gesicht, jede Rasterfolie und jede Schattenfläche."),
    },
}
