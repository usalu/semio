"""🚦️ Independent EN 1996 document oracle for the check-outcome case: a committed snapshot (JSON on stdin or a path) to the utilisation and the status of the wall checks (`--json`, default: `{"checks":[{"id","utilization","status","ndps"}]}`, `ndps` the registry rows `ndp.*` the row rests on, cited like the Rust check; `--self-check`: the wall section modulus against sectionproperties, the wind moment against PyNite, the confined bearing factor against scipy). It wraps the compression, mid-height, slenderness and simplified-method rows of `../⚖️compliance/🐍️.py` (family ids `en1996.<family>.<wall>`, the worst row over the load cases as the shared step layer reads it) and adds the fire thickness, chase, movement joint, opening, lintel, bar layout and reinforced-masonry families of the detailing checks and the floor diaphragm classification (PyNite shear-beam analogy), and per load case the declared eccentricity 6.1.2.2, in-plane shear/sliding 6.2 under wind and earth pressure, lateral flexure 6.3 and the concentrated load 6.1.3 with its area rule, written from EN 1996-1-1 6.1.3, 6.2, 6.3 and EN 1990 6.10 with the base module's keyed tables. SI throughout."""

import argparse
import functools
import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
BASE_PATH = HERE.parent / "⚖️compliance" / "🐍️.py"
K_E = {"en": 1000.0, "de": 950.0}
RIGID_RATIO = 1.10
JOINT_SPACING_M = {"clay": 12.0, "calcium_silicate": 8.0, "aerated": 6.0, "concrete": 6.0}
ADVISORY = (".6.1.3.area.", ".8.5.joint-spacing.", ".8.6.chase-depth.", ".8.6.chase-width.", ".8.6.chase-distance.", ".8.6.chase-cumulative.", ".9.3.diaphragm.")
MATERIAL_KEYS = {"clay": "clay", "calciumsilicate": "casi", "aerated": "aac", "concrete": "concrete"}
MORTARS = {"generalpurpose": "gp", "thinlayer": "tl", "lightweight": "lw"}
DELTA_H_MM = (50, 65, 100, 150, 200, 250)
DELTA_W_MM = (50, 100, 150, 200, 250)
MATERIALS = {"clay": "clay", "calciumsilicate": "calcium_silicate", "aerated": "aerated", "concrete": "concrete"}


def base():
    spec = importlib.util.spec_from_file_location("en1996_compliance", BASE_PATH)
    module = importlib.util.module_from_spec(spec)
    sys.modules["en1996_compliance"] = module
    spec.loader.exec_module(module)
    return module


@functools.lru_cache(maxsize=1)
def registry():
    """🔖️ The annex parameter registry by row id."""
    root = next(q for q in HERE.parents if q.name == "📕️norm")
    entries = json.loads((root / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").read_text(encoding="utf-8"))["entries"]
    return {e["id"]: e for e in entries}


def verdict(m, check, u, cites, annex):
    """⚖️ Status of a row: above the limit `warning` for an advisory check and `fail` for every other; a pass or a warning that cites a registry row unverified for the annex of the document is `unverifiedBasis`, a fail stays a fail."""
    status = "pass" if m.LIMIT.within_limit(u) else "warning" if any(family in check for family in ADVISORY) else "fail"
    key = {"en": "en", "de": "naDe"}[annex]
    unverified = any(registry()[n].get("annexStatus", {}).get(key, registry()[n])["status"] != "verified" for n in cites)
    return "unverifiedBasis" if unverified and status != "fail" else status


def ids(*keys):
    return [f"ndp.en1996.{key}" for key in keys]


def corners(grid, x):
    """📐️ The two grid values around x, clamped to the grid."""
    upper = max(next(i for i, v in enumerate(grid) if min(max(x, grid[0]), grid[-1]) <= v), 1)
    return grid[upper - 1], grid[upper]


def delta_cites(wall):
    return ids(*(f"delta.h{h}.w{w}" for h in corners(DELTA_H_MM, wall["unitHeightM"] * 1000) for w in corners(DELTA_W_MM, min(wall["unitWidthM"], wall["unitLengthM"]) * 1000)))


def strength_cites(m, wall, annex):
    """🧱️ Rows behind f_k: the shape factor cells, K, alpha and beta, the caps and the annex basis of the K table."""
    mortar, group = MORTARS[m.norm(wall["mortarType"])], int(str(wall["unitGroup"])[-1])
    basis = ["m02.k-de"] if annex == "de" else [] if mortar == "gp" and group <= 2 else ["m02.k-en"]
    return delta_cites(wall) + ids(f"k.{mortar}.{MATERIAL_KEYS[m.norm(wall['unitMaterial'])]}.g{group}", f"alpha.{mortar}", f"beta.{mortar}", "m01.delta", "m02.caps", *basis)


def gamma_m_cite(annex, cls, reduced):
    return ids("gamma-m.accidental" if annex == "de" and reduced else f"gamma-m.c{cls}")


def action_cites(m, doc, lc, exceptional):
    """⚖️ EN 1990 rows of the combinations of one load case: K_FI, the partial factors of the fundamental combination and the combination factors of the imposed category, snow and wind."""
    lifted = any(m.vertical(lc, kind)[2] > 0 for kind in ("Permanent", "Imposed", "Snow"))
    partial = [] if exceptional else [f"{row}.{name}.A1" for name in (("str", "equ") if lifted else ("str",)) for row in ("gG_sup", "gG_inf", "gQ")]
    keys = [m.FACTORS.canonical_category(str(lc["imposedCategory"]).upper()), "snow", "wind"]
    return [f"ndp.en1990.{row}" for row in [f"kfi.{str(doc['reliabilityClass'])[-1]}", *partial, *(f"psi.{key}.{i}" for key in keys for i in range(3))]]


def situation(m, doc, lc):
    """🌍️ Whether the load case is combined as an exceptional situation and whether it takes the reduced partial factor of the material."""
    sit, default = m.norm(lc["designSituation"]), m.norm(doc.get("designSituation"))
    return sit in ("accidental", "seismic") or default == "accidental", (default if sit in ("persistent", "transient") else sit) == "accidental"


def simplified_applies(m, doc, wall):
    """🚧️ Whether the simplified method covers the wall (EN 1996-3 4.2): building height, slenderness, load-bearing wall, imposed load, floor span, thickness, clear height, length and area within the registry limits."""
    limit = lambda key: registry()[f"ndp.en1996.limit.simplified.{key}"]["recommended"]
    t, h, length, storeys = wall["thicknessM"], wall["heightM"], wall["lengthM"], doc["storeys"]
    base_text = m.norm(doc.get("annex", "de")) == "en"
    creep = max(wall["phiInfinity"], m.CREEP_FINAL[MATERIALS[m.norm(wall["unitMaterial"])]])
    span = max((lc["slabSpanM"] for lc in wall["loadCases"]), default=0.0)
    return all((
        wall["slabBearingDepthM"] > 0.1 and wall["slabBearingDepthM"] >= (0.45 if abs(t - 0.365) < 5e-4 else 0.5) * t if not base_text else (wall["slabBearingDepthM"] >= max(0.4 * t, 0.075) and creep <= 2.0 and span <= 4.5 + 10 * t),
        storeys > 0,
        storeys * h <= limit("building-height"),
        m.simple_height("en" if base_text else "de", wall) / t <= limit("slenderness"),
        m.norm(wall["wallType"]) == "loadbearing",
        max((lc["qKImposedPa"] for lc in wall["loadCases"]), default=0.0) <= limit("imposed-load"),
        max((lc["slabSpanM"] for lc in wall["loadCases"]), default=0.0) <= limit("floor-span"),
        t >= limit("min-thickness-tall" if storeys > limit("storey-threshold") else "min-thickness"),
        h <= (limit("height-ratio") * t if t >= limit("thick-wall") else limit("height-thin")),
        length >= limit("min-length") and length * t >= limit("min-area"),
    ))


def family_cites(m, doc, wall, annex, cls):
    """🧾️ Rows behind the wall families of the base module: compression and its mid-height station, slenderness and the simplified method."""
    strength, slab = strength_cites(m, wall, annex), ids("m13.phi1") if annex == "de" else []
    states = [(lc, *situation(m, doc, lc)) for lc in wall["loadCases"]]
    actions = [row for lc, exceptional, _ in states for row in action_cites(m, doc, lc, exceptional)]
    compression = strength + slab + actions + [row for _, _, reduced in states for row in gamma_m_cite(annex, cls, reduced)] + ids("m06.creep", "m06.e", "m07.gamma", "m10.rho2", "m12.einit", "k-e", "limit.eccentricity.initial-divisor", "limit.eccentricity.min-ratio")
    sides = int(wall["supportSides"])
    slenderness = ids("m10.rho2", "m11.limit", "limit.slenderness", *(["m10.stiffener"] if sides >= 3 else []), *(["m11.beta-floor"] if sides == 3 else []))
    reduced = m.norm(doc.get("designSituation")) == "accidental"
    tall = int(doc["storeys"]) > registry()["ndp.en1996.limit.simplified.storey-threshold"]["recommended"]
    thick = wall["thicknessM"] >= registry()["ndp.en1996.limit.simplified.thick-wall"]["recommended"]
    limits = [f"limit.simplified.{key}" for key in ("building-height", "slenderness", "imposed-load", "floor-span", "storey-threshold", "min-thickness-tall" if tall else "min-thickness", "thick-wall", "height-ratio" if thick else "height-thin", "min-length", "min-area")]
    simplified = strength + slab + actions + gamma_m_cite(annex, cls, reduced) + ids("m07.gamma", "m10.rho2", "m11.limit", "m80.limits", "m81.phis", *limits)
    return {"compression": compression, "mid": compression, "slenderness": slenderness, "simplified": simplified}


def effective_depth(wall):
    """📏️ Depth of the largest standing bar (kind Anchorage) behind its cover; None while no such bar states a diameter."""
    bars = [bar["diameterM"] for bar in wall.get("bars") or [] if bar["kind"] == "Anchorage"]
    return wall["thicknessM"] - wall["coverM"] - max(bars) / 2 if bars else None


def steel_moment(wall, width, depth, fd):
    """🪢️ Moment of the cracked section about the steel: the block of height x under f_d balances the steel force, its arm is at most 0.95 d and its moment at most 0.4 f_d b d²."""
    if depth is None or depth <= 0:
        return 0.0
    x = min(max(wall["asVerticalM2"] * wall["fYdPa"], 0.0) / (width * fd), depth)
    return min(fd * width * x * min(depth - x / 2, 0.95 * depth), 0.4 * fd * width * depth**2)


def wall_rows(m, doc, wall, annex, cls):
    rows, wid = [], wall["id"]
    t, h, length = wall["thicknessM"], wall["heightM"], wall["lengthM"]
    material = {"clay": "clay", "calciumsilicate": "calcium_silicate", "aerated": "aerated", "concrete": "concrete"}[m.norm(wall["unitMaterial"])]
    group = int(str(wall["unitGroup"])[-1])
    mortar = {"generalpurpose": "gp", "thinlayer": "tl", "lightweight": "lw"}[m.norm(wall["mortarType"])]
    fm = (wall["mortarStrengthPa"] or 0) / 1e6
    fb_n = wall["fBPa"] / 1e6 * m.delta(wall["unitHeightM"], min(wall["unitWidthM"], wall["unitLengthM"]))
    fk = m.f_k_mpa(annex, material, group, mortar, fb_n, fm) * 1e6 * m.joint_factor(wall)
    l_ef = max(length - sum(o["widthM"] for o in wall["openings"]), 1e-3)
    area = l_ef * t
    z = l_ef * t * t / 6
    key, strength = MATERIAL_KEYS[m.norm(wall["unitMaterial"])], strength_cites(m, wall, annex)
    band = next((name for name, lower in (("ge15", 15), ("ge10", 10), ("ge5", 5), ("ge2-5", 2.5)) if m.mortar_class_mpa(fm) >= lower), "lt2-5") if mortar == "gp" else "all"
    caps = ["m03.fvk-cap-en", "fvlt.f-b-factor"] if annex == "en" else ["m03.fvlt-de", "fvlt.de-k", f"fvlt.de-share.g{group if group < 3 else 34}"]
    shear_cites = ids("m01.delta", "m03.friction", "m03.fvk0", "m20.stability", f"fvk0.{mortar}.{key}.{band}", *caps)
    for lc in wall["loadCases"]:
        exceptional, reduced = situation(m, doc, lc)
        actions, resistance = action_cites(m, doc, lc, exceptional), ids("m07.gamma") + gamma_m_cite(annex, cls, reduced)
        gm = m.gamma_m(annex, cls, reduced)
        fd = m.long_term(annex, exceptional) * fk / gm
        rows.append((f"en1996.6.1.2.eccentricity.{wid}.{lc['id']}", max(abs(wall["eccentricityBottomM"]), abs(wall["eccentricityTopM"])) / max(0.2 * t, 1e-9), ids("m12.einit", "m12.eccentricity-limit")))
        if annex == "de" and m.norm(wall["wallType"]) != "nonloadbearing":
            head, foot = m.head_eccentricity(wall), abs(wall["eccentricityBottomM"])
            rare = m.FACTORS.ActionFactors(annex, reliability_class=2, situation="persistent")
            wind = abs(lc["qPWindPa"] * lc["cPe"])
            weight = wall["densityKgM3"] * 9.81 * max(t * length * h - sum(o["widthM"] * o["heightM"] * t for o in wall["openings"]), 0)
            whole = {"Imposed": (1.0, rare.psi(str(lc["imposedCategory"])[0].upper())[0]), "Snow": (1.0, rare.psi("snow")[0]), "Wind": (1.0, rare.psi("wind")[0])}
            states = m.combine({kind: m.vertical(lc, kind) for kind in ("Permanent", "Imposed", "Snow")} | {"weight": weight, "wind": wind, "earth": abs(lc["hKEarthN"])}, {"sup": 1.0, "inf": 1.0, "variable": 1.0} | whole)
            strip = m.opening_concentration(wall) * m.even_length(wall)
            turned = [(c["w"] * h * h / 8 + c["earth"] / length * h * 2 / (9 * math.sqrt(3))) * strip / max(c["n"][1], 1.0) for c in states if c["n"][1] > 0]
            middle = (head + foot) / 2 + max(turned) if turned else 0.0
            rows.append((f"en1996.7.2.eccentricity.{wid}.{lc['id']}", 3 * max(head, foot, middle) / t, ids("m12.einit", "m12.eccentricity-limit")))
        factors = m.FACTORS.ActionFactors(annex, reliability_class=int(str(doc["reliabilityClass"])[-1]), situation="accidental" if exceptional else "persistent")
        sit, yq = str(lc["designSituation"]).lower(), factors.gamma_q()
        combos = m.wall_combinations(annex, int(str(doc["reliabilityClass"])[-1]), sit, exceptional, wall, lc)
        fvk0 = m.fvk0_mpa(annex, material, mortar, fm) * 1e6

        anchored = any(tie["kind"] == "Anchor" and tie["capacityN"] > 0 for tie in wall["ties"])

        def compressed_thickness(c, arm):
            """📏️ Compressed part of the thickness (NA.25): head and foot with their own eccentricity, the middle with the mean of both and the lateral moment."""
            if annex == "en":
                return t
            nt, nm = c["n"][0], c["n"][1]
            turned = min(min(lc["slabSpanM"], 6) / 25 * min(max(c["floor"] / max(abs(max(nt, nm)), 1e-6), 0), 1), 0.05 * t)
            slab = (t - min(max(wall["slabBearingDepthM"], 0), t)) / 2 + turned
            top, foot = max(abs(wall["eccentricityTopM"] + slab), slab), abs(wall["eccentricityBottomM"])
            lateral = (c["w"] * h * h / 8 * length + c["earth"] * h * 2 / (9 * math.sqrt(3))) * m.even_length(wall) * m.opening_concentration(wall) / length / max(nm, 1.0)
            e = top if arm == 0 else foot if arm == h else (top + foot) / 2 + lateral
            return min(max(1.5 - 3 * e / t, 1e-3), 1.0) * t

        shortest = min([width for width, _ in m.territories(wall)] or [length])

        def sheared(c, n_mid, v_actions, arm):
            """🪵️ Utilisation of 6.2 under one combination in the section `arm` below the head, with the overturning on every strip beside the openings: the declared V_Ed and M_Ed are design values and take no further factor."""
            v_ed = v_actions + abs(wall.get("inPlaneShearN") or 0.0)
            e = 0.0 if arm == 0 else (v_ed * arm + abs(wall.get("inPlaneMomentNm") or 0.0)) / max(n_mid, 1.0)
            l_c = l_ef if arm == 0 else max(min(sum(min(max(1.5 * width - 3 * e, 0.0), width) for width, _ in m.territories(wall)), l_ef), 1e-3)
            thick = compressed_thickness(c, arm) if v_actions > 0 else t
            sigma = max(n_mid / max(l_c * thick, 1e-9), 0)
            fvk = min(fvk0 + 0.4 * sigma, m.fvlt_mpa(annex, group, fb_n, sigma / 1e6) * 1e6)
            return v_ed / max(min(fvk / gm * l_c * thick / m.stress_spread(annex, v_actions > 0, h, shortest), max(wall["mu"] * n_mid / gm, 1e-9)), 1e-9)

        rows.append((f"en1996.6.2.shear.{wid}.{lc['id']}", max(max(sheared(c, c["n"][0], c["earth"] / 3 if anchored else c["v_head"], 0.0), sheared(c, c["n"][1], c["earth"] / 3 - c["earth"] / 4, h / 2), sheared(c, c["n"][2], c["v"], h)) for c in combos), actions + resistance + delta_cites(wall) + shear_cites))
        per_metre = lambda c: c["w"] * h * h / 8 + yq * abs(lc["hKEarthN"]) / max(length, 1e-3) * h * 2 / (9 * math.sqrt(3))
        moment = lambda c: per_metre(c) * m.opening_concentration(wall) * l_ef
        if max(map(moment, combos)) > 0:
            fxd1 = m.fxk_mpa(1, fm, material) * 1e6 / gm
            uncracked = lambda c: (fxd1 + min(max(c["n"][1] / max(area, 1e-9), 0.0), 0.2 * fd)) * z
            rests = m.snapshot({**doc, "walls": [{**wall, "loadCases": [lc]}]})[wid]["rests"][lc["id"]]
            left = {id(c): rest for c, rest in zip(combos, rests)}
            masonry = lambda c: uncracked(c) if m.tension(annex, wall, c["earth"]) else max(m.thrust_moment(c["n"][1], l_ef, t, fd) - max(c["n"][1], 0.0) * max(left[id(c)], 0.0), 0.0)
            share = lambda depth: max(moment(c) / max(masonry(c), steel_moment(wall, l_ef, depth, fd), 1e-9) for c in combos)
            depth = effective_depth(wall)
            most = t - wall["coverM"] if depth is None and share(None) > 1 else depth
            if depth is None and most is not None and share(most) <= 1:
                rows.append((f"en1996.6.3.flexure.{wid}.{lc['id']}", None, []))
            else:
                steel = steel_moment(wall, l_ef, most, fd)
                worst = max(combos, key=lambda c: moment(c) / max(masonry(c), steel, 1e-9))
                reinforced = (["m40.flexure"] if steel > 0 else []) + (["m40.tension-side"] if depth is not None and steel > masonry(worst) else [])
                rows.append((f"en1996.6.3.flexure.{wid}.{lc['id']}", share(most), actions + resistance + strength + ids("m04.fxk", "m30.sigma-d-ratio", f"fxk.x1.{key}.{'strong' if fm >= 5 else 'weak'}", *reinforced)))
        for c in lc["concentrated"]:
            category = {"Imposed": str(lc["imposedCategory"]).upper(), "Snow": "snow"}.get(c["action"])
            factor = factors.gamma_g_sup() if category is None else yq * m.combined(sit, exceptional, factors.psi(category))[0]
            behind = (".kfi.", ".gG_sup.str.") if category is None else (".kfi.", ".gQ.str.", f".psi.{m.FACTORS.canonical_category(category)}.")
            ab = min(c["bearingAreaM2"], c["bearingLengthM"] * t)
            half, at = c["bearingLengthM"] / 2, min(max(c["positionM"], 0.0), length)
            left, right = min(at, half + h / 2 * math.tan(math.pi / 6)), min(length - at, half + h / 2 * math.tan(math.pi / 6))
            a_ef = min(left + right, l_ef) * t
            beta = m.beta_c(group, max(min(c["distanceA1M"], c["positionM"] - half, length - c["positionM"] - half), 0.0), h, ab, a_ef)
            rows.append((f"en1996.6.1.3.concentrated.{wid}.{lc['id']}.{c['id']}", factor * abs(c["forceN"]) / max(beta * fd * ab if c["forceN"] >= 0 else 0.0, 1e-9), [n for n in actions if any(part in n for part in behind)] + resistance + strength + ids("m14.beta", "m14.spread-ratio")))
            rows.append((f"en1996.6.1.3.area.{wid}.{lc['id']}.{c['id']}", c["bearingAreaM2"] / max(0.45 * a_ef, 1e-9), ids("m14.beta", "m14.spread-ratio", "limit.concentrated.area-ratio")))
    return rows


def member_rows(m, doc, wall, annex, cls):
    """🧰️ Rows of the member entries of one wall from the independent catalogue functions: piers (M-15), in-plane shear (M-20), basement wall (M-34), tie columns (M-43), tendons (M-44), anchored bars (M-45), wall ties (M-50), floor anchors and ring ties (M-51), durability (M-60) and lintel deflection (M-61)."""
    t, h, length, wid = wall["thicknessM"], wall["heightM"], wall["lengthM"], wall["id"]
    material, mortar, group = MATERIALS[m.norm(wall["unitMaterial"])], MORTARS[m.norm(wall["mortarType"])], int(str(wall["unitGroup"])[-1])
    fm = (wall["mortarStrengthPa"] or 0) / 1e6
    fb_n = wall["fBPa"] / 1e6 * m.delta(wall["unitHeightM"], min(wall["unitWidthM"], wall["unitLengthM"]))
    fk, gm = m.f_k_mpa(annex, material, group, mortar, fb_n, fm) * 1e6 * m.joint_factor(wall), m.gamma_m(annex, cls, m.norm(doc.get("designSituation")) == "accidental")
    fd, fvk = m.long_term(annex, m.norm(doc.get("designSituation")) == "accidental") * fk / gm, m.fvk0_mpa(annex, material, mortar, fm) * 1e6
    l_ef = max(length - sum(o["widthM"] for o in wall["openings"]), 1e-3)
    mids, winds, floors = [], [0.0], [0.0]
    alone = {**doc, "walls": [wall]}
    n_pier, phi_pier = m.snapshot(alone)[wid]["section"]
    n_tendons, phi_tendons = m.snapshot(alone, sum(abs(tendon["forceN"]) for tendon in wall["prestress"]))[wid]["section"]
    for lc in wall["loadCases"]:
        exceptional, _ = situation(m, doc, lc)
        reliability = int(str(doc["reliabilityClass"])[-1])
        combos = m.wall_combinations(annex, reliability, m.norm(lc["designSituation"]), exceptional, wall, lc)
        mids += [c["n"][1] for c in combos]
        floors.append(sum(m.vertical(lc, kind)[1] for kind in ("Permanent", "Imposed", "Snow")))
        winds.append(m.FACTORS.ActionFactors(annex, reliability_class=reliability, situation="accidental" if exceptional else "persistent").gamma_q() * abs(lc["qPWindPa"] * lc["cPe"]))
    n_min, n_max, w_ed = max(min(mids, default=0.0), 0.0), max([0.0, *mids]), max(winds)
    entry = lambda name, num, text=None: m.catalogue({"entry": name, "annex": annex, "num": num, "text": text or {}})
    rows = []

    def row(name, key, case, effect, limit, *cites):
        rows.append((f"en1996.{name.lower()}.{key}.{case}", effect / max(limit, 1e-12), ids(*cites)))

    for pier in wall["piers"]:
        case = f"{wid}.piers.{pier['id']}"
        row("M-15", "pier-length", case, 0.5, pier["widthM"], "m15.lintel")
        row("M-15", "pier-compression", case, n_pier * pier["widthM"] / length * m.opening_concentration(wall), entry("M-15", {"pier_l_m": pier["widthM"], "t_m": t, "fd_pa": fd * (min(0.7 + 3 * t * pier["widthM"], 0.8 if annex == "de" and group > 1 else 1.0) if t * pier["widthM"] < 0.1 else 1.0), "phi": min(0.9, phi_pier)})["pier-compression"], "m12.einit", "m15.lintel")
    for lintel in wall["lintels"]:
        span, depth = lintel["spanM"], lintel["depthM"]
        case = f"{wid}.lintels.{lintel['id']}"
        load = wall["densityKgM3"] * 9.81 * t * span**2 / 4
        limits = entry("M-61", {"span_m": span, "sigma_s_pa": 310e6, "deflection_m": 0.0, "limit_ratio": wall["deflectionLimit"]}, {"support": "simple"})
        row("M-61", "l-over-d", f"{case}.serviceability", span / depth, limits["l-over-d"], "m61.slender")
        row("M-61", "lintel-deflection", f"{case}.serviceability", (load * span**3 / 60 + 5 * max(floors) / length * span**4 / 384) / (1000 * fk * t * depth**3 / 12), limits["lintel-deflection"], "m61.slender")
    ties = {kind: [tie for tie in wall["ties"] if m.norm(tie["kind"]) == kind] for kind in ("walltie", "anchor", "ringtie")}
    if ties["walltie"]:
        weakest = min(ties["walltie"], key=lambda tie: tie["capacityN"])
        density, case = len(ties["walltie"]) / (length * h), f"{wid}.ties.{weakest['id']}.cavity"
        row("M-50", "density", case, (5.0 if h <= 12 else 7.0) if annex == "de" else 3.0, density, "m50.ties")
        row("M-50", "tie-force", case, entry("M-50", {"t1_m": t, "t2_m": 0.0, "w_ed_pa": w_ed, "n_per_m2": density})["tie-force"], weakest["capacityN"], "m50.ties")
    if ties["anchor"] or ties["ringtie"]:
        at = sorted(tie["positionM"] for tie in ties["anchor"])
        reach = max([b - a for a, b in zip(at, at[1:])] + [2 * at[0], 2 * (length - at[-1])]) if at else length
        case = f"{wid}.ties.{(ties['anchor'] or ties['ringtie'])[0]['id']}.anchor"
        row("M-51", "anchor", case, w_ed * h / 2 * reach, min((tie["capacityN"] for tie in ties["anchor"]), default=0.0), "m51.anchor")
        row("M-51", "ring-tie", case, 30_000.0, sum(tie["capacityN"] for tie in ties["ringtie"]), "m51.anchor")
    for tendon in wall["prestress"]:
        case = f"{wid}.prestress.{tendon['id']}"
        row("M-44", "initial-stress", case, abs(tendon["forceN"]) / tendon["areaM2"], 0.75 * tendon["fPkPa"], "m43.prestress")
        row("M-44", "compression", case, n_tendons / m.pressed_area(annex, wall), fd * phi_tendons, "m43.prestress")
    if wall["confined"]:
        columns, case = wall["confined"], f"{wid}.confined.{wall['confined'][0]['id']}"
        area, steel = min(c["widthM"] * c["depthM"] for c in columns), min(c["asM2"] for c in columns)
        at = sorted([0.0, length, *(c["positionM"] for c in columns)])
        row("M-43", "col-area", case, 0.02, area, "m43.confined")
        row("M-43", "col-side", case, 0.15, min(min(c["widthM"], c["depthM"]) for c in columns), "m43.confined")
        row("M-43", "col-reinforcement", case, max(0.008 * area, 200e-6), steel, "m43.confined")
        row("M-43", "col-spacing", case, max(b - a for a, b in zip(at, at[1:])), 4.0, "m43.confined")
        row("M-43", "shear", case, abs(wall["inPlaneShearN"]), entry("M-43", {"col_a_m2": area, "col_as_m2": steel, "v_ed_n": 0.0, "fvk_pa": fvk, "gamma_m": gm, "l_m": l_ef, "t_m": t})["shear"], "m43.confined")
    if wall["loadCases"] and (wall["inPlaneShearN"] or wall["inPlaneMomentNm"]):
        m_foot = abs(wall["inPlaneShearN"]) * h + abs(wall["inPlaneMomentNm"])
        strips = [width for width, _ in m.territories(wall)] or [l_ef]
        widest, off = min(max(strips), l_ef), m_foot / max(n_min, 1e-9)
        pressed = [min(max(1.5 * width - 3 * off, 0.0), width) for width in strips]
        part = widest / l_ef
        shear = entry("M-20", {"h_m": h, "l_m": widest, "t_m": t, "n_ed_n": max(n_min * part, 1e-9), "m_ed_nm": m_foot * part, "fb_pa": fb_n * 1e6, "fm_pa": fm * 1e6, "group": group, "gamma_m": gm}, {"material": material, "mortar": mortar})
        row("M-20", "v-rd", f"{wid}.inplane", abs(wall["inPlaneShearN"]) * (min(min(max(1.5 * widest - 3 * off, 0.0), widest) / max(min(sum(pressed), l_ef), 1e-3), 1.0) if max(1.5 * widest - 3 * off, 0.0) > 0 else 1.0), shear["v-rd"], "m03.friction", "m03.fvk0", "m20.stability")
        row("M-20", "stability", f"{wid}.inplane", off, widest / 2, "m20.stability")
    for bar in wall["bars"]:
        if m.norm(bar["kind"]) == "anchorage" and wall["fYdPa"] > 0:
            bond = entry("M-45", {"diameter_m": bar["diameterM"], "fyd_pa": wall["fYdPa"], "gamma_m": gm, "provided_m": bar["lengthM"]})
            row("M-45", "anchorage", f"{wid}.bars.{bar['id']}", bond["lb"], bond["anchorage"], "m45.bond")
    exposure, frost = m.norm(wall["exposure"]), {"exempt": 0.0, "moderate": 1.0, "severe": 2.0}[m.norm(wall["frostClass"])]
    if exposure == "mx5" or (exposure == "mx4" and material == "aerated"):
        row("M-60", "admissible", f"{wid}.durability", 2.0, 1.0, "durability.mortar")
    else:
        row("M-60", "mortar", f"{wid}.durability", {"mx1": 1.0, "mx2": 2.5, "mx3": 5.0, "mx4": 10.0}[exposure], fm, "durability.mortar", *(f"durability.mortar.mx{i}" for i in range(1, 5)))
    row("M-60", "frost", f"{wid}.durability", {"mx1": 0.0, "mx2": 1.0}.get(exposure, 2.0), max(frost, 1e-9), "m60.exposure")
    if wall["reinforced"]:
        row("M-60", "cover", f"{wid}.durability", registry()[f"ndp.en1996.m60.cover.{exposure}"]["recommended"], wall["coverM"], "m60.exposure", f"m60.cover.{exposure}")
    if wall["isBasement"] and wall["soilHeightM"] > 0:
        basement = entry("M-34", {"rho_e_n_m3": wall["soilDensityKgM3"] * 9.81, "h_m": h, "he_m": wall["soilHeightM"], "t_m": t, "fd_pa": fd})
        for key, effect, limit in (("height", h, 2.6), ("thickness", 0.24, t), ("n-min", basement["n-min"], n_min / length), ("n-max", n_max / m.even_length(wall), basement["n-max"])):
            row("M-34", key, f"{wid}.soil", effect, limit, "m34.basement")
    return rows


def uncovered(x0, x1, start, end):
    """🪟️ Length of the opening [x0, x1] outside the lintel clear span [start, end]."""
    return max(min(start, x1) - x0, 0.0) + max(x1 - max(end, x0), 0.0)


def chase_cites(m, kind, t, length, top, storey):
    """🕳️ Rows of Table 8.1 or 8.2 behind the limits of one chase: the band edges up to the band of the wall, its depth and width cells and the rows of the larger chase below the lower third of the storey."""
    c = m.T["chase"]
    if t * 1000 + 1e-6 < c["tLowerMm"]:
        return ids("chase.t-lower")
    uppers = c["bandUpperMm"]
    band = next((i for i, upper in enumerate(uppers) if t * 1000 <= upper + 1e-6), len(uppers))
    edges = ["chase.t-lower", *(f"chase.band.b{i + 1}.t-upper" for i in range(min(band + 1, len(uppers))))]
    if kind == "horizontal":
        return ids(*edges, "chase.h.short-length", f"chase.h.b{band + 1}.{'depth-short' if length * 1000 <= c['shortLengthMm'] + 1e-6 else 'depth-long'}")
    low = c["lowThird"]
    thick = kind == "vertical" and t * 1000 + 1e-6 >= low["tMinMm"]
    below = thick and top <= low["heightRatio"] * storey + 1e-9
    third = (["t-min"] if kind == "vertical" else []) + (["height-ratio"] if thick else []) + (["depth", "width"] if below else [])
    return ids(*edges, f"chase.v.b{band + 1}.depth", f"chase.v.b{band + 1}.width", *(f"chase.v.low-third.{key}" for key in third))


def chase_extent(m, chase):
    """🕳️ Extent (x0, x1, y0, y1) of a chase on the wall face."""
    x0, y0 = chase["xM"], chase["yM"]
    if m.norm(chase["kind"]) == "horizontal":
        return x0, x0 + chase["lengthM"], y0, y0 + chase["widthM"]
    return x0, x0 + chase["widthM"], y0, y0 + chase["lengthM"]


def entered_rows(m, doc):
    """📐️ Entered geometry no clause limits: a fitting entry is `info`, one that does not fit is an input error, and an opening of a wall without a lintel stays open. Bars, chases, joints, units and members against their wall, openings against their lintel and the declared bracing system against the elements of the wall."""
    walls, slack = {w["id"]: w for w in doc["walls"]}, 1e-9
    told = lambda fits: "info" if fits else "fail"
    for wid, wall in walls.items():
        t, h, length = wall["thicknessM"], wall["heightM"], wall["lengthM"]
        if wall["unitWidthM"] > t + slack:
            yield f"en1996.input.unitWidthM.{wid}", "fail"
        members = [("openings", o["id"], o["positionM"], o["widthM"]) for o in wall["openings"]]
        members += [("piers", p["id"], p["positionM"], p["widthM"]) for p in wall["piers"]]
        members += [("lintels", x["id"], x["positionM"] - x["bearingLengthM"], x["spanM"] + 2 * x["bearingLengthM"]) for x in wall["lintels"]]
        members += [("confined", c["id"], c["positionM"] - 0.5 * c["widthM"], c["widthM"]) for c in wall["confined"]]
        for coll, mid, start, width in members:
            yield f"en1996.5.4.extent.{wid}.{coll}.{mid}", told(start >= -slack and start + width <= length + slack)
        for lc in wall["loadCases"]:
            for c in lc["concentrated"]:
                left, right = c["positionM"] - c["bearingLengthM"] / 2, c["positionM"] + c["bearingLengthM"] / 2
                overlap = max((min(right, o["positionM"] + o["widthM"]) - max(left, o["positionM"]) for o in wall["openings"]), default=0.0)
                if left < -slack or right > length + slack:
                    yield f"en1996.6.1.3.place.{wid}.{lc['id']}.{c['id']}", "fail"
                elif overlap > slack and c["forceN"] > 0:
                    yield f"en1996.6.1.3.place.{wid}.{lc['id']}.{c['id']}", "unverifiedBasis"
        for o in wall["openings"]:
            yield f"en1996.5.4.opening.{wid}.{o['id']}", told(o["sillHeightM"] + o["heightM"] <= h + slack)
            gaps = [uncovered(o["positionM"], o["positionM"] + o["widthM"], x["positionM"], x["positionM"] + x["spanM"]) for x in wall["lintels"]]
            yield f"en1996.5.5.lintel-cover.{wid}.{o['id']}", told(min(gaps) <= slack) if gaps else "unverifiedBasis"
        for bar in wall["bars"]:
            yield f"en1996.8.2.bar-layout.{wid}.{bar['id']}", told(bar["diameterM"] <= bar["spacingM"] + slack and bar["lengthM"] <= max(length, h) + slack)
        order = ("unreinforced", "confined", "reinforced")
        declared, provided = m.norm(wall["bracingSystem"]), "reinforced" if wall["reinforced"] else "confined" if wall["confined"] else "unreinforced"
        if declared != "unreinforced":
            yield f"en1996.9.3.bracing-system.{wid}", told(order.index(declared) <= order.index(provided))
    for chase in doc.get("chases") or []:
        if wall := walls.get(chase["wallId"]):
            x0, x1, y0, y1 = chase_extent(m, chase)
            yield f"en1996.8.6.chase-extent.{chase['id']}", told(min(x0, y0) >= -slack and x1 <= wall["lengthM"] + slack and y1 <= wall["heightM"] + slack)
    for joint in doc.get("movementJoints") or []:
        wall = walls.get(joint["wallId"])
        if wall and not 0 < joint["positionM"] < wall["lengthM"]:
            yield f"en1996.8.5.joint-position.{joint['id']}", "fail"


def detail_rows(m, doc, annex):
    """🪚️ Fire thickness (EN 1996-1-2 tabulated, registry rows unverified), chases and movement joints (8.6, EN 1996-2 2.3), and reinforced masonry ratios (6.6), each from the wall rows of the snapshot."""
    rows, walls = [], {w["id"]: w for w in doc["walls"]}
    for wall in doc["walls"]:
        wid, t, h, length = wall["id"], wall["thicknessM"], wall["heightM"], wall["lengthM"]
        material = MATERIALS[m.norm(wall["unitMaterial"])]
        if wall["fireReiMin"] > 0:
            needed = m.fire_mm(wall["fireReiMin"], material) / t
            rows.append((f"en1996.1-2.fire.{wid}", None if wall["fireReiMin"] > 240 and needed <= 1 else needed, ids("m90.fire", f"fire.{MATERIAL_KEYS[m.norm(wall['unitMaterial'])]}.rei{next((c for c in (30, 60, 90, 120, 180, 240) if wall['fireReiMin'] <= c), 240)}")))
        if wall["reinforced"] and wall["fYdPa"] > 0:
            l_ef = max(length - sum(o["widthM"] for o in wall["openings"]), 1e-3)
            area, have = l_ef * t, max(wall["asVerticalM2"], 0.0) + max(wall["asHorizontalM2"], 0.0)
            rows.append((f"en1996.6.6.reinforced.{wid}", max(0.0005 * area / max(have, 1e-12), have / max(0.04 * area, 1e-12)), ids("m40.flexure", "limit.reinforcement.min-ratio", "limit.reinforcement.max-ratio")))
        stops = sorted(min(max(j["positionM"], 0.0), length) for j in doc.get("movementJoints", []) if j["wallId"] == wid)
        if stops:
            panels = [b - a for a, b in zip([0.0] + stops, stops + [length])]
            rows.append((f"en1996.8.5.joint-spacing.{wid}", max(panels) / JOINT_SPACING_M[material], ids("m52.joints")))
    chases = [c for c in doc.get("chases", []) if c["wallId"] in walls]
    for chase in chases:
        wall = walls[chase["wallId"]]
        kind = m.norm(chase["kind"])
        x0, x1, y0, y1 = chase_extent(m, chase)
        limits = m.chase_limits(kind, wall["thicknessM"], chase["lengthM"], y1, wall["heightM"])
        if limits and kind == "horizontal" and y1 > (zone := min(0.4, wall["heightM"] / 2) if annex == "de" else wall["heightM"] / 8) + 1e-9 and y0 < wall["heightM"] - zone - 1e-9:
            limits = (0.0, limits[1])
        table = chase_cites(m, kind, wall["thicknessM"], chase["lengthM"], y1, wall["heightM"])
        rows.append((f"en1996.8.6.chase-depth.{chase['id']}", chase["depthM"] / max(limits[0] if limits else 0.0, 1e-9), table))
        if limits and limits[1] is not None:
            rows.append((f"en1996.8.6.chase-width.{chase['id']}", chase["widthM"] / max(limits[1], 1e-9), table))
        near, gaps = [], []
        for other in chases:
            if other is chase or other["wallId"] != chase["wallId"] or (m.norm(other["kind"]) == "horizontal") != (kind == "horizontal"):
                continue
            o0, o1, _, _ = chase_extent(m, other)
            need = m.chase_gap(kind, m.norm(other["kind"]), max(chase["widthM"], other["widthM"]), max(chase["lengthM"], other["lengthM"]))
            near.append(need / max(max(o0 - x1, x0 - o1), 1e-9))
            gaps += ids("chase.h.spacing-factor" if kind == "horizontal" else "chase.recess.spacing-factor" if "recess" in (kind, m.norm(other["kind"])) else "chase.v.spacing")
        for o in wall["openings"]:
            need = m.chase_opening_gap(kind, chase["widthM"])
            near.append(need / max(max(o["positionM"] - x1, x0 - (o["positionM"] + o["widthM"])), 1e-9))
            gaps += ids({"horizontal": "chase.h.opening-distance", "recess": "chase.recess.spacing-factor", "vertical": "chase.v.spacing"}[kind])
        if near:
            rows.append((f"en1996.8.6.chase-distance.{chase['id']}", max(near), gaps))
    for wid, wall in walls.items():
        widths = sum(c["widthM"] for c in chases if c["wallId"] == wid and m.norm(c["kind"]) != "horizontal")
        if any(c["wallId"] == wid and m.norm(c["kind"]) != "horizontal" for c in chases):
            rows.append((f"en1996.8.6.chase-cumulative.{wid}", widths / max(m.T["chase"]["widthRatio"] * wall["lengthM"], 1e-9), ids("chase.width-ratio")))
    return rows


def shear_beam(span, rigidity, springs, force=1.0, sub=20):
    """🥞️ PyNite: the diaphragm as a shear beam is the axial bar of the same rigidity under the same load, so the uniformly loaded bar on spring supports at the wall lines gives its in-plane displacements; returns the largest nodal displacement."""
    from Pynite import FEModel3D

    xs = sorted({span[0], span[1], *[s for s, _ in springs]})
    points = [a + (b - a) * i / sub for a, b in zip(xs, xs[1:]) for i in range(sub)] + [xs[-1]]
    model = FEModel3D()
    model.add_material("M", 1.0, 0.4, 0.3, 0.0)
    model.add_section("S", rigidity, 1.0, 1.0, 1.0)
    for i, x in enumerate(points):
        model.add_node(f"N{i}", x, 0, 0)
        model.def_support(f"N{i}", False, True, True, True, True, True)
    q = force / (span[1] - span[0])
    for i in range(len(points) - 1):
        model.add_member(f"B{i}", f"N{i}", f"N{i + 1}", "M", "S")
        model.add_member_dist_load(f"B{i}", "Fx", q, q)
    for s, k in springs:
        model.def_support_spring(f"N{min(range(len(points)), key=lambda i: abs(points[i] - s))}", "DX", k)
    model.analyze()
    return max(model.nodes[f"N{i}"].DX["Combo 1"] for i in range(len(points)))


def diaphragm_rows(m, doc, annex):
    """🥞️ Rigid or flexible floor diaphragm (EN 1998-1 4.3.1(4)) per plan direction: the displacement ratio of the PyNite shear-beam analogy against 1.10. The shear distribution that follows the classification is the bracing case M-21."""
    g_t = min((w["diaphragmStiffnessNPerM"] for w in doc["walls"] if w["diaphragmStiffnessNPerM"] > 0), default=None)
    if g_t is None:
        return []
    ends = {}
    for w in doc["walls"]:
        a = math.radians(w["planAngleDeg"])
        ends[w["id"]] = ((w["planXM"], w["planYM"]), (w["planXM"] + w["lengthM"] * math.cos(a), w["planYM"] + w["lengthM"] * math.sin(a)))
    xs = [p[0] for pair in ends.values() for p in pair]
    ys = [p[1] for pair in ends.values() for p in pair]
    rows = []
    for axis in ("x", "y"):
        bracing = [w for w in doc["walls"] if m.norm(w["wallType"]) != "nonloadbearing" and (("x" if abs(ends[w["id"]][1][0] - ends[w["id"]][0][0]) >= abs(ends[w["id"]][1][1] - ends[w["id"]][0][1]) else "y") == axis)]
        if len(bracing) < 2:
            continue
        span, along = ((min(ys), max(ys)), (min(xs), max(xs))) if axis == "x" else ((min(xs), max(xs)), (min(ys), max(ys)))
        depth = max(along[1] - along[0], 1e-3)
        springs, cites = [], ids("m95.diaphragm-ratio", "k-e")
        for w in bracing:
            cites += [n for n in strength_cites(m, w, annex) if ".m0" not in n]
            material = MATERIALS[m.norm(w["unitMaterial"])]
            group = int(str(w["unitGroup"])[-1])
            mortar = {"generalpurpose": "gp", "thinlayer": "tl", "lightweight": "lw"}[m.norm(w["mortarType"])]
            fb_n = w["fBPa"] / 1e6 * m.delta(w["unitHeightM"], min(w["unitWidthM"], w["unitLengthM"]))
            e = K_E[annex] * m.f_k_mpa(annex, material, group, mortar, fb_n, (w["mortarStrengthPa"] or 0) / 1e6) * 1e6
            l, t, h = max(w["lengthM"], 1e-3), max(w["thicknessM"], 1e-3), max(w["heightM"], 1e-3)
            a, b = ends[w["id"]]
            springs.append((0.5 * (a[1] + b[1]) if axis == "x" else 0.5 * (a[0] + b[0]), 1 / (h ** 3 / (e * t * l ** 3) + 1.2 * h / (0.4 * e * t * l))))
        total_k = sum(k for _, k in springs)
        ratio = 1.0 if span[1] - span[0] < 1e-6 else shear_beam(span, g_t * depth, springs) * total_k
        rows.append((f"en1996.9.3.diaphragm.{axis}", ratio / RIGID_RATIO, cites))
    return rows


def sound_part(doc):
    """🚫️ The document without the walls and chases that hold an entry outside its bound, and the ids of these walls: no formula is evaluated for them, and without all walls no diaphragm is classified."""
    keys = [check.removeprefix("en1996.input.").split(".", 1)[1] for check in refused_rows(doc)]
    refused = {key.split(".")[0] for key in keys if not key.startswith("chases.")}
    chases = {key.split(".")[1] for key in keys if key.startswith("chases.")}
    keep = lambda rows: [row for row in rows or [] if row["wallId"] not in refused]
    part = {**doc, "walls": [wall for wall in doc["walls"] if wall["id"] not in refused], "chases": [c for c in keep(doc.get("chases")) if c["id"] not in chases], "movementJoints": keep(doc.get("movementJoints"))}
    return part, refused


def refused_rows(doc):
    """🚫️ Entries below a bound of 0 and counts above their maximum the snapshot schema states for the walls, their rows and the chases: each is a failing row under its field name."""
    definitions = json.loads((HERE.parents[1] / "🧬️schema" / "📸️snapshot" / "🔣️.json").read_text(encoding="utf8"))["$defs"]

    def walk(name, row, key):
        for field, rule in definitions[name]["properties"].items():
            value = row.get(field)
            if rule.get("type") == "number" and value is not None:
                if value <= 0 if rule.get("exclusiveMinimum") == 0 else value < 0 and rule.get("minimum") == 0:
                    yield f"en1996.input.{field}.{key}"
            elif rule.get("type") == "integer" and value is not None:
                if value > rule.get("maximum", value):
                    yield f"en1996.input.{field}.{key}"
            elif rule.get("type") == "array" and "$ref" in rule.get("items", {}):
                for item in value or []:
                    yield from walk(rule["items"]["$ref"].rsplit("/", 1)[-1], item, f"{key}.{field}.{item['id']}")

    for wall in doc["walls"]:
        yield from walk("MasonryWall", wall, wall["id"])
    for chase in doc.get("chases") or []:
        yield from walk("WallChase", chase, f"chases.{chase['id']}")


def open_rows(doc, refused):
    """🕳️ Entries of 0 that remove a demand and may be meant or forgotten (EN 1990 6.1 and 4.1.1 ask for every relevant action), eccentric tendons, whose moment no check carries, vertical steel without a bar diameter and in-plane shear without a load case, whose axial force is unknown: each leaves an open row without a utilisation."""
    for wall in doc["walls"]:
        w, bearing = wall["id"], wall["wallType"] != "NonLoadBearing"
        zero = [(f"{key}.{w}", bool(wall["loadCases"]) and wall[key] == 0) for key in ("eccentricityTopM", "eccentricityBottomM")]
        zero.append((f"supportSides.{w}", wall["supportSides"] < 2 and any(lc["qPWindPa"] * lc["cPe"] or lc["hKEarthN"] for lc in wall["loadCases"])))
        zero.append((f"inPlaneShearN.{w}", wall["inPlaneMomentNm"] != 0 and wall["inPlaneShearN"] == 0))
        zero += [(f"forceN.{w}.prestress.{p['id']}", p["forceN"] == 0) for p in wall.get("prestress") or []]
        zero += [(f"eccentricityM.{w}.prestress.{p['id']}", p["eccentricityM"] != 0 and p["forceN"] != 0) for p in wall.get("prestress") or []]
        for lc in wall["loadCases"]:
            row = f"{w}.loadCases.{lc['id']}"
            zero += [
                (f"gKSlabN.{row}", bearing and lc["gKSlabN"] == 0),
                (f"qKImposedPa.{row}", bearing and lc["qKImposedPa"] == 0 and lc["qKSnowPa"] == 0),
                (f"qPWindPa.{row}", lc["cPe"] != 0 and lc["qPWindPa"] == 0),
            ]
            zero += [(f"forceN.{row}.concentrated.{c['id']}", c["forceN"] == 0) for c in lc["concentrated"]]
        yield from (f"en1996.input.{key}" for key, missing in zero if missing)
        if w in refused:
            continue
        if wall["reinforced"] and wall["asVerticalM2"] > 0 and wall["fYdPa"] > 0 and wall["thicknessM"] > wall["coverM"] and effective_depth(wall) is None:
            yield f"en1996.m-40.input.{w}"
        in_plane = wall["inPlaneShearN"] != 0 or wall["inPlaneMomentNm"] != 0
        if in_plane and not wall["loadCases"] or wall["wallType"] == "Shear" and not in_plane:
            yield f"en1996.m-20.input.{w}.inplane"
    if not refused and all(wall["diaphragmStiffnessNPerM"] == 0 for wall in doc["walls"]):
        turns = [abs(math.sin(math.radians(wall["planAngleDeg"]))) > abs(math.cos(math.radians(wall["planAngleDeg"]))) for wall in doc["walls"] if wall["wallType"] != "NonLoadBearing"]
        if max(turns.count(True), turns.count(False)) > 1:
            yield "en1996.input.diaphragmStiffnessNPerM.building"


LOAD_ROWS = ("6.1.2.compression", "3.simplified", "m-15.pier-compression", "m-51.anchor", "m-50.tie-force", "m-44.compression", "m-34.n-min", "m-34.n-max")


def unloaded_rows(m, doc):
    """⏳️ Walls without load cases: every row that rests on a load is open; an empty list fails for a load-bearing or shear wall, and for another wall it is open only when one of its rows needs a load."""
    for wall in doc["walls"]:
        if wall["loadCases"]:
            continue
        w, kind = wall["id"], wall["wallType"]
        ties = {name: [tie for tie in wall["ties"] if tie["kind"] == name] for name in ("WallTie", "Anchor", "RingTie")}
        deep = [bar for bar in wall["bars"] if bar["kind"] == "DeepBeam"]
        in_plane, depth = wall["inPlaneShearN"] != 0 or wall["inPlaneMomentNm"] != 0, effective_depth(wall)
        buried = wall["isBasement"] and wall["soilHeightM"] > 0
        keys = [f"m-15.pier-compression.{w}.piers.{pier['id']}" for pier in wall["piers"]]
        keys += [f"m-44.compression.{w}.prestress.{tendon['id']}" for tendon in wall["prestress"]]
        if ties["WallTie"]:
            keys.append(f"m-50.tie-force.{w}.ties.{min(ties['WallTie'], key=lambda tie: tie['capacityN'])['id']}.cavity")
        if ties["Anchor"] or ties["RingTie"]:
            keys.append(f"m-51.anchor.{w}.ties.{(ties['Anchor'] or ties['RingTie'])[0]['id']}.anchor")
        if deep and wall["inPlaneMomentNm"] != 0 and wall["fYdPa"] > 0:
            keys += [f"m-42.m-rd-n.{w}.bars.{deep[0]['id']}.{suffix}" for suffix in ("deep", "deep.max-n")]
        if wall["reinforced"] and wall["asVerticalM2"] > 0 and wall["fYdPa"] > 0 and depth is not None and depth > 0:
            keys.append(f"m-40.m-rd.{w}")
        if wall["isothermDepthM"] > 0:
            keys.append(f"m-91.n-rd-fi.{w}.isotherm")
        if buried:
            keys += [f"m-34.n-min.{w}.soil", f"m-34.n-max.{w}.soil"]
        if kind == "Shear" and wall["inPlaneShearN"] != 0:
            keys += [f"m-82.lc-min.{w}.simplified-shear", f"m-82.v-rd.{w}.simplified-shear"]
        waiting = bool(keys) or in_plane
        if kind != "NonLoadBearing":
            keys += [f"m-80.span.{w}.simplified", f"m-80.imposed.{w}.simplified"]
        if buried:
            keys.append(f"3.basement.{w}")
        yield from ((f"en1996.{key}", "unverifiedBasis") for key in keys)
        yield f"en1996.3.simplified.{w}", "unverifiedBasis" if simplified_applies(m, doc, wall) else "notApplicable"
        yield f"en1996.loads.empty.{w}", "fail" if kind != "NonLoadBearing" else "unverifiedBasis" if waiting else "notApplicable"


def evaluate(doc):
    m = base()
    whole, (doc, refused) = doc, sound_part(doc)
    annex = m.norm(doc.get("annex", "de"))
    cls = int(str(doc.get("masonryClass", "class1"))[-1])
    families = {"compression": "en1996.6.1.2.compression.", "mid": "en1996.6.1.2.compression.mid.", "slenderness": "en1996.5.5.1.slenderness.", "simplified": "en1996.3.simplified."}
    rows, outside, snapshot = [], set(), m.snapshot(doc)
    for wall in doc["walls"]:
        cites = family_cites(m, doc, wall, annex, cls)
        found = [(prefix + wall["id"], snapshot[wall["id"]][key], cites[key]) for key, prefix in families.items() if key in snapshot[wall["id"]]]
        found += wall_rows(m, doc, wall, annex, cls) + member_rows(m, doc, wall, annex, cls)
        rows += [row for row in found if wall["loadCases"] or not row[0].startswith(tuple(f"en1996.{key}." for key in LOAD_ROWS))]
        if wall["loadCases"] and not simplified_applies(m, doc, wall):
            outside.add(families["simplified"] + wall["id"])
    rows += detail_rows(m, doc, annex) + ([] if refused else diaphragm_rows(m, doc, annex))
    unknown, rows = [check for check, u, _ in rows if u is None], [row for row in rows if row[1] is not None]
    uncompared = [*((check, "unverifiedBasis") for check in unknown), *entered_rows(m, doc), *unloaded_rows(m, doc), *((check, "fail") for check in refused_rows(whole)), *((check, "unverifiedBasis") for check in open_rows(whole, refused))]
    return [{"id": check, "utilization": 0.0 if check in outside else u, "status": "notApplicable" if check in outside else verdict(m, check, u, cites, annex), "ndps": sorted(set(cites))} for check, u, cites in rows] + [{"id": check, "utilization": 1.0 if status == "fail" else 0.0, "status": status, "ndps": []} for check, status in uncompared]


def uncited_passes(folder):
    """🔖️ Rows of the named documents that show a pass without a registry row behind their limit."""
    documents = [(path.parent.name, evaluate(json.loads(path.read_text(encoding="utf8")))) for path in sorted(folder.glob("*/🔣️.json"))]
    return [(name, row["id"]) for name, rows in documents for row in rows if row["status"] == "pass" and not row["ndps"]]


def broken_promises(folder):
    """🏷️ Documents whose name does not keep its word: a `-pass` document with a failing row or a `-fail` document without one; at least one of each kind must exist."""
    broken, kinds = {}, set()
    for path in sorted(folder.glob("*/🔣️.json")):
        kind = path.parent.name.rsplit("-", 1)[-1]
        if kind in ("pass", "fail"):
            kinds.add(kind)
            failing = [row["id"] for row in evaluate(json.loads(path.read_text(encoding="utf8"))) if row["status"] == "fail"]
            if bool(failing) != (kind == "fail"):
                broken[path.parent.name] = failing
    assert kinds == {"pass", "fail"}, f"no named documents of both kinds in {folder}: {kinds}"
    return broken


def self_check():
    """🧪 Z of the net wall section against sectionproperties, the wind midspan moment against PyNite, the bearing factor bound against scipy.optimize."""
    from Pynite import FEModel3D
    from scipy.optimize import minimize_scalar
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import rectangular_section

    t, length, h, w = 0.365, 4.2, 2.75, 1.2e3
    geometry = rectangular_section(d=t, b=length)
    geometry.create_mesh(mesh_sizes=[0.01])
    section = Section(geometry)
    section.calculate_geometric_properties()
    z_ref = section.get_z()[0]
    model = FEModel3D()
    model.add_material("W", 1e9, 4e8, 0.2, 1800)
    for name, x in (("A", 0.0), ("B", h)):
        model.add_node(name, x, 0, 0)
    model.add_section("Sec", 0.01, 1e-4, 1e-4, 1e-6)
    model.add_member("M", "A", "B", "W", "Sec")
    model.def_support("A", True, True, True, True, False, False)
    model.def_support("B", False, True, True, False, False, False)
    model.add_member_dist_load("M", "Fy", -w * length, -w * length)
    model.analyze()
    m_ref = max(abs(model.members["M"].max_moment("Mz")), abs(model.members["M"].min_moment("Mz")))
    beta_max = -minimize_scalar(lambda a: -min((1 + 0.3 * a / h) * (1.5 - 1.1 * 0.1), 1.25 + a / (2 * h), 1.5), bounds=(0, 3 * h), method="bounded").fun
    results = {"Z_ratio": (length * t * t / 6) / z_ref, "wind_moment_ratio": (w * length * h * h / 8) / m_ref, "beta_cap": beta_max}
    assert abs(results["Z_ratio"] - 1) < 1e-9 and abs(results["wind_moment_ratio"] - 1) < 1e-3 and abs(beta_max - 1.5) < 1e-6, results
    named = HERE.parents[1] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"
    broken, uncited = broken_promises(named), uncited_passes(named)
    assert not broken and not uncited, (broken, uncited)
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="EN 1996 check-outcome oracle: one snapshot as JSON on stdin or from a file.", allow_abbrev=False)
    parser.add_argument("path", nargs="?", help="snapshot file; stdin without it")
    parser.add_argument("--json", action="store_true", help="print the checks as JSON (default)")
    parser.add_argument("--self-check", action="store_true", help="compare the wall formulas with third-party libraries and the named documents with their names instead of reading a snapshot")
    args = parser.parse_args()
    if args.self_check:
        print(json.dumps(self_check()))
    else:
        text = pathlib.Path(args.path).read_text(encoding="utf8") if args.path else sys.stdin.read()
        print(json.dumps({"checks": evaluate(json.loads(text))}, ensure_ascii=False))
