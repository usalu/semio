"""🛍️ Manga shopper with two paper bags, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a side-parted spiky fringe, large calm eyes, a long spot-black coat with white highlight strokes, a white scarf with a fringed tail, 50 % trousers, black shoes, and two crisp white paper bags with a screentone side, a baguette and a leek."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "f-kit.py")).read(), "f-kit.py", "exec"))

SLUG = "person-carrying-shopping-bags"
SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the shopper: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Coat, limbs, hands, shoes, bags and groceries are bodies bound to their bones, written once as the drawing of the three views and as the solid, so every phase of the walk is a projection of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der einkaufenden Person gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Mantel, Gliedmaßen, Hände, Schuhe, Tüten und Einkäufe sind Körper an ihren Knochen, einmal als Zeichnung der drei Ansichten und als Volumen geschrieben, jede Phase des Gangs ist eine Projektion einer Figur.",
)
ZE, ZF, ZP = 3.1, 3.15, 4.84


def trunk(p, scale):
    """🧥️ Coat, scarf and neck."""
    hip = [(-0.006, 0.9, 0, 0.142, 0.2), (-0.004, 1.06, 0, 0.136, 0.19)]
    waist = [(-0.002, 1.0, 0, 0.136, 0.19), (-0.002, 1.13, 0, 0.13, 0.18), (-0.002, 1.262, 0, 0.138, 0.196)]
    chest = [(-0.004, 1.21, 0, 0.14, 0.2), (-0.004, 1.4, 0, 0.146, 0.213), (-0.004, 1.5, 0, 0.136, 0.206), (-0.008, 1.555, 0, 0.1, 0.15)]
    wrap = [(0.0, 1.522, 0, 0.094, 0.093), (0.002, 1.575, 0, 0.1, 0.098), (0.004, 1.628, 0, 0.09, 0.09)]
    tone = {"shade": ("tone-light", 0.3, 0.3, 0.2), "keep": 0.7, "proud": 0.2}
    if scale == "50":
        p.row("coat-hip", "pelvis", "black", "y", hip, 4, "wool-coat", region="coat")
        p.row("coat-waist", "lumbar", "black", "y", waist, 4, "wool-coat", region="coat")
        p.row("coat", "torso", "black", "y", chest, 4, "wool-coat", region="coat")
        p.row("coat-centre", "pelvis", "black", "y", [(0, 0.56, 0, 0.146, 0.05), (0, 0.99, 0, 0.14, 0.06)], 4, "wool-coat", region="coat")
        p.row("neck", "neck", "white", "y", [(0.0, 1.5, 0, 0.06, 0.06), (0.008, 1.66, 0, 0.055, 0.055)], 2.5, "skin")
        p.row("scarf", "neck", "white", "y", wrap, 3, "wool-scarf", **tone)
        p.row("scarf-tail", "torso", "white", "y", [(0.142, 1.36, 0.062, 0.012, 0.04), (0.142, 1.45, 0.056, 0.014, 0.044), (0.126, 1.545, 0.04, 0.02, 0.056)], 4, "wool-scarf", role="detail")
        for i, z in enumerate((0.034, 0.062, 0.09)):
            p.cone(f"scarf-fringe-{i + 1}", "torso", "white", (0.142, 1.368, z), (0.146, 1.318, z), 0.012, "wool-scarf", role="detail")
        p.row("scarf-fold", "neck", "black", "z", ribbon([(0.098, 1.6, -0.05), (0.103, 1.572, 0.0), (0.098, 1.56, 0.05)], 0.004, 0.005), 2, "wool-scarf", role="texture", dz=0.001)
        p.row("coat-glint-1", "torso", "white", "y", ribbon([(0.143, 1.34, -0.07), (0.146, 1.28, -0.085), (0.142, 1.22, -0.075)], 0.004, 0.006), 2, "wool-coat", role="texture", dz=0.001)
        p.row("coat-glint-2", "lumbar", "white", "y", ribbon([(0.136, 1.2, 0.09), (0.132, 1.12, 0.07), (0.136, 1.04, 0.082)], 0.004, 0.005), 2, "wool-coat", role="texture", dz=0.001)
        for i, y in enumerate((1.3, 1.17, 1.04)):
            p.ball(f"coat-button-{i + 1}", "torso" if i == 0 else "lumbar", "white", (0.144 - 0.006 * i, y, -0.014), (0.004, 0.012, 0.012), "wool-coat", role="texture", views=("front",), dz=0.002)
    elif scale == "100":
        p.row("coat-hip", "pelvis", "black", "y", hip, 4, "wool-coat", region="coat")
        p.row("coat-waist", "lumbar", "black", "y", [waist[0], waist[2]], 4, "wool-coat", region="coat")
        p.row("coat", "torso", "black", "y", [chest[0], chest[2], chest[3]], 4, "wool-coat", region="coat")
        p.row("coat-centre", "pelvis", "black", "y", [(0, 0.56, 0, 0.146, 0.05), (0, 0.99, 0, 0.14, 0.06)], 4, "wool-coat", region="coat")
        p.row("neck", "neck", "white", "y", [(0.0, 1.5, 0, 0.06, 0.06), (0.008, 1.66, 0, 0.055, 0.055)], 2.5, "skin")
        p.row("scarf", "neck", "white", "y", [wrap[0], wrap[2]], 3, "wool-scarf", **tone)
        p.row("scarf-tail", "torso", "white", "y", [(0.142, 1.33, 0.062, 0.014, 0.044), (0.126, 1.545, 0.04, 0.02, 0.056)], 4, "wool-scarf", role="detail")
        p.row("coat-glint-1", "torso", "white", "y", ribbon([(0.143, 1.34, -0.07), (0.146, 1.28, -0.085), (0.142, 1.22, -0.075)], 0.006, 0.01), 2, "wool-coat", role="texture", dz=0.001)
    elif scale == "200":
        p.row("coat-hip", "pelvis", "black", "y", hip, 4, "wool-coat", region="coat")
        p.row("coat", "torso", "black", "y", [waist[0], chest[1], (-0.008, 1.555, 0, 0.1, 0.15)], 4, "wool-coat", region="coat")
        p.row("coat-centre", "pelvis", "black", "y", [(0, 0.56, 0, 0.146, 0.05), (0, 0.99, 0, 0.14, 0.06)], 4, "wool-coat", region="coat")
        p.row("scarf", "neck", "white", "y", [(0.0, 1.5, 0, 0.1, 0.1), (0.004, 1.63, 0, 0.094, 0.094)], 3, "wool-scarf")
    else:
        p.row("coat-hip", "pelvis", "black", "y", [(-0.006, 0.56, 0, 0.146, 0.06), (-0.004, 1.06, 0, 0.14, 0.196)], 4, "wool-coat", region="coat")
        p.row("coat", "torso", "black", "y", [waist[0], chest[1], (-0.008, 1.555, 0, 0.1, 0.15)], 4, "wool-coat", region="coat")
        p.row("scarf", "neck", "white", "y", [(0.0, 1.49, 0, 0.104, 0.104), (0.004, 1.63, 0, 0.098, 0.098)], 3, "wool-scarf")


def side(p, scale, sfx, s):
    """🦵️ The limbs of one side; `s` is +1 for the left and -1 for the right."""
    zl, zf, za, zh = 0.092 * s, 0.0895 * s, 0.19 * s, 0.221 * s
    leg, arm = {"lift": {"front": 0.02}}, {"region": f"arm-{sfx}"}
    skirt = [(0.0, 0.556, 0.1 * s, 0.15, 0.112), (0.0, 0.78, 0.1 * s, 0.146, 0.108), (-0.003, 0.995, 0.097 * s, 0.14, 0.1)]
    thigh = [(-0.005, 0.96, 0.0975 * s, 0.1, 0.09), (-0.003, 0.485, zl, 0.07, 0.066)]
    shank = [(-0.002, 0.563, 0.091 * s, 0.074, 0.066), (-0.006, 0.4, 0.09 * s, 0.07, 0.062), (-0.002, 0.2, 0.09 * s, 0.056, 0.052), (0.0, 0.085, 0.09 * s, 0.05, 0.048)]
    shoe = [(-0.06, 0.04, zf, 0.04, 0.045), (0.02, 0.048, zf, 0.048, 0.052), (0.1, 0.036, zf, 0.036, 0.053), (0.172, 0.028, zf, 0.028, 0.052)]
    toe = [(0.165, 0.028, zf, 0.028, 0.052), (0.21, 0.024, zf, 0.024, 0.046), (0.236, 0.016, zf, 0.016, 0.03)]
    sleeve = [(0.002, 1.481, 0.186 * s, 0.06, 0.062), (0.002, 1.4, 0.188 * s, 0.068, 0.068), (0.002, 1.076, za, 0.056, 0.054)]
    fore = [(0.0, 1.16, 0.2 * s, 0.058, 0.056), (-0.002, 1.0, 0.206 * s, 0.056, 0.054), (-0.003, 0.875, 0.21 * s, 0.046, 0.044)]
    cloth = "black" if scale == "500" else "tone-dark"
    add = lambda id, bone, *rest, **o: p.row(f"{id}-{sfx}", f"{bone}-{sfx}", *rest, **o)
    if scale == "50":
        add("thigh", "thigh", cloth, "y", thigh, 3, "wool-trouser", **leg)
        add("coat-skirt", "thigh", "black", "y", skirt, 4, "wool-coat", region="coat", dz=0.002, **leg)
        add("coat-hem-glint", "thigh", "white", "y", ribbon([(0.152, 0.74, 0.07 * s), (0.154, 0.66, 0.1 * s), (0.152, 0.57, 0.085 * s)], 0.004, 0.006), 2, "wool-coat", role="texture", dz=0.003, **leg)
        add("shank", "shank", cloth, "y", shank, 3, "wool-trouser", region=f"leg-{sfx}", shade=("black", 0.24, 0.24), keep=0.8, proud=0.04, near=s < 0, **leg)
        add("shoe", "foot", "black", "x", shoe, 4, "leather-shoe", **leg)
        add("shoe-toe", "toe", "black", "x", toe, 4, "leather-shoe", **leg)
        add("sole", "foot", "white", "x", [(-0.05, 0.007, zf, 0.007, 0.05), (0.172, 0.007, zf, 0.007, 0.054)], 6, "leather-shoe", role="detail", dz=0.003, **leg)
        add("sole-toe", "toe", "white", "x", [(0.165, 0.007, zf, 0.007, 0.054), (0.228, 0.006, zf, 0.006, 0.034)], 6, "leather-shoe", role="detail", dz=0.003, **leg)
        add("shoe-glint", "foot", "white", "x", [(0.05, 0.07, 0.143 * s, 0.0012, 0.003), (0.09, 0.052, 0.144 * s, 0.008, 0.003), (0.135, 0.04, 0.144 * s, 0.0012, 0.003)], 2, "leather-shoe", role="texture", dz=0.004, on=shoe, **leg)
        add("sleeve", "arm", "black", "y", sleeve, 3, "wool-coat", **arm)
        add("forearm", "forearm", "black", "y", fore, 3, "wool-coat", **arm)
        add("sleeve-glint", "arm", "white", "y", ribbon([(0.0, 1.4, 0.258 * s), (0.01, 1.28, 0.25 * s), (0.0, 1.16, 0.246 * s)], 0.006, 0.004), 2, "wool-coat", role="texture", dz=0.002, on=sleeve)
        add("cuff", "forearm", "white", "y", [(-0.003, 0.9, 0.214 * s, 0.038, 0.034), (-0.003, 0.857, 0.218 * s, 0.035, 0.03)], 3, "cotton-shirt", role="detail", dz=0.002)
        add("hand", "hand", "white", "y", [(0.0, 0.863, zh, 0.03, 0.022), (0.0, 0.82, zh, 0.043, 0.024), (0.0, 0.77, 0.219 * s, 0.04, 0.024)], 4, "skin")
        add("fingers", "middle-proximal", "white", "y", [(0.004, 0.806, 0.198 * s, 0.04, 0.03), (0.004, 0.752, 0.192 * s, 0.036, 0.028)], 4, "skin")
        p.cone(f"thumb-{sfx}", f"thumb-proximal-{sfx}", "white", (0.036, 0.832, 0.204 * s), (0.044, 0.766, 0.182 * s), 0.012, "skin")
    elif scale == "100":
        add("thigh", "thigh", cloth, "y", thigh, 3, "wool-trouser", **leg)
        add("coat-skirt", "thigh", "black", "y", [skirt[0], skirt[2]], 4, "wool-coat", region="coat", dz=0.002, **leg)
        add("shank", "shank", cloth, "y", [shank[0], shank[1], shank[3]], 3, "wool-trouser", **leg)
        add("shoe", "foot", "black", "x", [shoe[0], shoe[1], shoe[3]], 4, "leather-shoe", **leg)
        add("shoe-toe", "toe", "black", "x", [toe[0], toe[2]], 4, "leather-shoe", **leg)
        add("sole", "foot", "white", "x", [(-0.05, 0.009, zf, 0.009, 0.05), (0.172, 0.009, zf, 0.009, 0.054)], 6, "leather-shoe", role="detail", dz=0.003, **leg)
        add("sleeve", "arm", "black", "y", sleeve, 3, "wool-coat", **arm)
        add("forearm", "forearm", "black", "y", [fore[0], fore[2]], 3, "wool-coat", **arm)
        add("hand", "hand", "white", "y", [(-0.003, 0.9, 0.214 * s, 0.038, 0.032), (0.0, 0.82, zh, 0.044, 0.028), (0.0, 0.77, 0.219 * s, 0.04, 0.026)], 4, "skin")
        add("fingers", "middle-proximal", "white", "y", [(0.004, 0.806, 0.198 * s, 0.04, 0.03), (0.004, 0.752, 0.192 * s, 0.036, 0.028)], 4, "skin")
    else:
        fat = scale == "500"
        add("coat-skirt", "thigh", "black", "y", [skirt[0], skirt[2]], 4, "wool-coat", region="coat", dz=0.002, **leg)
        add("shank", "shank", cloth, "y", [(-0.002, 0.563, 0.091 * s, 0.076, 0.07), (0.0, 0.085, 0.09 * s, 0.054 if fat else 0.05, 0.054 if fat else 0.05)], 3, "wool-trouser", **leg)
        add("shoe", "foot", "black", "x", [(-0.06, 0.046, zf, 0.046, 0.05), (0.172, 0.034, zf, 0.034, 0.054)], 4, "leather-shoe", **leg)
        add("shoe-toe", "toe", "black", "x", [(0.165, 0.034, zf, 0.034, 0.054), (0.236, 0.024, zf, 0.024, 0.036)], 4, "leather-shoe", **leg)
        add("sleeve", "arm", "black", "y", [sleeve[0], sleeve[2]], 3, "wool-coat", **arm)
        add("forearm", "forearm", "black", "y", [fore[0], fore[2]], 3, "wool-coat", **arm)
        add("hand", "hand", "white", "y", [(-0.003, 0.9, 0.214 * s, 0.042, 0.036 if fat else 0.032), (0.0, 0.752, 0.21 * s, 0.044, 0.04 if fat else 0.032)], 4, "skin")


def bag(p, scale, sfx, s):
    """🛍️ One paper bag with its handles and what sticks out of it."""
    b, zb = f"bag-{sfx}", 0.197 * s
    body = [(0.0, 0.327, zb, 0.154, 0.084), (0.0, 0.5, zb, 0.16, 0.09), (0.0, 0.642, zb, 0.16, 0.09)]
    tone = {"shade": ("tone-light", 0.26, 0.3, 0.2), "keep": 0.82, "proud": 0.04, "boxy": 12}
    if scale == "50":
        p.row(b, b, "white", "y", body, 10, "kraft-paper", **tone)
        p.row(f"{b}-rim", b, "black", "y", [(0.0, 0.624, zb, 0.162, 0.092), (0.0, 0.642, zb, 0.162, 0.092)], 10, "kraft-paper", role="detail", dz=0.002, views=("elevation", "front"))
        p.ball(f"{b}-mark", b, "black", (0.0, 0.47, 0.288 * s), (0.05, 0.05, 0.004), "kraft-paper", role="texture", dz=0.003, views=("elevation",))
        p.ball(f"{b}-mark-glint", b, "white", (-0.014, 0.488, 0.292 * s), (0.016, 0.012, 0.003), "kraft-paper", role="texture", dz=0.004, views=("elevation",))
        p.row(f"{b}-crease", b, "black", "y", ribbon([(0.161, 0.6, zb + 0.05), (0.163, 0.47, zb + 0.02), (0.161, 0.35, zb + 0.04)], 0.004, 0.005), 2, "kraft-paper", role="texture", dz=0.001)
        for i, zh in enumerate((0.167 * s, 0.2265 * s)):
            p.cone(f"{b}-handle-{i + 1}-back", b, "black", (-0.058, 0.64, zh), (0.0, 0.781, zh), 0.005, "paper-twist", r1=0.005)
            p.cone(f"{b}-handle-{i + 1}-front", b, "black", (0.058, 0.64, zh), (0.0, 0.781, zh), 0.005, "paper-twist", r1=0.005)
    elif scale == "100":
        p.row(b, b, "white", "y", [body[0], body[2]], 10, "kraft-paper", **tone)
        p.row(f"{b}-rim", b, "black", "y", [(0.0, 0.616, zb, 0.162, 0.092), (0.0, 0.642, zb, 0.162, 0.092)], 10, "kraft-paper", role="detail", dz=0.002, views=("elevation", "front"))
        p.cone(f"{b}-handle-back", b, "black", (-0.058, 0.64, zb), (0.0, 0.781, zb), 0.008, "paper-twist", r1=0.008)
        p.cone(f"{b}-handle-front", b, "black", (0.058, 0.64, zb), (0.0, 0.781, zb), 0.008, "paper-twist", r1=0.008)
    elif scale == "200":
        p.row(b, b, "white", "y", [body[0], body[2]], 10, "kraft-paper", shade=("tone-light", 0.34, 0.4), keep=0.8, proud=0.06, boxy=12)
        p.cone(f"{b}-handle-back", b, "black", (-0.058, 0.64, zb), (0.0, 0.781, zb), 0.012, "paper-twist", r1=0.012)
        p.cone(f"{b}-handle-front", b, "black", (0.058, 0.64, zb), (0.0, 0.781, zb), 0.012, "paper-twist", r1=0.012)
    else:
        p.row(b, b, "white", "y", [(0.0, 0.327, zb, 0.158, 0.09), (0.0, 0.642, zb, 0.16, 0.09)], 10, "kraft-paper")
        p.row(f"{b}-neck", b, "black", "y", [(0.0, 0.642, zb, 0.07, 0.04), (0.0, 0.775, zb, 0.02, 0.02)], 3, "paper-twist")
    if s > 0 and scale != "500":
        loaf = [(0.1, 0.6, zb, 0.03, 0.03), (0.108, 0.7, zb, 0.031, 0.031), (0.113, 0.744, zb, 0.012, 0.012)]
        p.row("baguette", b, "black" if scale == "200" else "white", "y", loaf if scale == "50" else [loaf[0], loaf[2]], 2.5, "bread-crust")
        if scale == "50":
            for i, y in enumerate((0.668, 0.706)):
                p.row(f"baguette-slash-{i + 1}", b, "black", "z", ribbon([(0.134, y + 0.012, zb - 0.02), (0.138, y, zb), (0.134, y - 0.012, zb + 0.02)], 0.004, 0.005), 2, "bread-crust", role="texture", dz=0.001, on=loaf)
    if s < 0 and scale != "500":
        if scale in ("50", "100"):
            p.row("leek", b, "white", "y", [(-0.1, 0.6, -0.187, 0.018, 0.018), (-0.1, 0.69, -0.187, 0.018, 0.018)], 2.5, "leek")
        tips = {"50": [(-0.14, 0.762, -0.2), (-0.1, 0.766, -0.166), (-0.07, 0.752, -0.204)], "100": [(-0.136, 0.762, -0.2), (-0.076, 0.756, -0.18)], "200": [(-0.11, 0.762, -0.187)]}[scale]
        for i, tip in enumerate(tips):
            p.cone(f"leek-leaf-{i + 1}", b, "black", (-0.1, 0.64 if scale == "200" else 0.68, -0.187), tip, 0.03 if scale == "200" else 0.016, "leek")


def head(p, scale):
    """👤️ The head: flat hand-drawn shapes per view and the matching solid."""
    f = [(0, 1.564), (0.044, 1.592), (0.07, 1.65, "s"), (0.074, 1.71, "s"), (0.06, 1.782, "s"), (0, 1.798, "s"), (-0.06, 1.782, "s"), (-0.074, 1.71, "s"), (-0.07, 1.65, "s"), (-0.044, 1.592)]
    top = [(0.02, -0.072), (0.085, -0.045, "s"), (0.106, -0.012), (0.139, 0), (0.106, 0.012), (0.085, 0.045, "s"), (0.02, 0.072)]
    if scale == "50":
        p.el("chin-shadow", "neck", P([(0.02, 1.594), (0.086, 1.57), (0.07, 1.548), (0.024, 1.566)]), "black", role="texture", z=ZE - 0.001)
        p.el("face", "head", G([(0.086, 1.566), (0.02, 1.588), (-0.04, 1.63, "s"), (-0.07, 1.7, "s"), (-0.05, 1.78, "s"), (0.03, 1.798, "s"), (0.095, 1.765, "s"), (0.108, 1.722), (0.106, 1.706), (0.139, 1.664), (0.114, 1.654), (0.118, 1.636), (0.11, 1.628), (0.114, 1.616), (0.106, 1.59, "s")]), "white", z=ZE)
        p.el("mouth", "head", K([(0.09, 1.622), (0.103, 1.626), (0.113, 1.627)], 0.005, peak=0.5), "black", role="texture", z=ZE + 0.001)
        p.el("lash", "head", K([(0.056, 1.692), (0.082, 1.703), (0.104, 1.693)], 0.009, peak=0.45), "black", role="texture", z=ZE + 0.001)
        p.el("iris", "head", E(0.087, 1.682, 0.01, 0.015), "black", role="texture", z=ZE + 0.001)
        p.el("eye-glint", "head", E(0.084, 1.688, 0.004, 0.0045), "white", role="texture", z=ZE + 0.002)
        p.el("brow", "head", K([(0.062, 1.718), (0.086, 1.724), (0.106, 1.716)], 0.006, peak=0.4), "black", role="texture", z=ZE + 0.001)
        p.el("ear", "head", G([(-0.012, 1.71), (0.004, 1.716, "s"), (0.012, 1.694, "s"), (0.002, 1.664), (-0.01, 1.676)]), "white", role="detail", z=ZE + 0.003)
        p.el("hair", "head", P([(0.104, 1.745), (0.124, 1.768), (0.098, 1.782), (0.11, 1.812), (0.07, 1.806), (0.058, 1.834), (0.026, 1.812), (-0.006, 1.834), (-0.03, 1.806), (-0.066, 1.812), (-0.07, 1.776), (-0.1, 1.76), (-0.078, 1.735), (-0.098, 1.7), (-0.07, 1.692), (-0.08, 1.652), (-0.05, 1.664), (-0.046, 1.62), (-0.02, 1.66), (-0.012, 1.72), (0.016, 1.735), (0.03, 1.7), (0.046, 1.742), (0.066, 1.722), (0.084, 1.75)]), "black", z=ZE + 0.004)
        p.el("hair-glint", "head", K([(-0.04, 1.79), (0.01, 1.8), (0.06, 1.786)], 0.007, peak=0.5), "white", role="texture", z=ZE + 0.005)
        for sfx, s in SIDES:
            p.fr(f"ear-{sfx}", "head", G([(s * 0.07, 1.706), (s * 0.087, 1.714, "s"), (s * 0.09, 1.688, "s"), (s * 0.072, 1.662)]), "white", role="detail", z=ZF - 0.0005)
        p.fr("face", "head", G(f), "white", z=ZF)
        for sfx, s in SIDES:
            p.fr(f"lash-{sfx}", "head", K([(s * 0.058, 1.692), (s * 0.036, 1.703), (s * 0.014, 1.694)], 0.009, peak=0.5), "black", role="texture", z=ZF + 0.001)
            p.fr(f"iris-{sfx}", "head", E(s * 0.036, 1.682, 0.012, 0.016), "black", role="texture", z=ZF + 0.001)
            p.fr(f"eye-glint-{sfx}", "head", E(s * 0.036 - 0.004, 1.689, 0.0045, 0.005), "white", role="texture", z=ZF + 0.002)
            p.fr(f"brow-{sfx}", "head", K([(s * 0.06, 1.716), (s * 0.038, 1.724), (s * 0.014, 1.718)], 0.006, peak=0.5), "black", role="texture", z=ZF + 0.001)
        p.fr("nose", "head", P([(0.0, 1.662), (0.009, 1.644), (-0.001, 1.647)]), "black", role="texture", z=ZF + 0.001)
        p.fr("mouth", "head", K([(-0.016, 1.622), (0.0, 1.618), (0.016, 1.622)], 0.005, peak=0.5), "black", role="texture", z=ZF + 0.001)
        p.fr("hair", "head", P([(-0.08, 1.68), (-0.076, 1.735), (-0.1, 1.764), (-0.078, 1.78), (-0.086, 1.812), (-0.048, 1.806), (-0.03, 1.834), (0.0, 1.812), (0.03, 1.832), (0.052, 1.806), (0.086, 1.81), (0.078, 1.778), (0.1, 1.762), (0.076, 1.735), (0.08, 1.68), (0.066, 1.72), (0.054, 1.752), (0.036, 1.715), (0.02, 1.75), (0.0, 1.7), (-0.02, 1.748), (-0.04, 1.72), (-0.062, 1.745)]), "black", z=ZF + 0.004)
        p.fr("hair-glint", "head", K([(-0.05, 1.786), (0.0, 1.796), (0.05, 1.786)], 0.007, peak=0.5), "white", role="texture", z=ZF + 0.005)
        p.pl("face", "head", G(top), "white", z=ZP)
        p.pl("hair", "head", P([(0.084, 0.0), (0.124, -0.02), (0.09, -0.036), (0.1, -0.062), (0.06, -0.064), (0.05, -0.092), (0.014, -0.08), (-0.01, -0.1), (-0.036, -0.078), (-0.07, -0.072), (-0.066, -0.04), (-0.1, -0.02), (-0.076, 0.0), (-0.1, 0.02), (-0.066, 0.04), (-0.07, 0.072), (-0.036, 0.078), (-0.01, 0.1), (0.014, 0.08), (0.05, 0.092), (0.06, 0.064), (0.1, 0.062), (0.09, 0.036), (0.124, 0.02)]), "black", z=ZP + 0.004)
        p.pl("hair-glint", "head", K([(0.03, -0.05), (0.05, 0.0), (0.03, 0.05)], 0.008, peak=0.5), "white", role="texture", z=ZP + 0.005)
    elif scale == "100":
        p.el("face", "head", G([(0.086, 1.566), (0.02, 1.588), (-0.04, 1.63, "s"), (-0.07, 1.7, "s"), (-0.05, 1.78, "s"), (0.03, 1.798, "s"), (0.095, 1.765, "s"), (0.108, 1.714), (0.139, 1.664), (0.114, 1.65), (0.106, 1.59, "s")]), "white", z=ZE)
        p.el("eye", "head", P([(0.06, 1.698), (0.104, 1.694), (0.098, 1.666), (0.078, 1.666)]), "black", role="texture", z=ZE + 0.001)
        p.el("hair", "head", P([(0.104, 1.745), (0.124, 1.768), (0.1, 1.79), (0.09, 1.826), (0.05, 1.808), (0.014, 1.834), (-0.024, 1.806), (-0.066, 1.812), (-0.07, 1.772), (-0.1, 1.756), (-0.076, 1.728), (-0.094, 1.684), (-0.062, 1.69), (-0.05, 1.63), (-0.012, 1.72), (0.03, 1.7), (0.046, 1.742), (0.08, 1.73)]), "black", z=ZE + 0.004)
        p.el("hair-glint", "head", K([(-0.04, 1.788), (0.01, 1.8), (0.06, 1.784)], 0.012, peak=0.5), "white", role="texture", z=ZE + 0.005)
        p.fr("face", "head", G(f), "white", z=ZF)
        for sfx, s in SIDES:
            p.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.698), (s * 0.014, 1.696), (s * 0.022, 1.666), (s * 0.05, 1.664)]), "black", role="texture", z=ZF + 0.001)
        p.fr("nose", "head", P([(0.0, 1.66), (0.011, 1.64), (-0.002, 1.644)]), "black", role="texture", z=ZF + 0.001)
        p.fr("hair", "head", P([(-0.08, 1.68), (-0.076, 1.735), (-0.1, 1.764), (-0.082, 1.812), (-0.03, 1.806), (0.0, 1.834), (0.04, 1.806), (0.086, 1.81), (0.078, 1.778), (0.1, 1.762), (0.076, 1.735), (0.08, 1.68), (0.058, 1.75), (0.03, 1.712), (0.0, 1.752), (-0.036, 1.716), (-0.062, 1.745)]), "black", z=ZF + 0.004)
        p.fr("hair-glint", "head", K([(-0.05, 1.784), (0.0, 1.796), (0.05, 1.784)], 0.012, peak=0.5), "white", role="texture", z=ZF + 0.005)
        p.pl("face", "head", G(top), "white", z=ZP)
        p.pl("hair", "head", P([(0.084, 0.0), (0.124, -0.024), (0.09, -0.05), (0.05, -0.092), (0.0, -0.084), (-0.036, -0.094), (-0.07, -0.06), (-0.1, -0.026), (-0.08, 0.0), (-0.1, 0.026), (-0.07, 0.06), (-0.036, 0.094), (0.0, 0.084), (0.05, 0.092), (0.09, 0.05), (0.124, 0.024)]), "black", z=ZP + 0.004)
    elif scale == "200":
        p.el("face", "head", P([(0.086, 1.566), (0.02, 1.588), (-0.05, 1.64), (-0.066, 1.73), (-0.03, 1.79), (0.08, 1.786), (0.108, 1.722), (0.139, 1.664), (0.106, 1.59)]), "white", z=ZE)
        p.el("eye", "head", P([(0.04, 1.7), (0.114, 1.7), (0.118, 1.672), (0.042, 1.67)]), "black", role="texture", z=ZE + 0.001)
        p.el("hair", "head", P([(0.104, 1.736), (0.124, 1.79), (0.06, 1.8), (0.02, 1.834), (-0.02, 1.8), (-0.07, 1.806), (-0.1, 1.756), (-0.07, 1.72), (-0.086, 1.664), (-0.046, 1.68), (-0.012, 1.728), (0.046, 1.722)]), "black", z=ZE + 0.004)
        p.fr("face", "head", P([(0, 1.564), (0.048, 1.596), (0.074, 1.68), (0.07, 1.766), (0.0, 1.798), (-0.07, 1.766), (-0.074, 1.68), (-0.048, 1.596)]), "white", z=ZF)
        p.fr("eye", "head", P([(-0.072, 1.7), (0.072, 1.7), (0.068, 1.67), (-0.068, 1.67)]), "black", role="texture", z=ZF + 0.001)
        p.fr("hair", "head", P([(-0.08, 1.68), (-0.1, 1.764), (-0.06, 1.834), (-0.02, 1.806), (0.03, 1.832), (0.1, 1.768), (0.08, 1.68), (0.066, 1.74), (0.0, 1.722), (-0.066, 1.74)]), "black", z=ZF + 0.004)
        p.pl("face", "head", P([(0.02, -0.072), (0.1, -0.04), (0.139, 0), (0.1, 0.04), (0.02, 0.072)]), "white", z=ZP)
        p.pl("hair", "head", P([(0.084, 0.0), (0.124, -0.03), (0.05, -0.094), (-0.04, -0.09), (-0.1, 0.0), (-0.04, 0.09), (0.05, 0.094), (0.124, 0.03)]), "black", z=ZP + 0.004)
    else:
        p.el("face", "head", P([(0.086, 1.57), (-0.02, 1.6), (-0.06, 1.7), (0.02, 1.786), (0.108, 1.726), (0.139, 1.664)]), "white", z=ZE)
        p.el("hair", "head", P([(0.108, 1.726), (0.124, 1.8), (0.05, 1.79), (0.006, 1.834), (-0.05, 1.8), (-0.1, 1.74), (-0.07, 1.64), (-0.03, 1.716)]), "black", z=ZE + 0.004)
        p.fr("face", "head", P([(0, 1.568), (0.068, 1.63), (0.074, 1.736), (-0.074, 1.736), (-0.068, 1.63)]), "white", z=ZF)
        p.fr("hair", "head", P([(-0.086, 1.68), (-0.098, 1.776), (-0.05, 1.834), (0.0, 1.8), (0.05, 1.834), (0.098, 1.776), (0.086, 1.68), (0.06, 1.736), (-0.06, 1.736)]), "black", z=ZF + 0.004)
        p.pl("face", "head", P([(0.03, -0.07), (0.139, 0), (0.03, 0.07)]), "white", z=ZP)
        p.pl("hair", "head", P([(0.09, 0.0), (0.08, -0.088), (-0.04, -0.09), (-0.1, 0.0), (-0.04, 0.09), (0.08, 0.088)]), "black", z=ZP + 0.004)
    m = p.m
    if not m:
        return
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.07, 1.57, 0, 0.03, 0.03), (0.03, 1.66, 0, 0.1, 0.074), (0.014, 1.77, 0, 0.07, 0.06)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.07, 1.566, 0, 0.02, 0.016), (0.044, 1.6, 0, 0.056, 0.05), (0.02, 1.66, 0, 0.088, 0.072), (0.016, 1.72, 0, 0.09, 0.074), (0.012, 1.782, 0, 0.068, 0.058), (0.01, 1.798, 0, 0.03, 0.03)], exponent=2.3)
    if scale in ("50", "100"):
        m.cap("nose", "head", "white", (0.1, 1.672, 0), (0.139, 1.664, 0), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.098, 1.682, 0.036 * s), (0.007, 0.015, 0.012) if scale == "50" else (0.009, 0.016, 0.02), rot=[("y", -22 * s)], role="detail")
            if scale == "50":
                m.ball(f"eye-glint-{sfx}", "head", "white", (0.104, 1.689, 0.036 * s - 0.004), (0.0035, 0.0045, 0.004), role="texture")
                m.cap(f"brow-{sfx}", "head", "black", (0.108, 1.72, 0.014 * s), (0.094, 1.718, 0.06 * s), 0.004, 0.001, role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (0.0, 1.69, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
    if scale == "50":
        m.ball("chin-shadow", "neck", "black", (0.046, 1.57, 0), (0.034, 0.014, 0.034), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.064, 1.67, 0, 0.05, 0.068), (0.064, 1.7, 0, 0.05, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    if scale == "500":
        m.ball("hair", "head", "black", (0.0, 1.752, 0), (0.09, 0.066, 0.086))
    else:
        m.ball("hair", "head", "black", (0.006, 1.756, 0), (0.088, 0.058, 0.082))
        m.ball("hair-nape", "head", "black", (-0.034, 1.69, 0), (0.046, 0.056, 0.072))
    spikes(m, "head", "black", (0.0, 1.745, 0), {
        "50": [((0.124, 1.768, 0.02), 0.02), ((0.124, 1.768, -0.02), 0.02), ((0.11, 1.812, 0.0), 0.024), ((0.058, 1.834, 0.03), 0.03), ((-0.006, 1.834, -0.03), 0.03), ((-0.066, 1.812, 0.02), 0.03), ((-0.1, 1.76, 0.0), 0.03), ((-0.098, 1.7, 0.03), 0.026), ((-0.098, 1.7, -0.03), 0.026), ((-0.08, 1.652, 0.0), 0.024),
               ((0.03, 1.81, 0.086), 0.028), ((0.03, 1.812, -0.086), 0.028), ((0.0, 1.764, 0.1), 0.028), ((0.0, 1.762, -0.1), 0.028), ((-0.05, 1.79, 0.07), 0.03), ((-0.05, 1.79, -0.07), 0.03), ((0.07, 1.8, 0.06), 0.024), ((0.07, 1.8, -0.06), 0.024)],
        "100": [((0.124, 1.768, 0.0), 0.03), ((0.09, 1.826, 0.03), 0.04), ((0.014, 1.834, -0.03), 0.044), ((-0.066, 1.812, 0.02), 0.044), ((-0.1, 1.756, 0.0), 0.04), ((-0.094, 1.684, 0.0), 0.036), ((0.0, 1.764, 0.1), 0.036), ((0.0, 1.764, -0.1), 0.036)],
        "200": [((0.124, 1.79, 0.0), 0.046), ((0.02, 1.834, 0.05), 0.05), ((-0.02, 1.828, -0.06), 0.05), ((-0.1, 1.756, 0.0), 0.05), ((-0.086, 1.664, 0.0), 0.04)],
        "500": [((0.124, 1.8, 0.0), 0.04), ((0.006, 1.834, 0.0), 0.044), ((-0.1, 1.74, 0.0), 0.04)],
    }[scale])


def figure(p, scale):
    trunk(p, scale)
    for sfx, s in SIDES:
        side(p, scale, sfx, s)
        bag(p, scale, sfx, s)
    head(p, scale)


draw, model = sheet(SLUG, figure)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga shopper on the way home: a side-parted fringe of spot-black spikes with one white highlight, large calm eyes, a long spot-black coat that carries only white highlight strokes and three white buttons, a white scarf with a 20 % shadow plane and a fringed tail, 50 % trousers with a black shadow plane, black shoes on white soles, and in each fist a crisp white paper bag with a 20 % side, a black rim, a black round mark and twisted handles drawn as an inverted V; a baguette with two slashes stands in the left bag, a leek with three black leaves in the right.",
            "Eine Manga-Figur auf dem Heimweg vom Einkauf: seitlich gescheitelter Pony aus schwarzen Stacheln mit einem weißen Glanzlicht, große ruhige Augen, langer tiefschwarzer Mantel, der nur weiße Glanzstriche und drei weiße Knöpfe trägt, weißer Schal mit 20-%-Schattenfläche und Fransenende, 50-%-Hose mit schwarzer Schattenfläche, schwarze Schuhe auf weißen Sohlen und in jeder Faust eine scharfkantige weiße Papiertüte mit 20-%-Seite, schwarzem Rand, schwarzer runder Marke und gedrehten Henkeln als umgekehrtes V; in der linken Tüte steht ein Baguette mit zwei Schnitten, in der rechten ein Lauch mit drei schwarzen Blättern.",
        ),
        "proportions": text(
            "Stature, shoulder width, joints, limb lengths and the bags are the measured ones; the hair mass is 12 % larger than the skull, the eye sits at 45 % of the face height.",
            "Körpergröße, Schulterbreite, Gelenke, Gliedmaßenlängen und die Tüten sind die gemessenen; die Haarmasse ist 12 % größer als der Schädel, das Auge sitzt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Coat, limbs, shoes and bags are boxy tapered bodies, the same in all three views; the coat skirt is two flaps on the thighs and a centre panel; each hand is a fist with a finger slab hooked under the handles and a thumb; folds are single tapered strokes.",
            "Mantel, Gliedmaßen, Schuhe und Tüten sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; der Mantelschoß besteht aus zwei Klappen an den Oberschenkeln und einem Mittelteil; jede Hand ist eine Faust mit unter die Henkel gehakter Fingerscheibe und Daumen; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, lapels, pockets, socks, laces, seams, nostrils and the lower eyelid.", "Einzelne Finger, Revers, Taschen, Socken, Schnürsenkel, Nähte, Nasenlöcher und das Unterlid."),
    },
    "100": {
        "essence": text(
            "The shopper in fewer, bolder shapes: eight hair spikes with one highlight, a black eye wedge, the black coat with one white stroke, white scarf and tail, 50 % trousers, black shoes, white bags with a 20 % side and a black rim on one V handle, baguette and leek.",
            "Die Figur in weniger, kräftigeren Formen: acht Haarstacheln mit einem Glanzlicht, schwarzer Augenkeil, der schwarze Mantel mit einem weißen Strich, weißer Schal mit Ende, 50-%-Hose, schwarze Schuhe, weiße Tüten mit 20-%-Seite und schwarzem Rand an je einem V-Henkel, Baguette und Lauch.",
        ),
        "proportions": text("Measured stature, widths, joints and bags; hair mass 12 % larger than the skull, eye band at 45 % of the face height.", "Gemessene Größe, Breiten, Gelenke und Tüten; Haarmasse 12 % größer als der Schädel, Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; cuff and hand are one block, the finger slab stays on its bone; one handle per bag.", "Zwei oder drei Schnitte je Körper; Manschette und Hand sind ein Block, die Fingerscheibe bleibt an ihrem Knochen; ein Henkel je Tüte."),
        "omitted": text("Thumbs, ears, brows, mouth, glints, buttons, fringe, the bag mark and every fold but one.", "Daumen, Ohren, Brauen, Mund, Glanzpunkte, Knöpfe, Fransen, die Tütenmarke und jede Falte bis auf eine."),
    },
    "200": {
        "essence": text(
            "A small bold figure: five hair spikes, the eyes one black dash across the white face, a black coat under a white scarf, 50 % trouser legs, black shoes, white fists and two white bags with a 20 % side; the baguette and the leek are black strokes.",
            "Eine kleine, kräftige Figur: fünf Haarstacheln, die Augen ein schwarzer Strich quer über das weiße Gesicht, schwarzer Mantel unter weißem Schal, 50-%-Hosenbeine, schwarze Schuhe, weiße Fäuste und zwei weiße Tüten mit 20-%-Seite; Baguette und Lauch sind schwarze Striche.",
        ),
        "proportions": text("Measured stature, widths, joints and bags.", "Gemessene Größe, Breiten, Gelenke und Tüten."),
        "simplified": text("One body per part; the hand is one wedge; the handles are one black V at a width that still prints.", "Ein Körper je Teil; die Hand ist ein Keil; die Henkel sind ein schwarzes V in gerade noch druckender Breite."),
        "omitted": text("Nose, mouth, neck, thighs under the coat, soles, rims and every stroke.", "Nase, Mund, Hals, Oberschenkel unter dem Mantel, Sohlen, Ränder und jeder Strich."),
    },
    "500": {
        "essence": text(
            "The shopper as a sign: a black hair cap of three spikes on a white face wedge, a white scarf block, a black coat, black legs and feet, white fists and two white bag blocks hanging from black handle wedges.",
            "Die Figur als Zeichen: schwarze Haarkappe aus drei Stacheln auf weißem Gesichtskeil, weißer Schalblock, schwarzer Mantel, schwarze Beine und Füße, weiße Fäuste und zwei weiße Tütenblöcke an schwarzen Henkelkeilen.",
        ),
        "proportions": text("Measured stature, widths, joints and bags.", "Gemessene Größe, Breiten, Gelenke und Tüten."),
        "simplified": text("Head, scarf, coat, and per side skirt flap, shank, foot, toe, sleeve, forearm, fist and bag.", "Kopf, Schal, Mantel und je Seite Schoßklappe, Unterschenkel, Fuß, Zehen, Ärmel, Unterarm, Faust und Tüte."),
        "omitted": text("Face, every screentone and stroke, baguette and leek; the trousers turn spot black.", "Gesicht, jede Rasterfolie und jeder Strich, Baguette und Lauch; die Hose wird tiefschwarz."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy spot-black coat with white highlight ribbons and buttons, a white scarf ring with a 20 % plane standing proud on the faces turned ahead and left and a fringed tail, 50 % trousers with black planes, a pointed face with inset eyes under a hair mass of eighteen cones, fists with finger slab and thumb, black shoes on white soles, and two sharp white bag boxes with 20 % planes, black rims, marks and V handles, the baguette and the leek standing in them.",
            "Die Figur der Zeichnung als Körper: kantiger tiefschwarzer Mantel mit weißen Glanzbändern und Knöpfen, weißer Schalring mit 20-%-Fläche, die auf den nach vorn und links gewandten Seiten vorsteht, und Fransenende, 50-%-Hose mit schwarzen Flächen, spitzes Gesicht mit eingesetzten Augen unter einer Haarmasse aus achtzehn Kegeln, Fäuste mit Fingerscheibe und Daumen, schwarze Schuhe auf weißen Sohlen und zwei scharfe weiße Tütenquader mit 20-%-Flächen, schwarzen Rändern, Marken und V-Henkeln, darin Baguette und Lauch.",
        ),
        "proportions": text("The measured joints, lengths, widths and bags; hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen, Breiten und Tüten; Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; the fingers one slab on the finger bone; handles as straight twisted members.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die Finger eine Scheibe am Fingerknochen; Henkel als gerade gedrehte Stäbe."),
        "omitted": text("Single fingers, lapels, pockets, socks and seams.", "Einzelne Finger, Revers, Taschen, Socken und Nähte."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy black coat with one white ribbon, white scarf with a 20 % plane, 50 % trousers, eight hair cones, inset eyes, fists with finger slab, black shoes on white soles, white bag boxes with 20 % planes, black rims and one V handle, baguette and leek.", "Die 1:100-Zeichnung als Körper: kantiger schwarzer Mantel mit einem weißen Band, weißer Schal mit 20-%-Fläche, 50-%-Hose, acht Haarkegel, eingesetzte Augen, Fäuste mit Fingerscheibe, schwarze Schuhe auf weißen Sohlen, weiße Tütenquader mit 20-%-Flächen, schwarzen Rändern und je einem V-Henkel, Baguette und Lauch."),
        "proportions": text("The measured joints, lengths, widths and bags.", "Die gemessenen Gelenke, Längen, Breiten und Tüten."),
        "simplified": text("Two or three sections per loft; the handles keep their true section.", "Zwei oder drei Schnitte je Loft; die Henkel behalten ihren wahren Querschnitt."),
        "omitted": text("Thumbs, ears, brows, glints, buttons, fringe and marks.", "Daumen, Ohren, Brauen, Glanzpunkte, Knöpfe, Fransen und Marken."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, five hair cones, one black eye band, black coat, white scarf, 50 % legs, black shoes, white fists and white bag boxes with a 20 % plane on black V handles.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, fünf Haarkegel, ein schwarzes Augenband, schwarzer Mantel, weißer Schal, 50-%-Beine, schwarze Schuhe, weiße Fäuste und weiße Tütenquader mit 20-%-Fläche an schwarzen V-Henkeln."),
        "proportions": text("The measured joints, lengths, widths and bags.", "Die gemessenen Gelenke, Längen, Breiten und Tüten."),
        "simplified": text("Two sections per loft, the hand one wedge.", "Zwei Schnitte je Loft, die Hand ein Keil."),
        "omitted": text("Nose, neck, thighs, soles, rims and strokes.", "Nase, Hals, Oberschenkel, Sohlen, Ränder und Striche."),
    },
    "500": {
        "essence": text("The sign as a body: a hair cap of three cones on a face wedge, a white scarf block, a black coat with two flaps, black legs and feet, white fists, two white bag boxes under black handle wedges; the ink hull is the shadow.", "Das Zeichen als Körper: Haarkappe aus drei Kegeln auf einem Gesichtskeil, weißer Schalblock, schwarzer Mantel mit zwei Klappen, schwarze Beine und Füße, weiße Fäuste, zwei weiße Tütenquader unter schwarzen Henkelkeilen; die Tuschehülle ist der Schatten."),
        "proportions": text("The measured joints, lengths, widths and bags.", "Die gemessenen Gelenke, Längen, Breiten und Tüten."),
        "simplified": text("Two sections per loft, no part below 75 mm.", "Zwei Schnitte je Loft, kein Teil unter 75 mm."),
        "omitted": text("Face detail, groceries, shadow planes.", "Gesichtsdetails, Einkäufe, Schattenflächen."),
    },
}
