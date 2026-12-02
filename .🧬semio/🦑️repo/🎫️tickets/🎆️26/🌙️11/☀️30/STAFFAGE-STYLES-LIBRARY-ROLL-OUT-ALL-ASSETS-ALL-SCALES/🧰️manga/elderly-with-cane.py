"""👴️ Manga elderly man with cane, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: stooped back, a spot-black flat cap over white spiky nape hair, round glasses under bushy brows, a white spiky moustache, a 50 % screentone tweed jacket with a black shadow plane, white trousers, black shoes and a black derby cane at its true thickness."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the elderly man with cane: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Jacket, limbs, hands and cane are boxy bodies bound to their bones, so the cane gait and the rest on the cane are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig des älteren Mannes mit Gehstock gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Sakko, Gliedmaßen, Hände und Stock sind kantige Körper an ihren Knochen, Stockgang und Ruhen auf dem Stock sind Projektionen einer Figur.",
)

TWEED = {"50": "tone-dark", "100": "tone-dark", "200": "tone-dark", "500": "black"}
CX, CZ = 0.135, -0.213


def trunk(scale):
    """🧥️ The bodies of the trunk and the cane as rows."""
    ink = TWEED[scale]
    dark = {"shade": ("black", 0.5 if scale == "200" else 0.26, 0.4 if scale == "200" else 0.2), "region": "jacket", "keep": 0.62, "proud": 0.27} if scale != "500" else {"region": "jacket"}
    hips = ("hips", "pelvis", "white", "y", [(0.03, 0.82, 0, 0.13, 0.16), (0.03, 0.96, 0, 0.132, 0.164), (0.022, 1.06, 0, 0.12, 0.16)], 3, "wool-trouser", {})
    skirt = [(0.036, 0.83, 0, 0.158, 0.186), (0.034, 1.0, 0, 0.156, 0.186), (0.04, 1.2, 0, 0.15, 0.19)]
    chest = [(0.038, 1.12, 0, 0.15, 0.19), (0.055, 1.3, 0, 0.147, 0.202), (0.07, 1.4, 0, 0.13, 0.2), (0.085, 1.462, 0, 0.085, 0.12)]
    neck = ("neck", "neck", "white", "y", [(0.07, 1.42, 0, 0.055, 0.055), (0.125, 1.53, 0, 0.05, 0.05)], 2.5, "skin", {})
    shaft = [(CX, 0.772, CZ, 0.0135, 0.0135), (CX, 0.03, CZ, 0.011, 0.011)]
    handle = [(0.036, 0.762, CZ, 0.012, 0.013), (0.09, 0.776, CZ, 0.013, 0.0135), (0.147, 0.772, CZ, 0.012, 0.0135)]
    if scale == "50":
        return [
            hips,
            ("jacket-skirt", "torso", ink, "y", skirt, 4, "tweed", dark),
            ("jacket", "chest", ink, "y", chest, 4, "tweed", {**dark, "shade": ("black", 0.26, 0.2, 0.14)}),
            neck,
            ("cane", "cane", "black", "y", shaft, 2, "ash-wood", {}),
            ("cane-band", "cane", "white", "y", [(CX, 0.735, CZ, 0.0145, 0.0145), (CX, 0.712, CZ, 0.0145, 0.0145)], 2, "bone", {"role": "detail", "dz": 0.001}),
            ("cane-ferrule", "cane", "black", "y", [(CX, 0.04, CZ, 0.014, 0.014), (CX, 0.0, CZ, 0.0145, 0.0145)], 2, "rubber", {}),
            ("cane-handle", "cane", "black", "x", handle, 2, "ash-wood", {}),
        ]
    if scale == "100":
        return [
            hips[:4] + ([hips[4][0], hips[4][2]],) + hips[5:],
            ("jacket-skirt", "torso", ink, "y", [skirt[0], skirt[2]], 4, "tweed", dark),
            ("jacket", "chest", ink, "y", [chest[0], chest[2], chest[3]], 4, "tweed", dark),
            neck,
            ("cane", "cane", "black", "y", [shaft[0], (CX, 0.0, CZ, 0.0125, 0.0125)], 2, "ash-wood", {}),
            ("cane-handle", "cane", "black", "x", handle, 2, "ash-wood", {}),
        ]
    if scale == "200":
        return [
            ("jacket-skirt", "torso", ink, "y", [skirt[0], skirt[2]], 4, "tweed", dark),
            ("jacket", "chest", ink, "y", [chest[0], chest[2], (0.09, 1.47, 0, 0.08, 0.11)], 4, "tweed", dark),
            neck,
            ("cane", "cane", "black", "y", [(CX, 0.772, CZ, 0.014, 0.014), (CX, 0.0, CZ, 0.0135, 0.0135)], 2, "ash-wood", {}),
            ("cane-handle", "cane", "black", "x", [(0.036, 0.772, CZ, 0.015, 0.014), (0.147, 0.772, CZ, 0.015, 0.014)], 2, "ash-wood", {}),
        ]
    return [
        ("jacket-skirt", "torso", ink, "y", [skirt[0], skirt[2]], 4, "tweed", dark),
        ("jacket", "chest", ink, "y", [chest[0], chest[2], (0.11, 1.5, 0, 0.07, 0.09)], 4, "tweed", dark),
        ("cane", "cane", "black", "y", [(CX, 0.772, CZ, 0.015, 0.015), (CX, 0.0, CZ, 0.015, 0.015)], 2, "ash-wood", {}),
        ("cane-handle", "cane", "black", "x", [(0.036, 0.772, CZ, 0.016, 0.015), (0.147, 0.772, CZ, 0.016, 0.015)], 2, "ash-wood", {}),
    ]


def limbs(s, sfx, scale):
    """🦵️ The bodies of one side as rows; `s` is +1 for the left and -1 for the right."""
    z, za = 0.09 * s, 0.18 * s
    ink = TWEED[scale]
    far = s > 0
    rich = scale in ("50", "100")
    leg = {"region": f"leg-{sfx}", **({"shade": ("tone-light", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "tone-light"} if far and rich else {})}
    arm = {"region": f"arm-{sfx}", **({"shade": ("black", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "black"} if far and rich else {})}
    thigh = [(0.0, 0.93, z, 0.095, 0.085), (0.0, 0.7, z, 0.085, 0.076), (0.0, 0.5, z, 0.07, 0.064)]
    shank = [(0.0, 0.56, z, 0.072, 0.064), (0.0, 0.33, z, 0.064, 0.058), (0.002, 0.11, z, 0.058, 0.054)]
    shoe = [(-0.064, 0.082, z, 0.046, 0.044), (0.0, 0.088, z, 0.054, 0.05), (0.09, 0.074, z, 0.04, 0.052), (0.162, 0.064, z, 0.03, 0.052)]
    toe = [(0.155, 0.064, z, 0.03, 0.052), (0.195, 0.058, z, 0.024, 0.048), (0.218, 0.05, z, 0.016, 0.03)]
    sleeve = [(0.09, 1.44, 0.172 * s, 0.05, 0.05), (0.09, 1.39, 0.176 * s, 0.066, 0.058), (0.09, 1.25, 0.177 * s, 0.064, 0.056), (0.09, 1.06, za, 0.056, 0.05)]
    fore = [(0.09, 1.11, za, 0.056, 0.05), (0.09, 0.98, 0.181 * s, 0.052, 0.047), (0.09, 0.86, 0.182 * s, 0.047, 0.043)]
    rows = []
    add = lambda id, bone, *rest: rows.append((f"{id}-{sfx}", f"{bone}-{sfx}", *rest))
    if scale == "50":
        add("thigh", "thigh", "white", "y", thigh, 3, "wool-trouser", leg)
        add("shank", "shank", "white", "y", shank, 3, "wool-trouser", leg)
        add("shoe", "foot", "black", "x", shoe, 4, "leather-shoe", {})
        add("shoe-toe", "toe", "black", "x", toe, 4, "leather-shoe", {})
        add("sole", "foot", "white", "x", [(0.0, 0.04, z, 0.006, 0.053), (0.162, 0.04, z, 0.006, 0.054)], 6, "leather-shoe", {"role": "detail", "dz": 0.003})
        add("sole-toe", "toe", "white", "x", [(0.155, 0.04, z, 0.006, 0.054), (0.212, 0.04, z, 0.006, 0.036)], 6, "leather-shoe", {"role": "detail", "dz": 0.003})
        add("sleeve", "arm", ink, "y", sleeve, 3, "tweed", arm)
        add("sleeve-fore", "forearm", ink, "y", fore, 3, "tweed", arm)
        add("cuff", "forearm", "white", "y", [(0.09, 0.876, 0.182 * s, 0.036, 0.032), (0.09, 0.838, 0.182 * s, 0.034, 0.03)], 3, "cotton-flannel", {"dz": -0.02})
    elif scale == "100":
        add("thigh", "thigh", "white", "y", [thigh[0], thigh[2]], 3, "wool-trouser", leg)
        add("shank", "shank", "white", "y", [shank[0], shank[2]], 3, "wool-trouser", leg)
        add("shoe", "foot", "black", "x", [shoe[0], shoe[1], shoe[3]], 4, "leather-shoe", {})
        add("shoe-toe", "toe", "black", "x", [toe[0], toe[2]], 4, "leather-shoe", {})
        add("sleeve", "arm", ink, "y", [sleeve[0], sleeve[1], sleeve[3]], 3, "tweed", arm)
        add("sleeve-fore", "forearm", ink, "y", [fore[0], fore[2]], 3, "tweed", arm)
    elif scale == "200":
        add("thigh", "thigh", "white", "y", [thigh[0], thigh[2]], 3, "wool-trouser", leg)
        add("shank", "shank", "white", "y", [shank[0], shank[2]], 3, "wool-trouser", leg)
        add("shoe", "foot", "black", "x", [(-0.064, 0.086, z, 0.052, 0.048), (0.162, 0.068, z, 0.034, 0.052)], 4, "leather-shoe", {})
        add("shoe-toe", "toe", "black", "x", [(0.155, 0.068, z, 0.034, 0.052), (0.218, 0.056, z, 0.022, 0.036)], 4, "leather-shoe", {})
        add("sleeve", "arm", ink, "y", [(0.09, 1.43, 0.174 * s, 0.058, 0.058), sleeve[3]], 3, "tweed", arm)
        add("sleeve-fore", "forearm", ink, "y", [fore[0], fore[2]], 3, "tweed", arm)
    else:
        add("thigh", "thigh", "white", "y", [thigh[0], (0.0, 0.5, z, 0.074, 0.07)], 3, "wool-trouser", leg)
        add("shank", "shank", "white", "y", [(0.0, 0.56, z, 0.074, 0.07), (0.002, 0.11, z, 0.062, 0.06)], 3, "wool-trouser", leg)
        add("shoe", "foot", "black", "x", [(-0.064, 0.086, z, 0.052, 0.052), (0.1, 0.076, z, 0.042, 0.054), (0.218, 0.064, z, 0.03, 0.046)], 4, "leather-shoe", {})
        add("sleeve", "arm", ink, "y", [(0.09, 1.43, 0.174 * s, 0.06, 0.06), (0.09, 1.06, za, 0.058, 0.054)], 3, "tweed", arm)
        add("sleeve-fore", "forearm", ink, "y", [(0.09, 1.11, za, 0.058, 0.054), (0.09, 0.84, 0.182 * s, 0.05, 0.048)], 3, "tweed", arm)
    if s > 0:
        if scale == "50":
            add("palm", "hand", "white", "y", [(0.09, 0.85, 0.18, 0.03, 0.018), (0.092, 0.8, 0.18, 0.042, 0.02), (0.092, 0.745, 0.18, 0.038, 0.019)], 4, "skin", {})
            add("fingers", "middle-proximal", "white", "y", [(0.09, 0.752, 0.18, 0.036, 0.016), (0.086, 0.7, 0.177, 0.032, 0.014), (0.08, 0.668, 0.173, 0.02, 0.01)], 4, "skin", {})
            add("thumb", "thumb-proximal", "white", "y", [(0.126, 0.822, 0.172, 0.014, 0.012), (0.148, 0.768, 0.158, 0.011, 0.01)], 3, "skin", {})
        elif scale == "100":
            add("palm", "hand", "white", "y", [(0.09, 0.868, 0.18, 0.032, 0.022), (0.092, 0.8, 0.18, 0.042, 0.022), (0.092, 0.745, 0.18, 0.038, 0.021)], 4, "skin", {})
            add("fingers", "middle-proximal", "white", "y", [(0.09, 0.752, 0.18, 0.036, 0.018), (0.08, 0.668, 0.174, 0.022, 0.015)], 4, "skin", {})
        elif scale == "200":
            add("hand", "hand", "white", "y", [(0.09, 0.868, 0.18, 0.036, 0.026), (0.088, 0.7, 0.178, 0.036, 0.026)], 4, "skin", {})
        else:
            add("hand", "hand", "black", "y", [(0.09, 0.86, 0.18, 0.046, 0.044), (0.088, 0.72, 0.178, 0.04, 0.04)], 4, "skin", {})
    else:
        if scale == "50":
            add("palm", "hand", "white", "z", [(0.09, 0.842, -0.165, 0.036, 0.03), (0.09, 0.812, -0.215, 0.042, 0.03), (0.09, 0.796, -0.24, 0.036, 0.024)], 4, "skin", {})
            add("fingers", "middle-proximal", "white", "z", [(0.092, 0.766, -0.257, 0.042, 0.03), (0.092, 0.76, -0.196, 0.036, 0.028)], 4, "skin", {})
            add("thumb", "thumb-proximal", "white", "x", [(0.13, 0.806, -0.196, 0.012, 0.012), (0.176, 0.778, -0.196, 0.01, 0.01)], 3, "skin", {})
        elif scale == "100":
            add("palm", "hand", "white", "z", [(0.09, 0.842, -0.165, 0.036, 0.03), (0.09, 0.796, -0.24, 0.038, 0.026)], 4, "skin", {})
            add("fingers", "middle-proximal", "white", "z", [(0.092, 0.766, -0.257, 0.042, 0.03), (0.092, 0.76, -0.196, 0.036, 0.028)], 4, "skin", {})
        elif scale == "200":
            add("hand", "hand", "white", "y", [(0.09, 0.862, -0.19, 0.038, 0.03), (0.092, 0.75, -0.221, 0.042, 0.036)], 4, "skin", {})
        else:
            add("hand", "hand", "black", "y", [(0.09, 0.86, -0.19, 0.046, 0.04), (0.092, 0.74, -0.218, 0.044, 0.04)], 4, "skin", {})
    return rows


def strokes():
    """🖋️ The pen strokes and dots of the 1:50 figure as thin bodies on its surface."""
    rows = [
        ("shirt", "chest", "white", "y", ribbon([(0.176, 1.456, 0), (0.199, 1.39, 0), (0.201, 1.3, 0)], 0.004, 0.03), 2, "cotton-flannel", {"role": "detail", "dz": 0.001}),
        ("lapel-l", "chest", "black", "y", ribbon([(0.172, 1.452, 0.07), (0.196, 1.37, 0.05), (0.2, 1.27, 0.014)], 0.004, 0.006), 2, "tweed", {"role": "texture", "dz": 0.001}),
        ("lapel-r", "chest", "black", "y", ribbon([(0.172, 1.452, -0.07), (0.196, 1.37, -0.05), (0.2, 1.27, -0.014)], 0.004, 0.006), 2, "tweed", {"role": "texture", "dz": 0.001}),
        ("button-1", "chest", "black", "x", [(0.186, 1.22, 0.014, 0.011, 0.011), (0.199, 1.22, 0.014, 0.011, 0.011)], 2, "bone", {"role": "detail", "dz": 0.001}),
        ("button-2", "torso", "black", "x", [(0.181, 1.1, 0.014, 0.011, 0.011), (0.194, 1.1, 0.014, 0.011, 0.011)], 2, "bone", {"role": "detail", "dz": 0.001}),
        ("back-fold", "chest", "black", "y", ribbon([(-0.086, 1.38, 0.0), (-0.097, 1.29, 0.0), (-0.108, 1.2, 0.0)], 0.004, 0.006), 2, "tweed", {"role": "texture", "dz": 0.001}),
    ]
    for sfx, s in SIDES:
        rows.append((f"pocket-{sfx}", "torso", "black", "z", ribbon([(0.19, 1.0, 0.066 * s), (0.191, 1.0, 0.12 * s), (0.19, 1.0, 0.168 * s)], 0.003, 0.005), 2, "tweed", {"role": "texture", "dz": 0.001}))
        rows.append((f"knee-fold-{sfx}", f"shank-{sfx}", "black", "z", ribbon([(0.068, 0.538, 0.09 * s - 0.045), (0.073, 0.524, 0.09 * s), (0.068, 0.533, 0.09 * s + 0.045)], 0.004, 0.005), 2, "wool-trouser", {"role": "texture", "dz": 0.001}))
    return rows


def rows_of(scale):
    rows = trunk(scale)
    for sfx, s in SIDES:
        rows += limbs(s, sfx, scale)
    if scale == "50":
        rows += strokes()
    if scale == "100":
        rows.append(("shirt", "chest", "white", "y", ribbon([(0.176, 1.456, 0), (0.199, 1.39, 0), (0.201, 1.3, 0)], 0.005, 0.034), 2, "cotton-flannel", {"role": "detail", "dz": 0.001}))
    return rows


ZE, ZF, ZP = 3.215, 3.3, 4.667


def head50(a):
    a.el("chin-shadow", "neck", P([(0.14, 1.45), (0.2, 1.422), (0.186, 1.402), (0.15, 1.42)]), "black", role="texture", z=ZE - 0.001)
    a.el("face", "head", G([(0.2, 1.42), (0.15, 1.44), (0.09, 1.47, "s"), (0.052, 1.53, "s"), (0.07, 1.6), (0.2, 1.6), (0.226, 1.562), (0.232, 1.535), (0.257, 1.497), (0.236, 1.487), (0.24, 1.468), (0.232, 1.46), (0.235, 1.447), (0.225, 1.428, "s")]), "white", z=ZE)
    a.el("wrinkle", "head", K([(0.176, 1.5), (0.186, 1.48), (0.181, 1.46)], 0.004, peak=0.4), "black", role="texture", z=ZE + 0.001)
    a.el("eye", "head", K([(0.196, 1.527), (0.214, 1.534), (0.23, 1.526)], 0.007, peak=0.5), "black", role="texture", z=ZE + 0.001)
    a.el("brow", "head", K([(0.188, 1.552), (0.214, 1.562), (0.238, 1.55)], 0.011, peak=0.45), "black", role="texture", z=ZE + 0.001)
    a.el("glasses", "head", E(0.213, 1.527, 0.02, 0.02), "white", role="detail", z=ZE + 0.003, filled=False)
    a.el("glasses-arm", "head", P([(0.193, 1.531), (0.13, 1.536)], closed=False), "black", role="detail", z=ZE + 0.003)
    a.el("moustache", "head", P([(0.222, 1.484), (0.252, 1.47), (0.234, 1.468), (0.242, 1.45), (0.222, 1.46), (0.21, 1.448), (0.207, 1.472)]), "white", role="detail", z=ZE + 0.002)
    a.el("hair", "head", P([(0.046, 1.58), (0.03, 1.552), (0.054, 1.538), (0.036, 1.506), (0.064, 1.5), (0.058, 1.47), (0.088, 1.48), (0.102, 1.502), (0.118, 1.535), (0.13, 1.584)]), "white", z=ZE + 0.004)
    a.el("ear", "head", G([(0.118, 1.537), (0.134, 1.547, "s"), (0.144, 1.527, "s"), (0.134, 1.494), (0.12, 1.506)]), "white", role="detail", z=ZE + 0.007)
    a.el("cap", "head", P([(0.04, 1.574), (0.048, 1.63), (0.1, 1.661), (0.17, 1.666), (0.23, 1.642), (0.272, 1.612), (0.299, 1.583), (0.26, 1.586), (0.224, 1.594), (0.15, 1.588), (0.08, 1.58)]), "black", z=ZE + 0.008)
    a.el("cap-glint", "head", P([(0.1, 1.638), (0.126, 1.652), (0.15, 1.638), (0.176, 1.65), (0.2, 1.632), (0.176, 1.638), (0.15, 1.626), (0.126, 1.64)]), "white", role="texture", z=ZE + 0.009)

    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.072, 1.54), (s * 0.088, 1.548, "s"), (s * 0.09, 1.52, "s"), (s * 0.073, 1.496)]), "white", role="detail", z=ZF - 0.0005)
        a.fr(f"hair-{sfx}", "head", P([(s * 0.066, 1.59), (s * 0.097, 1.574), (s * 0.08, 1.563), (s * 0.095, 1.545), (s * 0.07, 1.548)]), "white", z=ZF - 0.0004)
    a.fr("face", "head", G([(0, 1.42), (0.045, 1.444), (0.07, 1.5, "s"), (0.074, 1.55, "s"), (0.066, 1.6), (-0.066, 1.6), (-0.074, 1.55, "s"), (-0.07, 1.5, "s"), (-0.045, 1.444)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", K([(s * 0.054, 1.526), (s * 0.036, 1.534), (s * 0.018, 1.526)], 0.007, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.064, 1.554), (s * 0.038, 1.565), (s * 0.012, 1.552)], 0.011, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr(f"glasses-{sfx}", "head", E(s * 0.036, 1.527, 0.023, 0.021), "white", role="detail", z=ZF + 0.003, filled=False)
    a.fr("glasses-bridge", "head", P([(-0.013, 1.53), (0.013, 1.53)], closed=False), "black", role="detail", z=ZF + 0.003)
    a.fr("nose", "head", P([(0.0, 1.506), (0.01, 1.488), (-0.002, 1.49)]), "black", role="texture", z=ZF + 0.001)
    a.fr("moustache", "head", P([(0, 1.486), (0.02, 1.48), (0.05, 1.462), (0.027, 1.464), (0.031, 1.449), (0.012, 1.462), (0, 1.455), (-0.012, 1.462), (-0.031, 1.449), (-0.027, 1.464), (-0.05, 1.462), (-0.02, 1.48)]), "white", role="detail", z=ZF + 0.002)
    a.fr("cap", "head", P([(-0.086, 1.58), (-0.09, 1.62), (-0.06, 1.655), (0, 1.666), (0.06, 1.655), (0.09, 1.62), (0.086, 1.58), (0.066, 1.57), (0, 1.578), (-0.066, 1.57)]), "black", z=ZF + 0.004)
    a.fr("cap-edge", "head", K([(-0.07, 1.596), (0, 1.604), (0.07, 1.596)], 0.005, peak=0.5), "white", role="texture", z=ZF + 0.005)

    a.pl("hair", "head", P([(0.06, -0.074), (0.03, -0.052), (0.044, -0.03), (0.026, -0.014), (0.04, 0.0), (0.026, 0.014), (0.044, 0.03), (0.03, 0.052), (0.06, 0.074)]), "white", z=ZP + 0.003)
    a.pl("cap", "head", P([(0.299, 0), (0.286, -0.05), (0.24, -0.08), (0.15, -0.088), (0.07, -0.078), (0.038, -0.04), (0.038, 0.04), (0.07, 0.078), (0.15, 0.088), (0.24, 0.08), (0.286, 0.05)]), "black", z=ZP + 0.004)
    a.pl("cap-glint", "head", P([(0.2, -0.04), (0.22, -0.02), (0.2, 0), (0.22, 0.02), (0.2, 0.04), (0.186, 0.04), (0.206, 0.02), (0.186, 0), (0.206, -0.02), (0.186, -0.04)]), "white", role="texture", z=ZP + 0.005)
    a.pl("cap-button", "head", E(0.13, 0, 0.012, 0.012), "white", role="texture", z=ZP + 0.005)


def head100(a):
    a.el("face", "head", G([(0.2, 1.42), (0.15, 1.44), (0.09, 1.47, "s"), (0.052, 1.53, "s"), (0.07, 1.6), (0.2, 1.6), (0.23, 1.545), (0.257, 1.497), (0.236, 1.484), (0.236, 1.446), (0.225, 1.428, "s")]), "white", z=ZE)
    a.el("eye", "head", P([(0.194, 1.538), (0.232, 1.534), (0.228, 1.514), (0.206, 1.514)]), "black", role="texture", z=ZE + 0.001)
    a.el("brow", "head", K([(0.184, 1.556), (0.214, 1.57), (0.24, 1.552)], 0.02, peak=0.45), "black", role="texture", z=ZE + 0.001)
    a.el("moustache", "head", P([(0.222, 1.486), (0.254, 1.468), (0.236, 1.464), (0.24, 1.444), (0.206, 1.456)]), "white", role="detail", z=ZE + 0.002)
    a.el("hair", "head", P([(0.046, 1.58), (0.03, 1.546), (0.056, 1.53), (0.038, 1.498), (0.066, 1.494), (0.062, 1.468), (0.1, 1.5), (0.13, 1.584)]), "white", z=ZE + 0.004)
    a.el("cap", "head", P([(0.04, 1.574), (0.048, 1.63), (0.1, 1.661), (0.17, 1.666), (0.23, 1.642), (0.299, 1.583), (0.224, 1.594), (0.15, 1.588), (0.08, 1.58)]), "black", z=ZE + 0.008)
    a.el("cap-glint", "head", P([(0.1, 1.636), (0.13, 1.654), (0.16, 1.636), (0.19, 1.648), (0.16, 1.622), (0.13, 1.64)]), "white", role="texture", z=ZE + 0.009)
    for sfx, s in SIDES:
        a.fr(f"hair-{sfx}", "head", P([(s * 0.066, 1.59), (s * 0.098, 1.57), (s * 0.08, 1.556), (s * 0.094, 1.53), (s * 0.07, 1.536)]), "white", z=ZF - 0.0004)
    a.fr("face", "head", G([(0, 1.42), (0.045, 1.444), (0.07, 1.5, "s"), (0.074, 1.55, "s"), (0.066, 1.6), (-0.066, 1.6), (-0.074, 1.55, "s"), (-0.07, 1.5, "s"), (-0.045, 1.444)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.538), (s * 0.014, 1.536), (s * 0.022, 1.514), (s * 0.048, 1.512)]), "black", role="texture", z=ZF + 0.001)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.066, 1.556), (s * 0.038, 1.572), (s * 0.01, 1.554)], 0.02, peak=0.5), "black", role="texture", z=ZF + 0.001)
    a.fr("nose", "head", P([(0.0, 1.508), (0.012, 1.486), (-0.002, 1.49)]), "black", role="texture", z=ZF + 0.001)
    a.fr("moustache", "head", P([(0, 1.486), (0.024, 1.48), (0.052, 1.458), (0.024, 1.46), (0, 1.452), (-0.024, 1.46), (-0.052, 1.458), (-0.024, 1.48)]), "white", role="detail", z=ZF + 0.002)
    a.fr("cap", "head", P([(-0.086, 1.58), (-0.09, 1.62), (-0.06, 1.655), (0, 1.666), (0.06, 1.655), (0.09, 1.62), (0.086, 1.58), (0.066, 1.57), (0, 1.578), (-0.066, 1.57)]), "black", z=ZF + 0.004)
    a.pl("hair", "head", P([(0.06, -0.074), (0.028, -0.046), (0.046, -0.022), (0.026, 0.0), (0.046, 0.022), (0.028, 0.046), (0.06, 0.074)]), "white", z=ZP + 0.003)
    a.pl("cap", "head", P([(0.299, 0), (0.286, -0.05), (0.24, -0.08), (0.15, -0.088), (0.07, -0.078), (0.038, -0.04), (0.038, 0.04), (0.07, 0.078), (0.15, 0.088), (0.24, 0.08), (0.286, 0.05)]), "black", z=ZP + 0.004)
    a.pl("cap-glint", "head", P([(0.19, -0.04), (0.216, -0.014), (0.19, 0.012), (0.216, 0.04), (0.19, 0.04), (0.166, 0.012), (0.19, -0.014), (0.166, -0.04)]), "white", role="texture", z=ZP + 0.005)


def head200(a):
    a.el("face", "head", P([(0.2, 1.42), (0.14, 1.44), (0.07, 1.49), (0.056, 1.56), (0.08, 1.6), (0.2, 1.6), (0.232, 1.545), (0.257, 1.497), (0.236, 1.44)]), "white", z=ZE)
    a.el("eye", "head", P([(0.17, 1.546), (0.24, 1.546), (0.246, 1.518), (0.174, 1.516)]), "black", role="texture", z=ZE + 0.001)
    a.el("hair", "head", P([(0.046, 1.58), (0.03, 1.54), (0.06, 1.522), (0.042, 1.48), (0.1, 1.5), (0.13, 1.584)]), "white", z=ZE + 0.004)
    a.el("cap", "head", P([(0.04, 1.574), (0.048, 1.634), (0.11, 1.666), (0.19, 1.662), (0.299, 1.583), (0.22, 1.596), (0.08, 1.582)]), "black", z=ZE + 0.008)
    a.fr("face", "head", P([(0, 1.42), (0.048, 1.448), (0.075, 1.52), (0.068, 1.6), (-0.068, 1.6), (-0.075, 1.52), (-0.048, 1.448)]), "white", z=ZF)
    a.fr("eye", "head", P([(-0.072, 1.548), (0.072, 1.548), (0.068, 1.518), (-0.068, 1.518)]), "black", role="texture", z=ZF + 0.001)
    a.fr("cap", "head", P([(-0.088, 1.576), (-0.09, 1.625), (-0.05, 1.662), (0.05, 1.662), (0.09, 1.625), (0.088, 1.576)]), "black", z=ZF + 0.004)
    a.pl("hair", "head", P([(0.06, -0.074), (0.028, -0.04), (0.044, 0.0), (0.028, 0.04), (0.06, 0.074)]), "white", z=ZP + 0.003)
    a.pl("cap", "head", P([(0.299, 0), (0.28, -0.056), (0.2, -0.088), (0.08, -0.082), (0.038, -0.04), (0.038, 0.04), (0.08, 0.082), (0.2, 0.088), (0.28, 0.056)]), "black", z=ZP + 0.004)


def head500(a):
    a.el("face", "head", P([(0.2, 1.42), (0.1, 1.45), (0.03, 1.54), (0.07, 1.6), (0.21, 1.6), (0.257, 1.5)]), "white", z=ZE)
    a.el("cap", "head", P([(0.036, 1.57), (0.05, 1.64), (0.13, 1.666), (0.2, 1.656), (0.299, 1.58), (0.2, 1.594)]), "black", z=ZE + 0.008)
    a.fr("face", "head", P([(0, 1.42), (0.07, 1.48), (0.074, 1.6), (-0.074, 1.6), (-0.07, 1.48)]), "white", z=ZF)
    a.fr("cap", "head", P([(-0.09, 1.57), (-0.09, 1.63), (-0.045, 1.666), (0.045, 1.666), (0.09, 1.63), (0.09, 1.57)]), "black", z=ZF + 0.004)
    a.pl("cap", "head", P([(0.299, 0), (0.26, -0.07), (0.12, -0.09), (0.036, -0.05), (0.036, 0.05), (0.12, 0.09), (0.26, 0.07)]), "black", z=ZP + 0.004)


def draw(a, scale):
    k = Kit(a.slug)
    lay(a, k, rows_of(scale))
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a)


HAIR = (0.1, 1.535, 0)
TUFTS = {
    "50": [((0.03, 1.552, 0.03), 0.022), ((0.036, 1.506, -0.03), 0.022), ((0.058, 1.47, 0.02), 0.02), ((0.04, 1.528, -0.005), 0.022), ((0.062, 1.482, -0.03), 0.02), ((0.09, 1.572, 0.097), 0.02), ((0.09, 1.572, -0.097), 0.02), ((0.085, 1.545, 0.095), 0.016), ((0.085, 1.545, -0.095), 0.016)],
    "100": [((0.03, 1.546, 0.02), 0.03), ((0.038, 1.498, -0.02), 0.03), ((0.062, 1.468, 0.01), 0.026), ((0.09, 1.57, 0.098), 0.026), ((0.09, 1.57, -0.098), 0.026)],
    "200": [((0.03, 1.54, 0.0), 0.04), ((0.042, 1.48, 0.0), 0.036)],
    "500": [],
}


def model(m, scale):
    k = Kit(m.slug)
    build(m, k, rows_of(scale), scale)
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.19, 1.424, 0, 0.03, 0.03), (0.145, 1.5, 0, 0.11, 0.072), (0.14, 1.6, 0, 0.09, 0.07)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.2, 1.424, 0, 0.02, 0.016), (0.172, 1.45, 0, 0.058, 0.05), (0.146, 1.5, 0, 0.09, 0.072), (0.142, 1.55, 0, 0.094, 0.076), (0.14, 1.6, 0, 0.09, 0.07)], exponent=2.3)
        m.cap("nose", "head", "white", (0.226, 1.506, 0), (0.257, 1.497, 0), 0.012, 0, role="detail")
    if scale in ("50", "100"):
        big = scale == "100"
        for sfx, s in SIDES:
            m.ball(f"eye-{sfx}", "head", "black", (0.222, 1.527, 0.036 * s), (0.007, 0.012, 0.02) if big else (0.006, 0.005, 0.018), rot=[("y", -20 * s)], role="detail")
            m.cap(f"brow-{sfx}", "head", "black", (0.232, 1.556, 0.014 * s), (0.212, 1.56, 0.062 * s), 0.011 if big else 0.007, 0.004 if big else 0.002, role="texture")
        m.ball("moustache", "head", "white", (0.236, 1.47, 0), (0.014, 0.013, 0.03), role="detail")
        for sfx, s in SIDES:
            m.cap(f"moustache-tip-{sfx}", "head", "white", (0.234, 1.468, 0.022 * s), (0.224, 1.452, 0.052 * s), 0.01, 0, role="detail")
    if scale == "50":
        for sfx, s in SIDES:
            m.ball(f"ear-{sfx}", "head", "white", (0.13, 1.52, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
            m.cap(f"glasses-arm-{sfx}", "head", "black", (0.236, 1.532, 0.064 * s), (0.13, 1.536, 0.08 * s), 0.003, 0.003, material="spectacle-frame", role="texture")
        m.cap("glasses", "head", "black", (0.24, 1.534, -0.062), (0.24, 1.534, 0.062), 0.003, 0.003, material="spectacle-frame", role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.176, 1.518, 0, 0.064, 0.07), (0.176, 1.548, 0, 0.062, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    if scale != "500":
        m.ball("hair", "head", "white", (0.102, 1.535, 0), (0.064, 0.052, 0.08))
        spikes(m, "head", "white", HAIR, TUFTS[scale], prefix="hair-tuft")
    m.material = "cap-tweed"
    m.ball("cap", "head", "black", (0.136, 1.614, 0), (0.098, 0.051, 0.088))
    peak = [(0.2, 1.598, 0, 0.012, 0.08), (0.26, 1.59, 0, 0.008, 0.06), (0.298, 1.584, 0, 0.005, 0.03)]
    m.loft("cap-peak", "head", "black", "x", peak if scale in ("50", "100") else [(0.2, 1.598, 0, 0.014, 0.08), (0.298, 1.586, 0, 0.01, 0.04)], exponent=2.5)
    if scale == "50":
        m.ball("cap-button", "head", "white", (0.13, 1.664, 0), (0.012, 0.005, 0.012), role="texture")


DECISIONS = {
    "50": {
        "essence": text(
            "A stooped manga grandfather on his cane: a spot-black flat cap with a white zigzag glint, white spiky hair at the nape, round glasses under bushy black brows, a white spiky moustache, a tweed jacket in 50 % screentone whose side away from the upper-left light is a black plane, white trousers with a 20 % shadow plane, black shoes on white soles and a black derby cane with a white band.",
            "Ein gebeugter Manga-Großvater am Stock: schwarze Schiebermütze mit weißem Zickzack-Glanz, weißes Stachelhaar im Nacken, runde Brille unter buschigen schwarzen Brauen, weißer Stachelschnurrbart, Tweedsakko in 50-%-Rasterfolie, dessen lichtabgewandte Seite eine schwarze Fläche ist, weiße Hose mit 20-%-Schattenfläche, schwarze Schuhe auf weißen Sohlen und ein schwarzer Derby-Stock mit weißem Ring.",
        ),
        "proportions": text(
            "Stature, stoop, shoulder width, joints, limb lengths and the 77 cm cane are the measured ones; the cap sits 12 % larger than the skull, the eye band lies at 45 % of the face height.",
            "Körpergröße, Beugung, Schulterbreite, Gelenke, Gliedmaßenlängen und der 77-cm-Stock sind die gemessenen; die Mütze sitzt 12 % größer als der Schädel, das Augenband liegt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Jacket, sleeves, legs, shoes and hands are boxy tapered bodies, the same in all three views; the left hand is a palm with a mitten and a thumb, the right a palm over a fist slab around the handle; lapels, pockets, knee folds and the back fold are single tapered strokes.",
            "Sakko, Ärmel, Beine, Schuhe und Hände sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die linke Hand ist Handfläche mit Fäustling und Daumen, die rechte Handfläche über einer Faustscheibe um den Griff; Revers, Taschen, Kniefalten und Rückenfalte sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, the tweed weave, the cardigan, shirt collar, laces, wrinkles but one, the mouth under the moustache.", "Einzelne Finger, das Tweedmuster, die Strickjacke, Hemdkragen, Schnürsenkel, Falten bis auf eine, der Mund unter dem Schnurrbart."),
    },
    "100": {
        "essence": text(
            "The grandfather in fewer, bolder shapes: black cap with one glint, four white nape spikes, a black eye wedge under one heavy brow, the white moustache, 50 % jacket with one black shadow plane and a white shirt wedge, white trousers with a 20 % plane, black shoes, the cane a black stroke at true width.",
            "Der Großvater in weniger, kräftigeren Formen: schwarze Mütze mit einem Glanz, vier weiße Nackenstacheln, schwarzer Augenkeil unter einer schweren Braue, der weiße Schnurrbart, Sakko in 50 % mit einer schwarzen Schattenfläche und weißem Hemdkeil, weiße Hose mit 20-%-Fläche, schwarze Schuhe, der Stock ein schwarzer Strich in wahrer Breite.",
        ),
        "proportions": text("Measured stature, stoop, widths, joints and cane; eye band at 45 % of the face height.", "Gemessene Größe, Beugung, Breiten, Gelenke und Stock; Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; hands are a palm with a mitten or a fist; shoe and sole are one black wedge.", "Zwei oder drei Schnitte je Körper; die Hände sind Handfläche mit Fäustling oder Faust; Schuh und Sohle sind ein schwarzer Keil."),
        "omitted": text("Thumbs, cuffs, buttons, pockets, lapels, glasses, ears, the cane band and every fold.", "Daumen, Manschetten, Knöpfe, Taschen, Revers, Brille, Ohren, der Stockring und jede Falte."),
    },
    "200": {
        "essence": text(
            "A small bold figure: black cap with its peak, two white nape spikes, the eyes one black dash across the white face, 50 % jacket with one black shadow plane, white legs, black shoes, the cane a black stroke.",
            "Eine kleine, kräftige Figur: schwarze Mütze mit Schirm, zwei weiße Nackenstacheln, die Augen ein schwarzer Strich quer über das weiße Gesicht, Sakko in 50 % mit einer schwarzen Schattenfläche, weiße Beine, schwarze Schuhe, der Stock ein schwarzer Strich.",
        ),
        "proportions": text("Measured stature, stoop, widths, joints and cane.", "Gemessene Größe, Beugung, Breiten, Gelenke und Stock."),
        "simplified": text("One body per part, each hand one wedge, the cane at its true thickness.", "Ein Körper je Teil, jede Hand ein Keil, der Stock in wahrer Dicke."),
        "omitted": text("Nose stroke, moustache, brows, shirt, soles and every fold.", "Nasenstrich, Schnurrbart, Brauen, Hemd, Sohlen und jede Falte."),
    },
    "500": {
        "essence": text(
            "The grandfather as a sign: black peaked cap on a white face wedge, the stooped jacket spot black, white legs, black feet, the cane one black stroke ahead of him.",
            "Der Großvater als Zeichen: schwarze Schirmmütze auf weißem Gesichtskeil, das gebeugte Sakko tiefschwarz, weiße Beine, schwarze Füße, der Stock ein schwarzer Strich vor ihm.",
        ),
        "proportions": text("Measured stature, stoop and widths; the cane at its true thickness, never thickened.", "Gemessene Größe, Beugung und Breiten; der Stock in wahrer Dicke, nie verdickt."),
        "simplified": text("Head, jacket in two bodies and per side sleeve, forearm, hand, thigh, shank and foot.", "Kopf, Sakko in zwei Körpern und je Seite Ärmel, Unterarm, Hand, Oberschenkel, Unterschenkel und Fuß."),
        "omitted": text("Face, hair, neck, every screentone and every stroke; the hands turn black with the sleeves.", "Gesicht, Haar, Hals, jede Rasterfolie und jeder Strich; die Hände werden mit den Ärmeln schwarz."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy stooped jacket in 50 % with black shadow planes standing proud on the faces turned ahead and left, white trousers with 20 % planes, a pointed face with inset eyes, bushy brow capsules and a glasses bar, a white moustache with two spikes, a white hair mass of nine cones under a black cap with a peak, black shoes on white soles, a black cane with handle, band and ferrule.",
            "Die Figur der Zeichnung als Körper: kantiges gebeugtes Sakko in 50 % mit schwarzen Schattenflächen, die auf den nach vorn und links gewandten Seiten vorstehen, weiße Hose mit 20-%-Flächen, spitzes Gesicht mit eingesetzten Augen, buschigen Brauenkapseln und Brillensteg, weißer Schnurrbart mit zwei Stacheln, weiße Haarmasse aus neun Kegeln unter schwarzer Mütze mit Schirm, schwarze Schuhe auf weißen Sohlen, schwarzer Stock mit Griff, Ring und Zwinge.",
        ),
        "proportions": text("The measured joints, lengths and widths; cap, hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Mütze, Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; hands as palm slab, mitten or fist slab and thumb.", "Ein Loft je Abschnitt, an den Gelenken überlappend; Hände als Handflächenscheibe, Fäustling oder Faustscheibe und Daumen."),
        "omitted": text("Single fingers, glasses rims, laces, seams and the mouth.", "Einzelne Finger, Brillenränder, Schnürsenkel, Nähte und der Mund."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy 50 % jacket with one black shadow plane, white legs with 20 % planes, five hair cones under the black cap, inset eyes under heavy brows, the moustache, black shoes, cane with handle.", "Die 1:100-Zeichnung als Körper: kantiges Sakko in 50 % mit einer schwarzen Schattenfläche, weiße Beine mit 20-%-Flächen, fünf Haarkegel unter der schwarzen Mütze, eingesetzte Augen unter schweren Brauen, der Schnurrbart, schwarze Schuhe, Stock mit Griff."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm except the cane at its true section.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm außer dem Stock in wahrem Querschnitt."),
        "omitted": text("Thumbs, cuffs, buttons, glasses, ears, band and ferrule.", "Daumen, Manschetten, Knöpfe, Brille, Ohren, Ring und Zwinge."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, two hair cones, one black eye band, black cap with peak, one black shadow plane on the jacket, white legs, black shoes, black cane.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, zwei Haarkegel, ein schwarzes Augenband, schwarze Mütze mit Schirm, eine schwarze Schattenfläche am Sakko, weiße Beine, schwarze Schuhe, schwarzer Stock."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft, each hand one wedge.", "Zwei Schnitte je Loft, jede Hand ein Keil."),
        "omitted": text("Moustache, brows, shirt and soles.", "Schnurrbart, Brauen, Hemd und Sohlen."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under the black peaked cap, black jacket, sleeves and hands, white legs, black feet, black cane.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Schirmmütze, Sakko, Ärmel und Hände schwarz, weiße Beine, schwarze Füße, schwarzer Stock."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Nineteen bodies of two or three sections.", "Neunzehn Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, hair, neck and every shadow plane.", "Gesicht, Haar, Hals und jede Schattenfläche."),
    },
}
