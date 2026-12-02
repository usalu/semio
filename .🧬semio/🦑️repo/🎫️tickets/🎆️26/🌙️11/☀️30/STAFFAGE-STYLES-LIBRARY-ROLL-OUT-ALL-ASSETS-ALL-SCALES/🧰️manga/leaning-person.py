"""🧱️ Manga leaning person, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a spot-black hoodie with white rim-light planes, white drawstrings and a hood, a screentone beanie with a black cuff over a black fringe, lowered eyes on a black phone, screentone jeans with a black shadow plane and white turn-ups, white sneakers on black soles, and the white wall behind with a few black courses."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the leaning person: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Hoodie, jeans, limbs, hands, phone and wall are boxy bodies bound to their bones, so leaning, the phone call and pushing off the wall are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der lehnenden Person gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Hoodie, Jeans, Gliedmaßen, Hände, Telefon und Wand sind kantige Körper an ihren Knochen, Lehnen, Telefonat und Abstoßen von der Wand sind Projektionen einer Figur.",
)

DENIM = {"50": "tone-dark", "100": "tone-dark", "200": "tone-dark", "500": "black"}
KNIT = {"50": "tone-dark", "100": "tone-dark", "200": "black", "500": "black"}
ARM = {"lift": {"front": 0.2}}
RIM = {"50": (0.1, 0.08), "100": (0.14, 0.1), "200": (0.2, 0.14)}
WY = 0.919
COURSES = {"50": (0.3, 0.9, 1.5), "100": (0.6, 1.2), "200": (), "500": ()}


def trunk(scale):
    """🧥️ The bodies of the trunk as rows."""
    lit = {"region": "hoodie", **({"rim": RIM[scale]} if scale != "500" else {})}
    seat = [(-0.008, 0.822, 0, 0.105, 0.156), (-0.008, 0.92, 0, 0.106, 0.158), (-0.006, 1.0, 0, 0.1, 0.154)]
    hoodie = [(0.004, 0.83, 0, 0.132, 0.176), (0.004, 0.9, 0, 0.136, 0.19), (0.005, 1.15, 0, 0.134, 0.188), (0.005, 1.38, 0, 0.136, 0.193), (0.004, 1.47, 0, 0.126, 0.19), (-0.004, 1.52, 0, 0.085, 0.115)]
    hood = [(-0.105, 1.33, 0, 0.02, 0.07), (-0.106, 1.42, 0, 0.031, 0.118), (-0.1, 1.49, 0, 0.03, 0.11)]
    roll = ("hood-roll", "torso", "black", "y", [(-0.014, 1.47, 0, 0.092, 0.1), (-0.014, 1.528, 0, 0.086, 0.094)], 2.5, "cotton-clothing", {"dz": 0.004})
    neck = ("neck", "neck", "white", "y", [(-0.006, 1.45, 0, 0.058, 0.06), (-0.008, 1.6, 0, 0.054, 0.056)], 2.5, "skin", {})
    jeans = ("seat", "pelvis", DENIM[scale], "y", seat if scale == "50" else [seat[0], seat[2]], 3, "cotton-clothing", {})
    if scale == "50":
        return [jeans, ("hoodie", "torso", "black", "y", hoodie, 4, "cotton-clothing", lit), ("hood", "torso", "black", "y", hood, 3, "cotton-clothing", {}), neck, roll]
    if scale == "100":
        return [jeans, ("hoodie", "torso", "black", "y", [hoodie[0], hoodie[1], hoodie[3], hoodie[4], hoodie[5]], 4, "cotton-clothing", lit), ("hood", "torso", "black", "y", hood, 3, "cotton-clothing", {}), neck, roll]
    if scale == "200":
        return [jeans, ("hoodie", "torso", "black", "y", [hoodie[1], hoodie[4], (-0.006, 1.55, 0, 0.085, 0.1)], 4, "cotton-clothing", lit), ("hood", "torso", "black", "y", [hood[1], hood[2]], 3, "cotton-clothing", {}), neck]
    return [jeans, ("hoodie", "torso", "black", "y", [hoodie[1], hoodie[4], (-0.008, 1.6, 0, 0.07, 0.08)], 4, "cotton-clothing", lit), ("hood", "torso", "black", "y", [hood[1], hood[2]], 3, "cotton-clothing", {})]


def limbs(s, sfx, scale):
    """🦵️ The bodies of one side as rows; `s` is +1 for the left and -1 for the right."""
    z, zf, za = 0.089 * s, 0.09 * s, 0.177 * s
    ink = DENIM[scale]
    far = s > 0
    rich = scale in ("50", "100")
    leg = {"region": f"leg-{sfx}", **({"shade": ("black", 0.3, 0.3), "near": not far, "keep": 0.8, "proud": 0.04, "boxy": 8} if rich else {}), **({"far": "black"} if far and rich else {})}
    arm = {"region": f"arm-{sfx}", **({"rim": (0.2 if scale == "50" else 0.3, 0.2 if scale == "50" else 0.3)} if rich else {})}
    white = "black" if scale == "500" else "white"
    thigh = [(-0.002, 0.968, 0.085 * s, 0.093, 0.081), (-0.003, 0.73, 0.086 * s, 0.084, 0.074), (-0.003, 0.48, z, 0.066, 0.06)]
    shank = [(-0.003, 0.51, z, 0.068, 0.059), (-0.004, 0.3, z, 0.062, 0.056), (-0.002, 0.09, z, 0.052, 0.05)]
    shoe = [(-0.071, 0.05, zf, 0.048, 0.046), (0.0, 0.051, zf, 0.05, 0.054), (0.07, 0.044, zf, 0.044, 0.055), (0.13, 0.03, zf, 0.03, 0.055)]
    toe = [(0.12, 0.03, zf, 0.03, 0.054), (0.185, 0.027, zf, 0.027, 0.048), (0.215, 0.02, zf, 0.02, 0.032)]
    sleeve = [(0.0, 1.49, 0.166 * s, 0.046, 0.05), (0.0, 1.44, 0.176 * s, 0.057, 0.055), (0.0, 1.3, za, 0.056, 0.054), (0.0, 1.09, za, 0.05, 0.048)]
    fore = [(-0.004, 1.15, za, 0.05, 0.046), (-0.005, 1.0, za, 0.048, 0.045), (-0.004, 0.885, za, 0.046, 0.044)]
    palm = [(0.0, 0.88, 0.172 * s, 0.03, 0.02), (0.001, 0.83, 0.171 * s, 0.042, 0.023), (0.001, 0.77, 0.17 * s, 0.04, 0.022)]
    rows = []
    add = lambda id, bone, *rest: rows.append((f"{id}-{sfx}", f"{bone}-{sfx}", *rest))
    add("thigh", "thigh", ink, "y", thigh if scale == "50" else [thigh[0], thigh[2]], 3, "cotton-clothing", leg)
    add("shank", "shank", ink, "y", shank if scale == "50" else [shank[0], shank[2]], 3, "cotton-clothing", leg)
    add("shoe", "foot", white, "x", shoe if scale == "50" else [shoe[0], shoe[1], shoe[3]] if scale == "100" else [(-0.071, 0.052, zf, 0.052, 0.05), (0.13, 0.036, zf, 0.036, 0.055)], 4, "leather-shoe", {"region": f"shoe-{sfx}"})
    add("shoe-toe", "toe", white, "x", toe if scale == "50" else [toe[0], toe[2]] if scale == "100" else [(0.12, 0.036, zf, 0.036, 0.054), (0.217, 0.026, zf, 0.026, 0.036)], 4, "leather-shoe", {"region": f"shoe-{sfx}"})
    add("sleeve", "upper-arm", "black", "y", sleeve if scale == "50" else [sleeve[0], sleeve[1], sleeve[3]] if scale == "100" else [(0.0, 1.48, 0.172 * s, 0.054, 0.056), sleeve[3]], 3, "cotton-clothing", arm)
    add("sleeve-fore", "forearm", "black", "y", fore if scale == "50" else [fore[0], fore[2]], 3, "cotton-clothing", {**arm, **ARM})
    if scale == "50":
        add("turn-up", "shank", "white", "y", [(-0.002, 0.118, z, 0.055, 0.053), (-0.002, 0.086, z, 0.054, 0.052)], 3, "cotton-clothing", {"role": "detail", "dz": 0.002})
        add("sole", "foot", "black", "x", [(-0.06, 0.008, zf, 0.008, 0.055), (0.13, 0.008, zf, 0.008, 0.056)], 6, "leather-shoe", {"role": "detail", "dz": 0.003})
        add("sole-toe", "toe", "black", "x", [(0.12, 0.008, zf, 0.008, 0.056), (0.21, 0.007, zf, 0.007, 0.038)], 6, "leather-shoe", {"role": "detail", "dz": 0.003})
        add("shoe-flash", "foot", "black", "x", [(0.0, 0.07, 0.146 * s, 0.0012, 0.003), (0.04, 0.05, 0.146 * s, 0.009, 0.003), (0.08, 0.034, 0.146 * s, 0.0012, 0.003)], 2, "leather-shoe", {"role": "texture", "dz": 0.004, "on": shoe})
        add("knee-fold", "shank", "white", "z", ribbon([(0.064, 0.5, z - 0.04), (0.068, 0.486, z), (0.064, 0.496, z + 0.04)], 0.004, 0.005), 2, "cotton-clothing", {"role": "texture", "dz": 0.001})
        add("palm", "hand", "white", "y", palm, 4, "skin", ARM)
        add("fingers", "middle-proximal", "white", "y", [(0.001, 0.776, 0.17 * s, 0.036, 0.018), (-0.002, 0.735, 0.168 * s, 0.03, 0.016), (-0.004, 0.716, 0.166 * s, 0.018, 0.01)], 4, "skin", ARM)
        add("thumb", "thumb-proximal", "white", "y", [(0.036, 0.846, 0.162 * s, 0.014, 0.012), (0.048, 0.79, 0.15 * s, 0.011, 0.01)], 3, "skin", ARM)
    elif scale == "100":
        add("hand", "hand", "white", "y", [palm[0], palm[1], (0.0, 0.716, 0.168 * s, 0.03, 0.02)], 4, "skin", ARM)
    else:
        add("hand", "hand", white, "y", [(0.0, 0.88, 0.172 * s, 0.036, 0.026 if scale == "200" else 0.04), (0.0, 0.716, 0.168 * s, 0.036, 0.026 if scale == "200" else 0.038)], 4, "skin", ARM)
    if s < 0:
        add("phone", "hand", "black", "x", [(-0.043, 0.77, -0.1535, 0.036, 0.0045), (0.104, 0.77, -0.1535, 0.036, 0.0045)], 8, "phone-glass", ARM)
        if scale == "50":
            add("phone-glint", "hand", "white", "x", [(0.012, 0.77, -0.148, 0.03, 0.001), (0.04, 0.77, -0.148, 0.03, 0.001)], 8, "phone-glass", {**ARM, "role": "texture", "dz": 0.001})
    return rows


def strokes(scale):
    """🖋️ The drawstrings, pocket and folds as thin bodies on the hoodie."""
    wide = 0.005 if scale == "50" else 0.008
    rows = [(f"string-{sfx}", "torso", "white", "y", ribbon([(0.07, 1.5, 0.036 * s), (0.132, 1.44, 0.04 * s), (0.142, 1.3, 0.036 * s)], 0.004, wide), 2, "cotton-clothing", {"role": "detail", "dz": 0.001}) for sfx, s in SIDES]
    if scale == "50":
        rows.append(("pocket", "torso", "white", "z", ribbon([(0.139, 1.05, -0.125), (0.141, 1.058, 0.0), (0.139, 1.05, 0.125)], 0.003, 0.004), 2, "cotton-clothing", {"role": "texture", "dz": 0.001}))
        rows.append(("hem", "torso", "white", "z", ribbon([(0.134, 0.9, -0.15), (0.139, 0.896, 0.0), (0.134, 0.9, 0.15)], 0.003, 0.003), 2, "cotton-clothing", {"role": "texture", "dz": 0.001}))
        for sfx, s in SIDES:
            rows.append((f"elbow-fold-{sfx}", f"forearm-{sfx}", "white", "z", ribbon([(-0.05, 1.135, 0.177 * s - 0.03), (-0.055, 1.12, 0.177 * s), (-0.05, 1.13, 0.177 * s + 0.03)], 0.004, 0.004), 2, "cotton-clothing", {"role": "texture", "dz": 0.001, **ARM}))
    return rows


def rows_of(scale):
    rows = trunk(scale)
    for sfx, s in SIDES:
        rows += limbs(s, sfx, scale)
    if scale in ("50", "100"):
        rows += strokes(scale)
    return rows


def beanie(scale):
    """🧶️ The beanie as bodies on the head: `(id, swatch, sections, role, paint order)`."""
    dome = [(-0.004, 1.634, 0, 0.106, 0.085), (-0.004, 1.7, 0, 0.105, 0.085), (-0.006, 1.735, 0, 0.08, 0.066), (-0.008, 1.754 if scale == "50" else 1.746, 0, 0.03, 0.026)]
    rows = [("beanie", KNIT[scale], dome if scale in ("50", "100") else [dome[0], dome[1], dome[3]], "body", 1)]
    if scale in ("50", "100"):
        rows.append(("beanie-cuff", "black", [(-0.004, 1.632, 0, 0.108, 0.087), (-0.004, 1.69, 0, 0.108, 0.087)], "detail", 2))
    return rows


ZE, ZF, ZP = 3.09, 3.2, 4.754


def wall2d(a, k, scale):
    a.el("wall-surface", "wall", P([(-0.38, WY), (0, WY), (0, WY + 1.9), (-0.38, WY + 1.9)]), "white", role="ground", z=0.1)
    a.fr("wall-surface", "wall", P([(-0.6, WY), (0.6, WY), (0.6, WY + 1.9), (-0.6, WY + 1.9)]), "white", role="ground", z=0.1)
    a.pl("wall-surface", "wall", P([(-0.38, -0.6), (0, -0.6), (0, 0.6), (-0.38, 0.6)]), "white", role="ground", z=0.1)
    for i, y in enumerate(COURSES[scale]):
        k.flat(a, ("elevation", "front"), f"wall-course-{i + 1}", "wall", "black", "y", [(-0.19, WY + y - 0.004, 0, 0.191, 0.601), (-0.19, WY + y + 0.004, 0, 0.191, 0.601)], 16, role="ground", z=-2.8, pen=0.05)


def head(a, scale):
    if scale == "50":
        a.el("chin-shadow", "neck", P([(-0.01, 1.538), (0.058, 1.516), (0.042, 1.496), (0.0, 1.51)]), "black", role="texture", z=ZE - 0.001)
        a.el("face", "head", G([(0.056, 1.514), (-0.012, 1.536), (-0.066, 1.574, "s"), (-0.094, 1.63, "s"), (-0.07, 1.66), (0.07, 1.66), (0.08, 1.636), (0.079, 1.624), (0.1, 1.59), (0.082, 1.582), (0.086, 1.566), (0.078, 1.559), (0.082, 1.548), (0.076, 1.53, "s")]), "white", z=ZE)
        a.el("mouth", "head", K([(0.056, 1.552), (0.068, 1.55), (0.079, 1.553)], 0.004, peak=0.7), "black", role="texture", z=ZE + 0.001)
        a.el("lash", "head", K([(0.034, 1.61), (0.056, 1.614), (0.076, 1.604)], 0.008, peak=0.45), "black", role="texture", z=ZE + 0.001)
        a.el("iris", "head", E(0.06, 1.6, 0.009, 0.011), "black", role="texture", z=ZE + 0.001)
        a.el("hair-nape", "head", P([(-0.1, 1.64), (-0.106, 1.6), (-0.086, 1.612), (-0.09, 1.578), (-0.066, 1.596), (-0.052, 1.64)]), "black", z=ZE + 0.004)
        a.el("fringe", "head", P([(0.03, 1.64), (0.046, 1.612), (0.058, 1.636), (0.07, 1.616), (0.08, 1.64)]), "black", z=ZE + 0.004)
        a.el("ear", "head", G([(-0.03, 1.626), (-0.014, 1.632, "s"), (-0.006, 1.61, "s"), (-0.016, 1.58), (-0.028, 1.592)]), "white", role="detail", z=ZE + 0.005)
        for sfx, s in SIDES:
            a.fr(f"ear-{sfx}", "head", G([(s * 0.07, 1.626), (s * 0.087, 1.632, "s"), (s * 0.09, 1.606, "s"), (s * 0.072, 1.58)]), "white", role="detail", z=ZF - 0.0005)
        a.fr("face", "head", G([(0, 1.514), (0.042, 1.538), (0.068, 1.59, "s"), (0.074, 1.63), (0.072, 1.66), (-0.072, 1.66), (-0.074, 1.63), (-0.068, 1.59, "s"), (-0.042, 1.538)]), "white", z=ZF)
        for sfx, s in SIDES:
            a.fr(f"lash-{sfx}", "head", K([(s * 0.056, 1.608), (s * 0.035, 1.615), (s * 0.014, 1.608)], 0.008, peak=0.5), "black", role="texture", z=ZF + 0.001)
            a.fr(f"iris-{sfx}", "head", E(s * 0.035, 1.6, 0.011, 0.012), "black", role="texture", z=ZF + 0.001)
            a.fr(f"sideburn-{sfx}", "head", P([(s * 0.074, 1.64), (s * 0.079, 1.598), (s * 0.064, 1.62), (s * 0.06, 1.64)]), "black", z=ZF + 0.004)
        a.fr("nose", "head", P([(0.0, 1.588), (0.009, 1.572), (-0.001, 1.575)]), "black", role="texture", z=ZF + 0.001)
        a.fr("mouth", "head", K([(-0.018, 1.55), (0, 1.547), (0.018, 1.551)], 0.005, peak=0.5), "black", role="texture", z=ZF + 0.001)
        a.fr("fringe", "head", P([(-0.05, 1.64), (-0.04, 1.616), (-0.026, 1.636), (-0.012, 1.612), (0.004, 1.636), (0.018, 1.616), (0.03, 1.636), (0.042, 1.62), (0.05, 1.64)]), "black", z=ZF + 0.004)
    elif scale == "100":
        a.el("face", "head", G([(0.056, 1.514), (-0.012, 1.536), (-0.066, 1.574, "s"), (-0.094, 1.63, "s"), (-0.07, 1.66), (0.07, 1.66), (0.08, 1.63), (0.1, 1.59), (0.082, 1.576), (0.076, 1.53, "s")]), "white", z=ZE)
        a.el("eye", "head", P([(0.034, 1.616), (0.078, 1.612), (0.072, 1.592), (0.05, 1.592)]), "black", role="texture", z=ZE + 0.001)
        a.el("hair-nape", "head", P([(-0.1, 1.64), (-0.108, 1.596), (-0.082, 1.608), (-0.086, 1.574), (-0.052, 1.64)]), "black", z=ZE + 0.004)
        a.el("fringe", "head", P([(0.03, 1.64), (0.054, 1.608), (0.08, 1.64)]), "black", z=ZE + 0.004)
        a.fr("face", "head", G([(0, 1.514), (0.042, 1.538), (0.068, 1.59, "s"), (0.074, 1.63), (0.072, 1.66), (-0.072, 1.66), (-0.074, 1.63), (-0.068, 1.59, "s"), (-0.042, 1.538)]), "white", z=ZF)
        for sfx, s in SIDES:
            a.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.616), (s * 0.012, 1.614), (s * 0.02, 1.592), (s * 0.048, 1.59)]), "black", role="texture", z=ZF + 0.001)
        a.fr("nose", "head", P([(0.0, 1.59), (0.011, 1.57), (-0.002, 1.574)]), "black", role="texture", z=ZF + 0.001)
        a.fr("fringe", "head", P([(-0.05, 1.64), (-0.03, 1.612), (-0.012, 1.636), (0.01, 1.61), (0.03, 1.636), (0.05, 1.64)]), "black", z=ZF + 0.004)
    elif scale == "200":
        a.el("face", "head", P([(0.056, 1.514), (-0.012, 1.536), (-0.08, 1.58), (-0.094, 1.64), (0.078, 1.64), (0.1, 1.59), (0.076, 1.532)]), "white", z=ZE)
        a.el("eye", "head", P([(0.014, 1.622), (0.084, 1.622), (0.09, 1.596), (0.016, 1.594)]), "black", role="texture", z=ZE + 0.001)
        a.el("hair-nape", "head", P([(-0.1, 1.64), (-0.11, 1.586), (-0.06, 1.64)]), "black", z=ZE + 0.004)
        a.fr("face", "head", P([(0, 1.514), (0.046, 1.542), (0.074, 1.61), (0.072, 1.645), (-0.072, 1.645), (-0.074, 1.61), (-0.046, 1.542)]), "white", z=ZF)
        a.fr("eye", "head", P([(-0.072, 1.624), (0.072, 1.624), (0.068, 1.596), (-0.068, 1.596)]), "black", role="texture", z=ZF + 0.001)
    else:
        a.el("face", "head", P([(0.056, 1.518), (-0.04, 1.548), (-0.09, 1.64), (0.08, 1.64), (0.1, 1.59)]), "white", z=ZE)
        a.el("hair-nape", "head", P([(-0.1, 1.645), (-0.116, 1.58), (-0.05, 1.645)]), "black", z=ZE + 0.004)
        a.fr("face", "head", P([(0, 1.518), (0.068, 1.57), (0.074, 1.645), (-0.074, 1.645), (-0.068, 1.57)]), "white", z=ZF)


def rims(scale):
    """☀️ The rim-light planes of the black bodies: `(row, part of the elevation strip, part of the front strip)`."""
    return [(row, *row[7]["rim"]) for row in rows_of(scale) if "rim" in row[7]]


def draw(a, scale):
    k = Kit(a.slug)
    wall2d(a, k, scale)
    lay(a, k, rows_of(scale))
    for (id, bone, _, along, sections, e, _, o), side, front in rims(scale):
        lift = o.get("lift", {}).get("front", 0)
        if not id.endswith("-l"):
            k.flat(a, ("elevation",), id + "-rim", bone, "white", along, strip(sections, (1, -1, 0), side), e, role="texture", region=o["region"], dz=0.001)
        k.flat(a, ("front",), id + "-rim", bone, "white", along, strip(sections, (2, -1, 2), front), e, role="texture", region=o["region"], dz=0.001 + lift)
    head(a, scale)
    for id, swatch, sections, role, order in beanie(scale):
        for view, z in (("elevation", ZE), ("front", ZF), ("plan", ZP)):
            k.flat(a, (view,), id, "head", swatch, "y", sections, 2, role=role, z=z - 3 + 0.006 + order * 0.001)


LIT = {"50": -0.72, "100": -0.74, "200": -0.78}


def model(m, scale):
    k = Kit(m.slug)
    m.box("wall", "wall", "white", (-0.19, WY + 0.95, 0), (0.38, 1.9, 1.2), role="ground", material="masonry")
    for i, y in enumerate(COURSES[scale]):
        m.box(f"wall-course-{i + 1}", "wall", "black", (-0.19, WY + y, 0), (0.386, 0.008, 1.206), role="ground", material="masonry")
    build(m, k, rows_of(scale), scale)
    for (id, bone, _, along, sections, e, material, o), _, _ in rims(scale):
        k.solid(m, id + "-rim", bone, "white", along, corner(sections, LIT[scale], 0.3), 10, material=material, role="texture")
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.04, 1.52, 0, 0.03, 0.03), (0.0, 1.6, 0, 0.096, 0.074), (-0.002, 1.645, 0, 0.094, 0.074)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.05, 1.518, 0, 0.02, 0.016), (0.022, 1.546, 0, 0.056, 0.05), (0.0, 1.6, 0, 0.09, 0.074), (-0.002, 1.655, 0, 0.094, 0.076)], exponent=2.3)
        m.cap("nose", "head", "white", (0.076, 1.596, 0), (0.1, 1.59, 0), 0.011, 0, role="detail")
    if scale in ("50", "100"):
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.078, 1.6, 0.035 * s), (0.006, 0.011, 0.012) if scale == "50" else (0.008, 0.013, 0.021), rot=[("y", -22 * s)], role="detail")
            if scale == "50":
                m.ball(f"ear-{sfx}", "head", "white", (-0.018, 1.606, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
        if scale == "50":
            m.ball("mouth", "head", "black", (0.074, 1.55, 0), (0.005, 0.003, 0.016), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.034, 1.596, 0, 0.056, 0.068), (0.034, 1.624, 0, 0.056, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    m.ball("hair", "head", "black", (-0.03, 1.635, 0), (0.074, 0.04, 0.078))
    if scale != "500":
        spikes(m, "head", "black", (-0.04, 1.63, 0), {"50": [((-0.106, 1.6, 0.02), 0.02), ((-0.09, 1.578, -0.02), 0.02)], "100": [((-0.108, 1.596, 0.0), 0.026), ((-0.086, 1.574, 0.0), 0.022)], "200": [((-0.11, 1.586, 0.0), 0.03)]}[scale])
    if scale in ("50", "100"):
        for i, z in enumerate((-0.036, -0.012, 0.012, 0.036) if scale == "50" else (-0.026, 0.0, 0.026)):
            m.cap(f"fringe-{i + 1}", "head", "black", (0.07, 1.642, z), (0.082, 1.614 + 0.004 * (i % 2), z * 1.1), 0.011 if scale == "50" else 0.015, 0)
    for id, swatch, sections, role, _ in beanie(scale):
        k.solid(m, id, "head", swatch, "y", sections, 2, material="wool-hat", role=role)


DECISIONS = {
    "50": {
        "essence": text(
            "A manga figure leaning on a wall with his phone: a spot-black hoodie whose side towards the upper-left light carries one white rim plane, white drawstrings, pocket and fold strokes, a hood behind the neck, a beanie in 50 % screentone with a black cuff over a black fringe, lowered eyes, jeans in 50 % with a black shadow plane and white turn-ups, white sneakers with a black flash on black soles, white hands, a black phone with a white glint, and the wall as a white slab with three black courses.",
            "Eine Manga-Figur lehnt mit dem Telefon an der Wand: tiefschwarzer Hoodie, dessen dem Licht von links oben zugewandte Seite eine weiße Lichtkante trägt, weiße Kordeln, Taschen- und Faltenstriche, Kapuze im Nacken, Mütze in 50-%-Rasterfolie mit schwarzem Bund über schwarzem Pony, gesenkte Augen, Jeans in 50 % mit schwarzer Schattenfläche und weißen Umschlägen, weiße Sneaker mit schwarzem Blitz auf schwarzen Sohlen, weiße Hände, schwarzes Telefon mit weißem Glanz und die Wand als weiße Scheibe mit drei schwarzen Lagerfugen.",
        ),
        "proportions": text(
            "Stature, shoulder width, joints and limb lengths are the measured ones, as are the phone (15 by 7 cm) and the wall (38 cm, 1.90 m); the beanie sits 12 % larger than the skull, the eye at 45 % of the face height.",
            "Körpergröße, Schulterbreite, Gelenke und Gliedmaßenlängen sind die gemessenen, ebenso Telefon (15 mal 7 cm) und Wand (38 cm, 1,90 m); die Mütze sitzt 12 % größer als der Schädel, das Auge auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Hoodie, jeans, limbs and shoes are boxy tapered bodies, the same in all three views; each hand is a palm with a mitten and a thumb; black on black is separated by white rim planes instead of shadow planes; the wall shows three courses, not its bricks.",
            "Hoodie, Jeans, Gliedmaßen und Schuhe sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; jede Hand ist Handfläche mit Fäustling und Daumen; Schwarz auf Schwarz wird durch weiße Lichtkanten statt Schattenflächen getrennt; die Wand zeigt drei Lagerfugen, nicht ihre Ziegel.",
        ),
        "omitted": text("Single fingers, laces, the knit pattern, brows under the cuff, aglets, single bricks and the plaster layer.", "Einzelne Finger, Schnürsenkel, das Strickmuster, die Brauen unter dem Bund, Kordelenden, einzelne Ziegel und die Putzschicht."),
    },
    "100": {
        "essence": text(
            "The leaning figure in fewer, bolder shapes: black hoodie with one white rim plane and two white strings, 50 % beanie with black cuff, a fringe wedge, a black eye wedge, 50 % jeans with a black plane, white shoes and hands, black phone, white wall with two courses.",
            "Die lehnende Figur in weniger, kräftigeren Formen: schwarzer Hoodie mit einer weißen Lichtkante und zwei weißen Kordeln, Mütze in 50 % mit schwarzem Bund, Ponykeil, schwarzer Augenkeil, Jeans in 50 % mit schwarzer Fläche, weiße Schuhe und Hände, schwarzes Telefon, weiße Wand mit zwei Lagerfugen.",
        ),
        "proportions": text("Measured stature, widths, joints, phone and wall; eye band at 45 % of the face height.", "Gemessene Größe, Breiten, Gelenke, Telefon und Wand; Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; each hand one wedge; shoe and sole are one white wedge.", "Zwei oder drei Schnitte je Körper; jede Hand ein Keil; Schuh und Sohle sind ein weißer Keil."),
        "omitted": text("Thumbs, ears, mouth, turn-ups, soles, pocket, glint and every fold.", "Daumen, Ohren, Mund, Umschläge, Sohlen, Tasche, Glanz und jede Falte."),
    },
    "200": {
        "essence": text(
            "A small bold figure: black beanie with a nape spike, the eyes one black dash across the white face, black hoodie with one white rim plane, 50 % jeans, white shoes and hands, black phone, white wall.",
            "Eine kleine, kräftige Figur: schwarze Mütze mit Nackenstachel, die Augen ein schwarzer Strich quer über das weiße Gesicht, schwarzer Hoodie mit einer weißen Lichtkante, Jeans in 50 %, weiße Schuhe und Hände, schwarzes Telefon, weiße Wand.",
        ),
        "proportions": text("Measured stature, widths, joints and wall.", "Gemessene Größe, Breiten, Gelenke und Wand."),
        "simplified": text("One body per part, each hand one wedge, the phone at its true thickness.", "Ein Körper je Teil, jede Hand ein Keil, das Telefon in wahrer Dicke."),
        "omitted": text("Nose, fringe, cuff, strings, hood roll, courses and every fold.", "Nase, Pony, Bund, Kordeln, Kapuzenrolle, Lagerfugen und jede Falte."),
    },
    "500": {
        "essence": text(
            "The leaning figure as a sign: a black figure with a white face wedge under a black beanie and a nape spike, set against the white wall.",
            "Die lehnende Figur als Zeichen: schwarze Figur mit weißem Gesichtskeil unter schwarzer Mütze und Nackenstachel, vor der weißen Wand.",
        ),
        "proportions": text("Measured stature, widths and wall; the phone at its true thickness, never thickened.", "Gemessene Größe, Breiten und Wand; das Telefon in wahrer Dicke, nie verdickt."),
        "simplified": text("Head, hoodie, hood, seat and per side sleeve, forearm, hand, thigh, shank, foot and toe.", "Kopf, Hoodie, Kapuze, Gesäß und je Seite Ärmel, Unterarm, Hand, Oberschenkel, Unterschenkel, Fuß und Zehen."),
        "omitted": text("Face, neck, every screentone, rim plane and stroke; jeans, shoes and hands turn spot black.", "Gesicht, Hals, jede Rasterfolie, Lichtkante und jeder Strich; Jeans, Schuhe und Hände werden tiefschwarz."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy black hoodie with white rim planes standing proud on the faces turned back and right (towards the light), white string, pocket and fold strokes, a hood pouch and roll, a pointed face with inset lowered eyes, a 50 % beanie dome with a black cuff, fringe and nape cones, 50 % jeans with black shadow planes and white turn-ups, white sneakers on black soles, hands of palm, mitten and thumb, a thin black phone with a white glint, a white wall box with three black courses.",
            "Die Figur der Zeichnung als Körper: kantiger schwarzer Hoodie mit weißen Lichtkanten, die auf den nach hinten und rechts (zum Licht) gewandten Seiten vorstehen, weiße Kordel-, Taschen- und Faltenstriche, Kapuzenbeutel und -rolle, spitzes Gesicht mit eingesetzten gesenkten Augen, Mützenkuppel in 50 % mit schwarzem Bund, Pony- und Nackenkegel, Jeans in 50 % mit schwarzen Schattenflächen und weißen Umschlägen, weiße Sneaker auf schwarzen Sohlen, Hände aus Handfläche, Fäustling und Daumen, dünnes schwarzes Telefon mit weißem Glanz, weißer Wandquader mit drei schwarzen Lagerfugen.",
        ),
        "proportions": text("The measured joints, lengths and widths; beanie, hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Mütze, Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; the wall one box.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die Wand ein Quader."),
        "omitted": text("Single fingers, laces, aglets and single bricks.", "Einzelne Finger, Schnürsenkel, Kordelenden und einzelne Ziegel."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy black hoodie with one white rim plane and two strings, 50 % beanie with black cuff, three fringe cones, inset eyes, 50 % jeans with black planes, white shoes and hand wedges, black phone, white wall with two courses.", "Die 1:100-Zeichnung als Körper: kantiger schwarzer Hoodie mit einer weißen Lichtkante und zwei Kordeln, Mütze in 50 % mit schwarzem Bund, drei Ponykegel, eingesetzte Augen, Jeans in 50 % mit schwarzen Flächen, weiße Schuhe und Handkeile, schwarzes Telefon, weiße Wand mit zwei Lagerfugen."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm except the phone at its true thickness.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm außer dem Telefon in wahrer Dicke."),
        "omitted": text("Thumbs, ears, mouth, turn-ups, soles, pocket and glint.", "Daumen, Ohren, Mund, Umschläge, Sohlen, Tasche und Glanz."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, black beanie with one nape cone, one black eye band, one white rim plane on the hoodie, 50 % jeans, white shoes and hands, black phone, white wall box.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, schwarze Mütze mit einem Nackenkegel, ein schwarzes Augenband, eine weiße Lichtkante am Hoodie, Jeans in 50 %, weiße Schuhe und Hände, schwarzes Telefon, weißer Wandquader."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft, each hand one wedge.", "Zwei Schnitte je Loft, jede Hand ein Keil."),
        "omitted": text("Nose stroke, fringe, cuff, strings, hood roll and courses.", "Nasenstrich, Pony, Bund, Kordeln, Kapuzenrolle und Lagerfugen."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under the black beanie, everything else of the figure spot black, the wall a white box.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Mütze, alles Übrige der Figur tiefschwarz, die Wand ein weißer Quader."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Twenty-two bodies of two or three sections.", "Zweiundzwanzig Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, neck and every rim plane.", "Gesicht, Hals und jede Lichtkante."),
    },
}
