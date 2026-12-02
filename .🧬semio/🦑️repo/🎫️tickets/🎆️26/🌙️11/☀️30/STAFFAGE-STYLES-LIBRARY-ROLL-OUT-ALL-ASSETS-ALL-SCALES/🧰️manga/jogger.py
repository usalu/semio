"""🏃️ Manga jogger, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: spot-black hair swept back in big spikes under a white headband with flying tails, large eyes and an open mouth, a white shirt with one black chest band, spot-black shorts with a white side stripe, bare limbs with 20 % shadow planes, fists, and black shoes on white soles."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the jogger: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Shirt, shorts, limbs, fists and shoes are boxy bodies bound to their bones, so every phase of the run cycle and the stretches are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig des Joggers gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Shirt, Shorts, Gliedmaßen, Fäuste und Schuhe sind kantige Körper an ihren Knochen, jede Phase des Laufzyklus und die Dehnübungen sind Projektionen einer Figur.",
)

LEG = {"lift": {"front": 0.06}}
ARM = {"lift": {"front": 0.2}}


def trunk(scale):
    """👕️ The bodies of the trunk as rows."""
    light = {"region": "shirt", **({"shade": ("tone-light", 0.5 if scale == "200" else 0.26, 0.4 if scale == "200" else 0.2, 0.14), "keep": 0.62, "proud": 0.27} if scale != "500" else {})}
    shorts = [(-0.016, 0.845, 0, 0.118, 0.166), (-0.016, 0.97, 0, 0.122, 0.168), (-0.014, 1.095, 0, 0.112, 0.16)]
    waist = [(0.01, 1.02, 0, 0.132, 0.18), (0.01, 1.15, 0, 0.13, 0.176), (0.01, 1.28, 0, 0.136, 0.182)]
    chest = [(0.01, 1.24, 0, 0.136, 0.18), (0.011, 1.4, 0, 0.138, 0.186), (0.01, 1.5, 0, 0.13, 0.184), (-0.01, 1.562, 0, 0.085, 0.12)]
    neck = ("neck", "neck", "white", "y", [(-0.03, 1.55, 0, 0.058, 0.058), (-0.045, 1.68, 0, 0.052, 0.052)], 2.5, "skin", {})
    band = ("chest-band", "chest", "black", "y", [(0.011, 1.4, 0, 0.14, 0.188), (0.011, 1.452, 0, 0.137, 0.187)], 4, "cotton-clothing", {"role": "detail", "dz": 0.002})
    if scale == "50":
        return [("shorts", "pelvis", "black", "y", shorts, 3, "nylon-clothing", {}), ("shirt-waist", "torso", "white", "y", waist, 4, "cotton-clothing", light), ("shirt", "chest", "white", "y", chest, 4, "cotton-clothing", light), band, neck]
    if scale == "100":
        return [("shorts", "pelvis", "black", "y", [shorts[0], shorts[2]], 3, "nylon-clothing", {}), ("shirt-waist", "torso", "white", "y", [waist[0], waist[2]], 4, "cotton-clothing", light), ("shirt", "chest", "white", "y", [chest[0], chest[2], chest[3]], 4, "cotton-clothing", light), band, neck]
    if scale == "200":
        return [("shorts", "pelvis", "black", "y", [shorts[0], shorts[2]], 3, "nylon-clothing", {}), ("shirt", "chest", "white", "y", [waist[0], chest[2], (-0.014, 1.6, 0, 0.08, 0.1)], 4, "cotton-clothing", light), neck]
    return [("shorts", "pelvis", "black", "y", [shorts[0], shorts[2]], 3, "nylon-clothing", {}), ("shirt", "chest", "white", "y", [waist[0], chest[2], (-0.03, 1.65, 0, 0.07, 0.08)], 4, "cotton-clothing", light)]


def limbs(s, sfx, scale):
    """🦵️ The bodies of one side as rows; `s` is +1 for the left and -1 for the right."""
    zs, zf, za = 0.094 * s, 0.094 * s, 0.175 * s
    far = s > 0
    rich = scale in ("50", "100")
    skin = {**({"shade": ("tone-light", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "tone-light"} if far and rich else {})}
    leg = {**skin, **LEG, "region": f"leg-{sfx}"}
    arm = {**skin, **ARM, "region": f"arm-{sfx}"}
    top = {**skin, "region": f"arm-{sfx}"}
    pants = [(0.0, 0.99, 0.095 * s, 0.108, 0.094), (0.002, 0.79, 0.098 * s, 0.106, 0.094)]
    thigh = [(0.004, 0.85, 0.096 * s, 0.098, 0.088), (0.004, 0.68, 0.096 * s, 0.086, 0.078), (-0.004, 0.48, 0.092 * s, 0.066, 0.062)]
    shank = [(-0.006, 0.555, 0.09 * s, 0.068, 0.062), (-0.012, 0.4, 0.088 * s, 0.068, 0.06), (-0.008, 0.2, 0.086 * s, 0.05, 0.048), (-0.004, 0.07, 0.086 * s, 0.042, 0.042)]
    shoe = [(-0.073, 0.044, zf, 0.042, 0.042), (0.0, 0.045, zf, 0.043, 0.05), (0.07, 0.04, zf, 0.04, 0.052), (0.136, 0.03, zf, 0.03, 0.052)]
    toe = [(0.13, 0.03, zf, 0.03, 0.052), (0.19, 0.026, zf, 0.026, 0.046), (0.2236, 0.02, zf, 0.02, 0.03)]
    sleeve = [(0.004, 1.515, 0.166 * s, 0.05, 0.052), (0.004, 1.47, 0.17 * s, 0.06, 0.059), (0.004, 1.33, 0.172 * s, 0.058, 0.056)]
    upper = [(0.004, 1.36, 0.174 * s, 0.05, 0.046), (0.004, 1.13, za, 0.044, 0.042)]
    fore = [(0.004, 1.185, za, 0.046, 0.043), (0.003, 1.05, za, 0.044, 0.04), (0.003, 0.89, za, 0.034, 0.03)]
    rows = []
    add = lambda id, bone, *rest: rows.append((f"{id}-{sfx}", f"{bone}-{sfx}", *rest))
    if scale == "50":
        add("thigh", "thigh", "white", "y", thigh, 3, "skin", leg)
        add("shorts-leg", "thigh", "black", "y", pants, 3, "nylon-clothing", {**LEG, "dz": 0.002})
        add("shorts-stripe", "thigh", "white", "y", [(0.0, 0.985, 0.19 * s, 0.012, 0.003), (0.002, 0.794, 0.193 * s, 0.012, 0.003)], 4, "nylon-clothing", {**LEG, "role": "texture", "dz": 0.003, "on": pants})
        add("shank", "shank", "white", "y", shank, 3, "skin", leg)
        add("shoe", "foot", "black", "x", shoe, 4, "leather-shoe", LEG)
        add("shoe-toe", "toe", "black", "x", toe, 4, "leather-shoe", LEG)
        add("sole", "foot", "white", "x", [(-0.05, 0.007, zf, 0.007, 0.053), (0.136, 0.007, zf, 0.007, 0.054)], 6, "leather-shoe", {**LEG, "role": "detail", "dz": 0.003})
        add("sole-toe", "toe", "white", "x", [(0.13, 0.007, zf, 0.007, 0.054), (0.215, 0.006, zf, 0.006, 0.036)], 6, "leather-shoe", {**LEG, "role": "detail", "dz": 0.003})
        add("shoe-flash", "foot", "white", "x", [(0.02, 0.066, 0.146 * s, 0.0012, 0.003), (0.06, 0.046, 0.147 * s, 0.009, 0.003), (0.1, 0.03, 0.147 * s, 0.0012, 0.003)], 2, "leather-shoe", {**LEG, "role": "texture", "dz": 0.004, "on": shoe})
        add("knee", "shank", "black", "z", ribbon([(0.06, 0.538, 0.09 * s - 0.03), (0.064, 0.526, 0.09 * s), (0.06, 0.534, 0.09 * s + 0.03)], 0.004, 0.005), 2, "skin", {**LEG, "role": "texture", "dz": 0.001})
        add("upper-arm", "upper-arm", "white", "y", upper, 3, "skin", top)
        add("sleeve", "upper-arm", "white", "y", sleeve, 3, "cotton-clothing", {**top, "dz": 0.002, "region": f"sleeve-{sfx}"})
        add("forearm", "forearm", "white", "y", fore, 3, "skin", arm)
        add("fist", "hand", "white", "y", [(0.004, 0.9, 0.168 * s, 0.034, 0.026), (0.004, 0.84, 0.166 * s, 0.044, 0.03), (0.004, 0.79, 0.165 * s, 0.04, 0.03)], 4, "skin", ARM)
        add("fingers", "fingers", "white", "y", [(0.004, 0.8, 0.166 * s, 0.04, 0.028), (0.004, 0.731, 0.16 * s, 0.03, 0.024)], 4, "skin", ARM)
        add("thumb", "hand", "white", "y", [(0.04, 0.86, 0.16 * s, 0.014, 0.012), (0.052, 0.8, 0.15 * s, 0.011, 0.01)], 3, "skin", ARM)
        if s > 0:
            add("watch", "forearm", "black", "y", [(0.003, 0.928, za, 0.038, 0.034), (0.003, 0.902, za, 0.037, 0.033)], 3, "leather-shoe", {**ARM, "role": "detail", "dz": 0.002})
    elif scale == "100":
        add("thigh", "thigh", "white", "y", [thigh[0], thigh[2]], 3, "skin", leg)
        add("shorts-leg", "thigh", "black", "y", pants, 3, "nylon-clothing", {**LEG, "dz": 0.002})
        add("shank", "shank", "white", "y", [shank[0], shank[1], shank[3]], 3, "skin", leg)
        add("shoe", "foot", "black", "x", [shoe[0], shoe[1], shoe[3]], 4, "leather-shoe", LEG)
        add("shoe-toe", "toe", "black", "x", [toe[0], toe[2]], 4, "leather-shoe", LEG)
        add("upper-arm", "upper-arm", "white", "y", upper, 3, "skin", top)
        add("sleeve", "upper-arm", "white", "y", [sleeve[0], sleeve[1], sleeve[2]], 3, "cotton-clothing", {**top, "dz": 0.002, "region": f"sleeve-{sfx}"})
        add("forearm", "forearm", "white", "y", [fore[0], fore[2]], 3, "skin", arm)
        add("fist", "hand", "white", "y", [(0.004, 0.9, 0.168 * s, 0.034, 0.028), (0.004, 0.84, 0.166 * s, 0.044, 0.032), (0.004, 0.731, 0.162 * s, 0.036, 0.03)], 4, "skin", ARM)
    elif scale == "200":
        add("thigh", "thigh", "white", "y", [thigh[0], thigh[2]], 3, "skin", leg)
        add("shorts-leg", "thigh", "black", "y", pants, 3, "nylon-clothing", {**LEG, "dz": 0.002})
        add("shank", "shank", "white", "y", [(-0.006, 0.555, 0.09 * s, 0.068, 0.062), (-0.004, 0.07, 0.086 * s, 0.046, 0.046)], 3, "skin", leg)
        add("shoe", "foot", "black", "x", [(-0.073, 0.046, zf, 0.046, 0.046), (0.136, 0.034, zf, 0.034, 0.052)], 4, "leather-shoe", LEG)
        add("shoe-toe", "toe", "black", "x", [(0.13, 0.034, zf, 0.034, 0.052), (0.2236, 0.024, zf, 0.024, 0.034)], 4, "leather-shoe", LEG)
        add("arm", "upper-arm", "white", "y", [(0.004, 1.51, 0.17 * s, 0.056, 0.059), (0.004, 1.13, za, 0.046, 0.044)], 3, "cotton-clothing", top)
        add("forearm", "forearm", "white", "y", [fore[0], (0.003, 0.89, za, 0.038, 0.034)], 3, "skin", arm)
        add("fist", "hand", "white", "y", [(0.004, 0.9, 0.17 * s, 0.04, 0.032), (0.004, 0.731, 0.164 * s, 0.04, 0.03)], 4, "skin", ARM)
    else:
        add("thigh", "thigh", "black", "y", [(0.002, 0.99, 0.096 * s, 0.106, 0.094), (-0.004, 0.48, 0.092 * s, 0.07, 0.068)], 3, "skin", leg)
        add("shank", "shank", "black", "y", [(-0.006, 0.555, 0.09 * s, 0.07, 0.066), (-0.004, 0.07, 0.088 * s, 0.05, 0.05)], 3, "skin", leg)
        add("shoe", "foot", "black", "x", [(-0.073, 0.046, zf, 0.046, 0.05), (0.136, 0.04, zf, 0.04, 0.054)], 4, "leather-shoe", LEG)
        add("shoe-toe", "toe", "black", "x", [(0.13, 0.04, zf, 0.04, 0.054), (0.2236, 0.032, zf, 0.032, 0.042)], 4, "leather-shoe", LEG)
        add("arm", "upper-arm", "white", "y", [(0.004, 1.51, 0.17 * s, 0.058, 0.059), (0.004, 1.13, za, 0.05, 0.05)], 3, "cotton-clothing", top)
        add("forearm", "forearm", "white", "y", [(0.004, 1.185, za, 0.05, 0.05), (0.003, 0.89, za, 0.042, 0.042)], 3, "skin", arm)
        add("fist", "hand", "white", "y", [(0.004, 0.9, 0.172 * s, 0.044, 0.04), (0.004, 0.731, 0.166 * s, 0.042, 0.038)], 4, "skin", ARM)
    return rows


def rows_of(scale):
    rows = trunk(scale)
    for sfx, s in SIDES:
        rows += limbs(s, sfx, scale)
    if scale == "50":
        rows.append(("shirt-fold-1", "torso", "black", "y", ribbon([(0.143, 1.22, 0.05), (0.141, 1.13, 0.072), (0.142, 1.04, 0.06)], 0.004, 0.005), 2, "cotton-clothing", {"role": "texture", "dz": 0.001}))
        rows.append(("shirt-fold-2", "torso", "black", "y", ribbon([(0.143, 1.2, -0.08), (0.141, 1.12, -0.06), (0.142, 1.05, -0.07)], 0.004, 0.004), 2, "cotton-clothing", {"role": "texture", "dz": 0.001}))
        rows.append(("collar", "chest", "black", "z", ribbon([(0.074, 1.558, -0.06), (0.086, 1.538, 0.0), (0.074, 1.558, 0.06)], 0.004, 0.005), 2, "cotton-clothing", {"role": "texture", "dz": 0.001}))
    return rows


ZE, ZF, ZP = 3.1, 3.21, 4.84
BAND_E = [(0.05, 1.75), (0.052, 1.78), (-0.02, 1.79), (-0.118, 1.776), (-0.118, 1.748), (-0.02, 1.762)]
BAND_F = [(-0.082, 1.752), (-0.084, 1.782), (0.084, 1.782), (0.082, 1.752)]


def head50(a):
    a.el("chin-shadow", "neck", P([(-0.044, 1.606), (0.026, 1.584), (0.01, 1.562), (-0.034, 1.576)]), "black", role="texture", z=ZE - 0.001)
    a.el("face", "head", G([(0.024, 1.582), (-0.046, 1.604), (-0.1, 1.644, "s"), (-0.122, 1.71, "s"), (-0.09, 1.79, "s"), (-0.02, 1.8, "s"), (0.04, 1.76, "s"), (0.048, 1.722), (0.047, 1.708), (0.069, 1.668), (0.05, 1.66), (0.054, 1.642), (0.046, 1.634), (0.05, 1.622), (0.044, 1.6, "s")]), "white", z=ZE)
    a.el("mouth", "head", P([(0.03, 1.636), (0.048, 1.634), (0.041, 1.62)]), "black", role="texture", z=ZE + 0.001)
    a.el("lash", "head", K([(0.0, 1.698), (0.024, 1.707), (0.043, 1.697)], 0.009, peak=0.45), "black", role="texture", z=ZE + 0.001)
    a.el("iris", "head", E(0.028, 1.686, 0.01, 0.016), "black", role="texture", z=ZE + 0.001)
    a.el("eye-glint", "head", E(0.025, 1.692, 0.004, 0.0045), "white", role="texture", z=ZE + 0.002)
    a.el("brow", "head", K([(0.004, 1.724), (0.026, 1.733), (0.046, 1.722)], 0.007, peak=0.4), "black", role="texture", z=ZE + 0.001)
    a.el("hair", "head", P([(0.044, 1.752), (0.062, 1.772), (0.036, 1.782), (0.05, 1.812), (0.012, 1.806), (0.0, 1.832), (-0.03, 1.81), (-0.06, 1.83), (-0.076, 1.8), (-0.118, 1.806), (-0.11, 1.77), (-0.142, 1.752), (-0.112, 1.73), (-0.129, 1.69), (-0.098, 1.69), (-0.1, 1.65), (-0.076, 1.68), (-0.066, 1.724), (-0.04, 1.735), (-0.03, 1.7), (-0.012, 1.742), (0.01, 1.73), (0.026, 1.752)]), "black", z=ZE + 0.004)
    a.el("headband", "head", P(BAND_E), "white", z=ZE + 0.006)
    a.el("headband-tail", "head", P([(-0.114, 1.768), (-0.142, 1.75), (-0.13, 1.742), (-0.14, 1.722), (-0.112, 1.75)]), "white", role="detail", z=ZE + 0.007)
    a.el("ear", "head", G([(-0.072, 1.71), (-0.056, 1.716, "s"), (-0.048, 1.694, "s"), (-0.058, 1.664), (-0.07, 1.676)]), "white", role="detail", z=ZE + 0.005)

    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.07, 1.708), (s * 0.087, 1.716, "s"), (s * 0.09, 1.69, "s"), (s * 0.072, 1.664)]), "white", role="detail", z=ZF - 0.0005)
    a.fr("face", "head", G([(0, 1.582), (0.044, 1.606), (0.07, 1.66, "s"), (0.075, 1.72, "s"), (0.06, 1.79, "s"), (0, 1.806, "s"), (-0.06, 1.79, "s"), (-0.075, 1.72, "s"), (-0.07, 1.66, "s"), (-0.044, 1.606)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"lash-{sfx}", "head", K([(s * 0.056, 1.697), (s * 0.035, 1.707), (s * 0.014, 1.698)], 0.009, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr(f"iris-{sfx}", "head", E(s * 0.035, 1.686, 0.012, 0.017), "black", role="texture", z=ZF + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.035 - 0.004, 1.693, 0.0045, 0.005), "white", role="texture", z=ZF + 0.002)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.06, 1.722), (s * 0.038, 1.732), (s * 0.014, 1.722)], 0.007, peak=0.5), "black", role="texture", z=ZF + 0.001)
    a.fr("nose", "head", P([(0.0, 1.66), (0.009, 1.644), (-0.001, 1.647)]), "black", role="texture", z=ZF + 0.001)
    a.fr("mouth", "head", P([(-0.015, 1.63), (0.015, 1.63), (0, 1.615)]), "black", role="texture", z=ZF + 0.001)
    a.fr("hair", "head", P([(-0.078, 1.69), (-0.074, 1.74), (-0.1, 1.77), (-0.076, 1.784), (-0.084, 1.814), (-0.046, 1.808), (-0.03, 1.832), (0.0, 1.812), (0.03, 1.83), (0.05, 1.806), (0.084, 1.812), (0.076, 1.782), (0.1, 1.766), (0.074, 1.74), (0.078, 1.69), (0.064, 1.725), (0.05, 1.75), (0.03, 1.738), (0.012, 1.758), (-0.01, 1.732), (-0.03, 1.752), (-0.05, 1.726), (-0.062, 1.742)]), "black", z=ZF + 0.004)
    a.fr("headband", "head", P(BAND_F), "white", z=ZF + 0.006)

    a.pl("face", "head", G([(0.0, -0.07), (0.035, -0.045, "s"), (0.046, -0.012), (0.069, 0), (0.046, 0.012), (0.035, 0.045, "s"), (0.0, 0.07)]), "white", z=ZP)
    a.pl("hair", "head", P([(0.012, 0.0), (0.03, -0.022), (0.004, -0.036), (0.022, -0.06), (-0.012, -0.062), (-0.014, -0.09), (-0.044, -0.078), (-0.064, -0.098), (-0.09, -0.076), (-0.12, -0.07), (-0.116, -0.04), (-0.142, -0.02), (-0.122, 0.0), (-0.142, 0.02), (-0.116, 0.04), (-0.12, 0.07), (-0.09, 0.076), (-0.064, 0.098), (-0.044, 0.078), (-0.014, 0.09), (-0.012, 0.062), (0.022, 0.06), (0.004, 0.036), (0.03, 0.022)]), "black", z=ZP + 0.004)
    a.pl("headband", "head", K([(-0.004, -0.07), (0.028, 0), (-0.004, 0.07)], 0.014, peak=0.5, head=0.008, tail=0.008), "white", role="texture", z=ZP + 0.005)


def head100(a):
    a.el("face", "head", G([(0.024, 1.582), (-0.046, 1.604), (-0.1, 1.644, "s"), (-0.122, 1.71, "s"), (-0.09, 1.79, "s"), (-0.02, 1.8, "s"), (0.04, 1.76, "s"), (0.048, 1.712), (0.069, 1.668), (0.05, 1.654), (0.044, 1.6, "s")]), "white", z=ZE)
    a.el("eye", "head", P([(0.002, 1.702), (0.044, 1.698), (0.038, 1.67), (0.018, 1.67)]), "black", role="texture", z=ZE + 0.001)
    a.el("hair", "head", P([(0.044, 1.752), (0.06, 1.776), (0.036, 1.79), (0.03, 1.822), (-0.008, 1.806), (-0.04, 1.832), (-0.07, 1.8), (-0.11, 1.81), (-0.11, 1.772), (-0.142, 1.752), (-0.112, 1.726), (-0.125, 1.68), (-0.094, 1.69), (-0.09, 1.65), (-0.066, 1.724), (-0.03, 1.7), (-0.012, 1.742), (0.02, 1.734)]), "black", z=ZE + 0.004)
    a.el("headband", "head", P(BAND_E), "white", z=ZE + 0.006)
    a.fr("face", "head", G([(0, 1.582), (0.044, 1.606), (0.07, 1.66, "s"), (0.075, 1.72, "s"), (0.06, 1.79, "s"), (0, 1.806, "s"), (-0.06, 1.79, "s"), (-0.075, 1.72, "s"), (-0.07, 1.66, "s"), (-0.044, 1.606)]), "white", z=ZF)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.702), (s * 0.012, 1.7), (s * 0.02, 1.67), (s * 0.048, 1.668)]), "black", role="texture", z=ZF + 0.001)
    a.fr("nose", "head", P([(0.0, 1.662), (0.011, 1.642), (-0.002, 1.646)]), "black", role="texture", z=ZF + 0.001)
    a.fr("mouth", "head", P([(-0.016, 1.632), (0.016, 1.632), (0, 1.612)]), "black", role="texture", z=ZF + 0.001)
    a.fr("hair", "head", P([(-0.078, 1.69), (-0.074, 1.74), (-0.1, 1.768), (-0.08, 1.812), (-0.03, 1.806), (0.0, 1.832), (0.04, 1.806), (0.084, 1.812), (0.076, 1.78), (0.1, 1.766), (0.074, 1.74), (0.078, 1.69), (0.056, 1.746), (0.02, 1.73), (-0.01, 1.756), (-0.05, 1.726)]), "black", z=ZF + 0.004)
    a.fr("headband", "head", P(BAND_F), "white", z=ZF + 0.006)
    a.pl("face", "head", G([(0.0, -0.07), (0.035, -0.045, "s"), (0.046, -0.012), (0.069, 0), (0.046, 0.012), (0.035, 0.045, "s"), (0.0, 0.07)]), "white", z=ZP)
    a.pl("hair", "head", P([(0.012, 0.0), (0.03, -0.03), (-0.004, -0.05), (-0.014, -0.09), (-0.064, -0.098), (-0.1, -0.07), (-0.116, -0.04), (-0.142, 0.0), (-0.116, 0.04), (-0.1, 0.07), (-0.064, 0.098), (-0.014, 0.09), (-0.004, 0.05), (0.03, 0.03)]), "black", z=ZP + 0.004)


def head200(a):
    a.el("face", "head", P([(0.024, 1.582), (-0.046, 1.604), (-0.11, 1.66), (-0.12, 1.74), (-0.08, 1.795), (0.02, 1.79), (0.048, 1.73), (0.069, 1.668), (0.044, 1.602)]), "white", z=ZE)
    a.el("eye", "head", P([(-0.02, 1.706), (0.052, 1.706), (0.056, 1.678), (-0.018, 1.676)]), "black", role="texture", z=ZE + 0.001)
    a.el("hair", "head", P([(0.042, 1.74), (0.05, 1.8), (0.0, 1.8), (-0.03, 1.832), (-0.07, 1.8), (-0.12, 1.806), (-0.142, 1.76), (-0.112, 1.72), (-0.12, 1.67), (-0.086, 1.69), (-0.066, 1.73), (-0.02, 1.724)]), "black", z=ZE + 0.004)
    a.fr("face", "head", P([(0, 1.582), (0.048, 1.612), (0.075, 1.69), (0.07, 1.77), (0.0, 1.806), (-0.07, 1.77), (-0.075, 1.69), (-0.048, 1.612)]), "white", z=ZF)
    a.fr("eye", "head", P([(-0.072, 1.708), (0.072, 1.708), (0.068, 1.678), (-0.068, 1.678)]), "black", role="texture", z=ZF + 0.001)
    a.fr("hair", "head", P([(-0.08, 1.69), (-0.1, 1.768), (-0.06, 1.832), (-0.02, 1.806), (0.03, 1.832), (0.1, 1.772), (0.08, 1.69), (0.066, 1.742), (0.0, 1.726), (-0.066, 1.742)]), "black", z=ZF + 0.004)
    a.pl("face", "head", P([(0.0, -0.07), (0.042, -0.04), (0.069, 0), (0.042, 0.04), (0.0, 0.07)]), "white", z=ZP)
    a.pl("hair", "head", P([(0.016, 0.0), (0.006, -0.08), (-0.064, -0.098), (-0.11, -0.06), (-0.142, 0.0), (-0.11, 0.06), (-0.064, 0.098), (0.006, 0.08)]), "black", z=ZP + 0.004)


def head500(a):
    a.el("face", "head", P([(0.024, 1.586), (-0.08, 1.62), (-0.12, 1.72), (-0.04, 1.79), (0.045, 1.73), (0.069, 1.668)]), "white", z=ZE)
    a.el("hair", "head", P([(0.045, 1.73), (0.03, 1.826), (-0.024, 1.796), (-0.08, 1.832), (-0.137, 1.72), (-0.1, 1.65), (-0.07, 1.72)]), "black", z=ZE + 0.004)
    a.fr("face", "head", P([(0, 1.586), (0.068, 1.636), (0.074, 1.74), (-0.074, 1.74), (-0.068, 1.636)]), "white", z=ZF)
    a.fr("hair", "head", P([(-0.086, 1.69), (-0.096, 1.78), (-0.05, 1.832), (0.0, 1.8), (0.05, 1.832), (0.096, 1.78), (0.086, 1.69), (0.06, 1.74), (-0.06, 1.74)]), "black", z=ZF + 0.004)
    a.pl("face", "head", P([(0.0, -0.066), (0.069, 0), (0.0, 0.066)]), "white", z=ZP)
    a.pl("hair", "head", P([(0.016, 0.0), (0.006, -0.086), (-0.09, -0.09), (-0.137, 0.0), (-0.09, 0.09), (0.006, 0.086)]), "black", z=ZP + 0.004)


def draw(a, scale):
    k = Kit(a.slug)
    lay(a, k, rows_of(scale))
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a)


CROWN = (-0.05, 1.75, 0)
SPIKES = {
    "50": [((0.062, 1.772, 0.02), 0.02), ((0.05, 1.812, -0.02), 0.026), ((0.0, 1.832, 0.03), 0.03), ((-0.06, 1.83, -0.03), 0.032), ((-0.118, 1.806, 0.02), 0.032), ((-0.142, 1.752, 0.0), 0.03), ((-0.129, 1.69, 0.03), 0.028), ((-0.129, 1.69, -0.03), 0.028), ((-0.1, 1.65, 0.0), 0.026),
           ((-0.03, 1.81, 0.085), 0.028), ((-0.03, 1.812, -0.085), 0.028), ((-0.05, 1.77, 0.1), 0.028), ((-0.05, 1.766, -0.1), 0.028), ((-0.1, 1.79, 0.07), 0.03), ((-0.1, 1.79, -0.07), 0.03), ((0.02, 1.8, 0.06), 0.024), ((0.02, 1.8, -0.06), 0.024), ((-0.12, 1.74, 0.06), 0.026), ((-0.12, 1.74, -0.06), 0.026)],
    "100": [((0.06, 1.776, 0.0), 0.03), ((0.03, 1.822, 0.03), 0.04), ((-0.04, 1.832, -0.03), 0.044), ((-0.11, 1.81, 0.02), 0.044), ((-0.142, 1.752, 0.0), 0.04), ((-0.125, 1.68, 0.0), 0.036), ((-0.04, 1.79, 0.1), 0.036), ((-0.04, 1.79, -0.1), 0.036), ((-0.09, 1.65, 0.0), 0.03)],
    "200": [((0.05, 1.8, 0.0), 0.046), ((-0.03, 1.832, 0.05), 0.05), ((-0.07, 1.826, -0.06), 0.05), ((-0.142, 1.76, 0.0), 0.05), ((-0.12, 1.67, 0.0), 0.04)],
    "500": [((0.03, 1.826, 0.0), 0.04), ((-0.08, 1.832, 0.0), 0.044), ((-0.137, 1.72, 0.0), 0.04)],
}


def model(m, scale):
    k = Kit(m.slug)
    build(m, k, rows_of(scale), scale)
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.01, 1.588, 0, 0.03, 0.03), (-0.03, 1.68, 0, 0.096, 0.074), (-0.04, 1.78, 0, 0.07, 0.06)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.02, 1.586, 0, 0.02, 0.016), (-0.008, 1.616, 0, 0.056, 0.05), (-0.036, 1.676, 0, 0.086, 0.074), (-0.04, 1.73, 0, 0.088, 0.076), (-0.045, 1.79, 0, 0.066, 0.058), (-0.047, 1.806, 0, 0.03, 0.03)], exponent=2.3)
    if scale in ("50", "100"):
        m.cap("nose", "head", "white", (0.04, 1.676, 0), (0.069, 1.668, 0), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.04, 1.686, 0.035 * s), (0.007, 0.016, 0.012) if scale == "50" else (0.009, 0.017, 0.021), rot=[("y", -22 * s)], role="detail")
            if scale == "50":
                m.ball(f"eye-glint-{sfx}", "head", "white", (0.046, 1.693, 0.035 * s - 0.004), (0.0035, 0.0045, 0.004), role="texture")
                m.cap(f"brow-{sfx}", "head", "black", (0.05, 1.727, 0.014 * s), (0.036, 1.724, 0.06 * s), 0.004, 0.001, role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (-0.06, 1.69, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
        m.ball("mouth", "head", "black", (0.04, 1.628, 0), (0.008, 0.008, 0.014), role="texture")
    if scale == "50":
        m.ball("chin-shadow", "neck", "black", (-0.012, 1.586, 0), (0.034, 0.014, 0.034), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.006, 1.678, 0, 0.05, 0.068), (0.006, 1.708, 0, 0.05, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    if scale == "500":
        m.ball("hair", "head", "black", (-0.056, 1.75, 0), (0.086, 0.068, 0.086))
    else:
        m.ball("hair", "head", "black", (-0.05, 1.758, 0), (0.086, 0.06, 0.082))
        m.ball("hair-nape", "head", "black", (-0.082, 1.7, 0), (0.045, 0.05, 0.07))
    spikes(m, "head", "black", CROWN, SPIKES[scale])
    m.material = "cotton-clothing"
    if scale in ("50", "100"):
        m.loft("headband", "head", "white", "y", [(-0.036, 1.752, 0, 0.09, 0.084), (-0.036, 1.781, 0, 0.09, 0.084)], exponent=2.2, role="detail")
    if scale == "50":
        m.cap("headband-tail-1", "head", "white", (-0.12, 1.764, 0.012), (-0.142, 1.748, 0.03), 0.01, 0, role="detail")
        m.cap("headband-tail-2", "head", "white", (-0.12, 1.76, -0.008), (-0.14, 1.724, -0.02), 0.01, 0, role="detail")


DECISIONS = {
    "50": {
        "essence": text(
            "A manga runner in full stride: spot-black hair swept back in big spikes, a white headband with two flying tails, large eyes with a glint and a mouth open for breath, a white shirt whose side away from the upper-left light is 20 % screentone and which carries one black chest band, spot-black shorts with a white side stripe, bare arms and legs with 20 % shadow planes and one knee stroke each, fists with a thumb, a black watch, black shoes with a white flash on white soles.",
            "Ein Manga-Läufer in vollem Schritt: schwarzes Haar in großen Stacheln nach hinten gefegt, weißes Stirnband mit zwei fliegenden Enden, große Augen mit Glanzpunkt und ein zum Atmen geöffneter Mund, weißes Shirt, dessen lichtabgewandte Seite in 20-%-Rasterfolie liegt und das einen schwarzen Brustbalken trägt, schwarze Shorts mit weißem Seitenstreifen, nackte Arme und Beine mit 20-%-Schattenflächen und je einem Kniestrich, Fäuste mit Daumen, schwarze Uhr, schwarze Schuhe mit weißem Blitz auf weißen Sohlen.",
        ),
        "proportions": text(
            "Stature, shoulder width, joints and limb lengths are the measured ones; the hair mass is 12 % larger than the skull, the eye sits at 45 % of the face height.",
            "Körpergröße, Schulterbreite, Gelenke und Gliedmaßenlängen sind die gemessenen; die Haarmasse ist 12 % größer als der Schädel, das Auge sitzt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Shirt, shorts, limbs and shoes are boxy tapered bodies, the same in all three views; the calf is one swelling, each hand a fist with a finger slab and a thumb; folds are single tapered strokes.",
            "Shirt, Shorts, Gliedmaßen und Schuhe sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die Wade ist eine Schwellung, jede Hand eine Faust mit Fingerscheibe und Daumen; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, laces, socks, seams, muscles but the calf, nostrils and the lower eyelid.", "Einzelne Finger, Schnürsenkel, Socken, Nähte, Muskeln bis auf die Wade, Nasenlöcher und das Unterlid."),
    },
    "100": {
        "essence": text(
            "The runner in fewer, bolder shapes: nine hair spikes under the white headband, a black eye wedge, an open mouth, white shirt with one 20 % shadow plane and the black chest band, black shorts, bare limbs with 20 % planes, fists, black shoes.",
            "Der Läufer in weniger, kräftigeren Formen: neun Haarstacheln unter dem weißen Stirnband, schwarzer Augenkeil, offener Mund, weißes Shirt mit einer 20-%-Schattenfläche und dem schwarzen Brustbalken, schwarze Shorts, nackte Gliedmaßen mit 20-%-Flächen, Fäuste, schwarze Schuhe.",
        ),
        "proportions": text("Measured stature, widths and joints; hair mass 12 % larger than the skull, eye band at 45 % of the face height.", "Gemessene Größe, Breiten und Gelenke; Haarmasse 12 % größer als der Schädel, Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; the fist is one block; shoe and sole are one black wedge.", "Zwei oder drei Schnitte je Körper; die Faust ist ein Block; Schuh und Sohle sind ein schwarzer Keil."),
        "omitted": text("Thumbs, watch, ears, brows, glints, stripes, headband tails and every fold.", "Daumen, Uhr, Ohren, Brauen, Glanzpunkte, Streifen, Stirnbandenden und jede Falte."),
    },
    "200": {
        "essence": text(
            "A small bold figure: five hair spikes swept back, the eyes one black dash across the white face, white shirt with one 20 % shadow plane, black shorts, white limbs, black shoes.",
            "Eine kleine, kräftige Figur: fünf nach hinten gefegte Haarstacheln, die Augen ein schwarzer Strich quer über das weiße Gesicht, weißes Shirt mit einer 20-%-Schattenfläche, schwarze Shorts, weiße Gliedmaßen, schwarze Schuhe.",
        ),
        "proportions": text("Measured stature, widths and joints.", "Gemessene Größe, Breiten und Gelenke."),
        "simplified": text("One body per part; sleeve and upper arm are one, the fist one wedge.", "Ein Körper je Teil; Ärmel und Oberarm sind eins, die Faust ein Keil."),
        "omitted": text("Nose, mouth, headband, chest band, soles and every fold.", "Nase, Mund, Stirnband, Brustbalken, Sohlen und jede Falte."),
    },
    "500": {
        "essence": text(
            "The runner as a sign: a black hair cap of three swept spikes on a white face wedge, white shirt and arms, black shorts, legs and feet.",
            "Der Läufer als Zeichen: schwarze Haarkappe aus drei gefegten Stacheln auf weißem Gesichtskeil, Shirt und Arme weiß, Shorts, Beine und Füße schwarz.",
        ),
        "proportions": text("Measured stature, widths and joints.", "Gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Head, shirt, shorts and per side arm, forearm, fist, thigh, shank, foot and toe.", "Kopf, Shirt, Shorts und je Seite Arm, Unterarm, Faust, Oberschenkel, Unterschenkel, Fuß und Zehen."),
        "omitted": text("Face, neck, every screentone and every stroke; the bare legs turn spot black.", "Gesicht, Hals, jede Rasterfolie und jeder Strich; die nackten Beine werden tiefschwarz."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy white shirt with a 20 % shadow plane standing proud on the faces turned ahead and left and a black band round the chest, black shorts with a white stripe, bare limbs with 20 % planes, a pointed face with inset eyes and an open mouth, a hair mass of nineteen cones swept back, a white headband ring with two tail spikes, fists with finger slab and thumb, a black watch, black shoes on white soles.",
            "Die Figur der Zeichnung als Körper: kantiges weißes Shirt mit 20-%-Schattenfläche, die auf den nach vorn und links gewandten Seiten vorsteht, und schwarzem Band um die Brust, schwarze Shorts mit weißem Streifen, nackte Gliedmaßen mit 20-%-Flächen, spitzes Gesicht mit eingesetzten Augen und offenem Mund, Haarmasse aus neunzehn nach hinten gefegten Kegeln, weißer Stirnbandring mit zwei Endstacheln, Fäuste mit Fingerscheibe und Daumen, schwarze Uhr, schwarze Schuhe auf weißen Sohlen.",
        ),
        "proportions": text("The measured joints, lengths and widths; hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; the fingers one slab on the finger bone.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die Finger eine Scheibe am Fingerknochen."),
        "omitted": text("Single fingers, laces, socks and seams.", "Einzelne Finger, Schnürsenkel, Socken und Nähte."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy white shirt with one 20 % plane and the black chest band, black shorts, bare limbs with 20 % planes, nine hair cones, the headband ring, inset eyes, open mouth, fists, black shoes.", "Die 1:100-Zeichnung als Körper: kantiges weißes Shirt mit einer 20-%-Fläche und dem schwarzen Brustband, schwarze Shorts, nackte Gliedmaßen mit 20-%-Flächen, neun Haarkegel, der Stirnbandring, eingesetzte Augen, offener Mund, Fäuste, schwarze Schuhe."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm."),
        "omitted": text("Thumbs, watch, ears, brows, glints, stripes, tails and soles.", "Daumen, Uhr, Ohren, Brauen, Glanzpunkte, Streifen, Enden und Sohlen."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, five hair cones, one black eye band, one 20 % plane on the shirt, black shorts and shoes, white limbs.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, fünf Haarkegel, ein schwarzes Augenband, eine 20-%-Fläche am Shirt, Shorts und Schuhe schwarz, weiße Gliedmaßen."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft, the fist one wedge.", "Zwei Schnitte je Loft, die Faust ein Keil."),
        "omitted": text("Nose, mouth, headband, chest band and soles.", "Nase, Mund, Stirnband, Brustband und Sohlen."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under a black cap of three swept cones, white shirt and arms, black shorts, legs and feet.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Kappe aus drei gefegten Kegeln, Shirt und Arme weiß, Shorts, Beine und Füße schwarz."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Twenty-one bodies of two or three sections.", "Einundzwanzig Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, neck and every shadow plane.", "Gesicht, Hals und jede Schattenfläche."),
    },
}
