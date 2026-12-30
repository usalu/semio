"""🚦️ Independent EN 1995 document oracle for the check-outcome case: a committed snapshot (JSON on stdin or a path) to the utilisation of every check family of the spec-trace `check` rows (`--json`, default: `{"checks":[{"id","utilization"}]}`; `--self-check`: rectangle section constants against `sectionproperties`, the buckling factor k_c against `scipy.optimize.brentq`, the simple-beam deflection against PyNite). It wraps `../⚖️compliance/🐍️.py` (members 6.1.x, 6.3.x, 7.2, 7.3, fire, bridges, connections 8.x, floors) and adds the document's design cases (`cases`, id `en1995.t-nn.<outcome>.<case id>`): T-14 biaxial bending, T-18 net section (5.2), T-30 tapered edge at the governing section of the moment line (6.38, 6.39, both edge states, `l` and `load_case` required), T-31 apex bending (6.41), T-32 apex tension perpendicular (6.50), T-33 apex reinforcement force, T-45 notch shear (6.60) and T-46 reinforced notch force (NA-DE NCI). Typed tapers and cut-outs run the same formulas under every ultimate combination of their member. Rows without a utilisation (unknown strength class) are dropped, as the Rust reports them not applicable. Written from EN 1995-1-1 and DIN EN 1995-1-1/NA, not from the Rust."""

import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
BASE_PATH = HERE.parent / "⚖️compliance" / "🐍️.py"


def base():
    spec = importlib.util.spec_from_file_location("en1995_compliance", BASE_PATH)
    module = importlib.util.module_from_spec(spec)
    sys.modules["en1995_compliance"] = module
    spec.loader.exec_module(module)
    count_reads(module)
    return module


UNVERIFIED_READS = ("t-97.", "t-122.prestress_min.", "t-122.friction.", "t-122.plate_bearing.", "6.1.6.bending.", "6.1.7.shear.", "6.2.3.tension.", "6.3.2.compression.", "6.3.2.c.combined.", "6.1.5.c90.", "7.2.winst.", "7.2.wfin.", "7.3.f1.", "7.3.stiffness.", "7.3.velocity.", "t-63.f1.", "1-2.4.fire.", "1-2.4.fire-axial.", "7.2.floor-creep.", ".johansen.", "2.uls.bending.", "2.a.fatigue.", "2.b.avert.", "2.b.ahor.", "2.sls.deflection.", "6.5.2.notch-na.", ".8.spacing.")
READS = [0]


class CountingDict(dict):
    def __getitem__(self, key):
        READS[0] += 1
        return super().__getitem__(key)


def count_reads(module):
    """🔎 Counts every k_mod and k_def read and every ψ₂ read by category: the registry rows `ndp.en1995.kmod.*`, `ndp.en1995.kdef.*` and `ndp.en1990.psi.*` are unverified (no independent source), so a check that reads them ends in `UnverifiedBasis`."""
    original = module.k_mod

    def counted(*args, **kwargs):
        READS[0] += 1
        return original(*args, **kwargs)

    module.k_mod = counted
    module.K_DEF_PRODUCT = CountingDict(module.K_DEF_PRODUCT)
    entered = module.case_psi_2

    def from_category(case):
        READS[0] += "category" in case["text"]
        return entered(case)

    module.case_psi_2 = from_category


def kp(alpha, hr):
    t = math.tan(alpha)
    return 0.2 * t + (0.25 - 1.5 * t + 2.6 * t * t) * hr + (2.1 * t - 4.0 * t * t) * hr * hr


def gamma_method(n, slip):
    """🧩 Annex B of a two or three part mechanically jointed beam (part 2 is the web, gamma_2 = 1; parts 1 and 3 are connected with the spacing s_i and the slip modulus `slip` per row, span l): the gamma factors, the distances a_i and (EI)_ef, written from the clause formulas."""
    parts = [(n["a1"], n["i1"], n["e1"], n["h1"], n["s1"]), (n["a2"], n["i2"], n["e2"], n["h2"], 1.0)]
    if "a3" in n:
        parts.append((n["a3"], n["i3"], n["e3"], n["h3"], n["s3"]))
    gamma = [1.0 / (1.0 + math.pi ** 2 * e * a * s / (slip * n["l"] ** 2)) if i != 1 else 1.0 for i, (a, _, e, _, s) in enumerate(parts)]
    ea = [g * e * a for g, (a, _, e, _, _) in zip(gamma, parts)]
    a2 = (ea[0] * (parts[0][3] + parts[1][3]) - (ea[2] * (parts[1][3] + parts[2][3]) if len(parts) == 3 else 0.0)) / (2.0 * sum(ea))
    dist = [(parts[0][3] + parts[1][3]) / 2.0 - a2, a2] + ([(parts[1][3] + parts[2][3]) / 2.0 + a2] if len(parts) == 3 else [])
    ei = sum(e * i + g * e * a * d * d for g, (a, i, e, _, _), d in zip(gamma, parts, dist))
    return parts, gamma, dist, ei


def jointed_rows(n):
    """🧩 `fibre_<i>`, `web_shear`, `fastener_<i>` and `deflection` outcomes of T-90 (Annex B: sigma_i = gamma_i E_i a_i M / (EI)_ef, sigma_m,i = 0.5 E_i h_i M / (EI)_ef, B.3 summation per part, F_i = gamma_i E_i A_i a_i s_i V / (EI)_ef, tau_2 = (gamma_3 E_3 A_3 a_3 / b_2 + 0.5 E_2 (h_2 / 2 + a_2)^2) V / (EI)_ef, the stresses with the worse of K and K_u = 2/3 K, w = 5 q l^4 / (384 (EI)_ef) against l / 300)."""
    parts, gamma, dist, ei = gamma_method(n, n["k"])
    m, v, out = n["m_d"], n["v_d"], {}
    for i, (a, _, e, h, s) in enumerate(parts):
        if i != 1 and f"r_d{i + 1}" in n:
            out[f"fastener_{i + 1}"] = abs(gamma[i] * e * a * dist[i] * s * v / ei) / n[f"r_d{i + 1}"]
    for slip in (n["k"], 2.0 * n["k"] / 3.0):
        _, soft, arm, stiffness = gamma_method(n, slip)
        for i, (a, _, e, h, _) in enumerate(parts):
            if f"fd_a{i + 1}" in n and a > 0.0:
                used = abs(soft[i] * e * arm[i] * m / stiffness) / n[f"fd_a{i + 1}"] + abs(0.5 * e * h * m / stiffness) / n.get(f"fd_m{i + 1}", math.inf)
                out[f"fibre_{i + 1}"] = max(out.get(f"fibre_{i + 1}", 0.0), used)
        if "fv_d_2" in n:
            flange = soft[2] * parts[2][2] * parts[2][0] * arm[2] * parts[1][3] / parts[1][0] if len(parts) == 3 else 0.0
            out["web_shear"] = max(out.get("web_shear", 0.0), (flange + 0.5 * parts[1][2] * (parts[1][3] / 2.0 + arm[1]) ** 2) * v / stiffness / n["fv_d_2"])
    if "q_d" in n:
        out["deflection"] = 5.0 * n["q_d"] * n["l"] ** 4 / (384.0 * ei) / (n["l"] / n["limit_divisor"])
    return out


def stabilising_load(o, annex, n_braced, n_d, length_m):
    """🪢 q_d = k_l n N_d / (k_f3 l) in N/m with k_l = min(1, sqrt(15 / l)) (EN 1995-1-1 9.2.5.3(1), Expressions 9.37, 9.38; the 15 m and k_f3 are registry rows)."""
    return min(1.0, math.sqrt(o.ndp("bracing.kl-reference-length", annex) / length_m)) * n_braced * n_d / (o.ndp("bracing.stabilising-divisor", annex) * length_m)


def entity_rows(doc, o):
    """🧱 Utilisations of the typed diaphragms (T-94: wall racking by method A or B 9.2.4, hold-down F h / b, diaphragm shear flow F_d / l 9.2.3), trusses (T-95: q_d against the bracing capacity) and bracings (T-96: sum F_d = q_d l against the resistance and F / k_br against l / divisor) as `en1995.t-9x.<outcome>.<collection>:<id>:T-9x`."""
    annex = o.annex_of(doc)
    rows = []
    usable = lambda collection: [row for row in doc.get(collection) or [] if not o.lacking(row, o.ENTITY_INPUTS[collection](row))]
    for d in usable("diaphragms"):
        name, key = d["id"], f"diaphragms:{d['id']}:T-94"
        if d["kind"] == "wall":
            if min(d["panelWidthM"], d["wallHeightM"], d["fastenerSpacingM"]) <= 0 or d["panels"] == 0:
                continue
            b, h, spacing = d["panelWidthM"] * 1e3, d["wallHeightM"] * 1e3, d["fastenerSpacingM"] * 1e3
            c_i = 1.0 if b >= h / 2.0 else b / (h / 2.0)
            k = 1.0 if d["method"] == "method-a" else math.prod(o.ndp(f"diaphragm.method-b-k-{x}", annex) for x in ("d", "q", "n", "op"))
            resistance = k * d["panels"] * d["fastenerCapacityN"] * b * c_i / spacing
            rows.append({"id": f"en1995.t-94.racking.{key}", "utilization": d["shearEdN"] / resistance, "reads": True})
            if d["holdDownN"] > 0:
                rows.append({"id": f"en1995.t-94.hold_down.{key}", "utilization": max(d["shearEdN"] * h / b, 0.0) / d["holdDownN"], "reads": False})
        elif d["diaphragmLengthM"] > 0 and d["shearResistanceNPerM"] > 0:
            rows.append({"id": f"en1995.t-94.diaphragm_shear.{key}", "utilization": d["diaphragmForceN"] / (d["diaphragmLengthM"] * 1e3) / (d["shearResistanceNPerM"] / 1e3), "reads": False})
    for t in usable("trusses"):
        if min(t["spanM"], t["heightM"], t["restraintLengthM"]) > 0 and t["bays"] >= 2 and t["bracingCapacityNPerM"] > 0:
            q_d = stabilising_load(o, annex, 1.0, t["chordForceN"], t["restraintLengthM"])
            rows.append({"id": f"en1995.t-95.bracing_capacity.trusses:{t['id']}:T-95", "utilization": q_d / t["bracingCapacityNPerM"], "reads": True})
    for b in usable("bracings"):
        if b["lengthM"] > 0 and b["stabilisedCount"] > 0 and b["stiffnessNPerM"] > 0 and any(m["id"] == b["memberId"] for m in doc["members"]):
            force = stabilising_load(o, annex, b["stabilisedCount"], max(b["compressionForceN"], o.stabilised_compression(doc, b)), b["lengthM"]) * b["lengthM"]
            key = f"bracings:{b['id']}:T-96"
            rows.append({"id": f"en1995.t-96.bracing_force.{key}", "utilization": force / b["resistanceN"], "reads": True})
            rows.append({"id": f"en1995.t-96.bracing_deflection.{key}", "utilization": force / (b["stiffnessNPerM"] / 1e3) / (b["lengthM"] * 1e3 / o.ndp("bracing.deflection-limit-divisor", annex)), "reads": True})
    return rows


def layered_bending(o, layers, e, span, moment):
    """🧇️ The largest bending stress (N/mm²) of the lengthwise layers of a panel strip of 1 mm width (mm, N mm): the layers are joined by the rolling shear of the cross layers and the deflection is one half sine, so the axial displacements follow from one linear system."""
    import numpy as np

    wave = math.pi / span
    level, stiff, cross = 0.0, [], []
    for thickness, lengthwise in layers:
        if lengthwise:
            stiff.append((level + thickness / 2, thickness))
            cross.append(0.0)
        elif cross:
            cross[-1] += thickness
        level += thickness
    size = len(stiff)
    matrix, load = np.zeros((size, size)), np.zeros(size)
    centre = sum(z * t for z, t in stiff) / sum(t for _, t in stiff)
    for i, (_, thickness) in enumerate(stiff):
        matrix[i, i] += e * thickness * wave ** 2
    for i in range(size - 1):
        shear = o.ndp("clt.rolling-shear-modulus", "en") / cross[i] if cross[i] else 1e12
        matrix[np.ix_((i, i + 1), (i, i + 1))] += shear * np.array([[1, -1], [-1, 1]])
        load[[i, i + 1]] += shear * wave * (stiff[i + 1][0] - stiff[i][0]) * np.array([-1, 1])
    axial = np.linalg.solve(matrix, load) * wave * e
    carried = sum(e * wave ** 2 * t ** 3 / 12 + n * t * (z - centre) for n, (z, t) in zip(axial, stiff))
    return max(moment / carried * (abs(n) + e * wave ** 2 * t / 2) for n, (_, t) in zip(axial, stiff))


def panel_rows(doc, o):
    """🧇️ The bending of the CLT panels at normal temperature (T-97) and of their residual lengthwise layers in fire (T-107)."""
    annex, rows = o.annex_of(doc), []
    for p in doc.get("panels") or []:
        row = o.props(p["strengthClass"])
        if row is None or o.lacking(p, o.ENTITY_INPUTS["panels"](p)) or any(layer["thicknessM"] <= 0 for layer in p["layers"]):
            continue
        layers = [(layer["thicknessM"] * 1e3, layer["orientation"] == "longitudinal") for layer in p["layers"]]
        moment = p["loadPa"] * p["spanM"] ** 2 / 8
        base_case = {"annex": annex, "num": {"sc": p["serviceClass"]}, "text": {"duration": p["loadDuration"]}}
        capacity = o._kmod(base_case, row) * row["fm"] / o.MPA / o.gamma_m(annex, "clt")
        key = f"panels:{p['id']}"
        rows.append({"id": f"en1995.t-97.bending.{key}:T-97", "utilization": layered_bending(o, layers, row["e0"] / o.MPA, p["spanM"] * 1e3, moment) / capacity, "reads": True})
        if o.num(p, "fireDurationS") > 0:
            n = {"n_layers": len(layers), "t_req": p["fireDurationS"] / 60, "m_fi": o.ndp("panel.fire-load-ratio", annex) * moment, "fall_off": 1.0}
            for i, (thickness, lengthwise) in enumerate(layers, 1):
                n.update({f"t{i}": thickness, f"o{i}": float(lengthwise)})
            burnt = o.cat_t107({"annex": annex, "num": n, "text": {"class": p["strengthClass"]}})
            rows.append({"id": f"en1995.t-107.fire_resistance.{key}:T-107", "utilization": burnt.get("fire_resistance", 9.99), "reads": True})
    return rows


def pattern_rows(doc, o):
    """🔩️ The fastener patterns: as many fasteners as the connection declares and, for bolts, the spacings a1, a2, a3t and a4c of Table 8.4 (T-74)."""
    rows, connections = [], {c["id"]: c for c in doc.get("connections") or []}
    for f in doc.get("fasteners") or []:
        c = connections.get(f["connectionId"])
        if c is None or not any(m["id"] == f["memberId"] for m in doc["members"]):
            continue
        points = [(p["xM"], p["yM"]) for p in f.get("positions") or []] or [(f["endDistanceM"] + i * f["spacingParallelM"], f["edgeDistanceM"] + j * f["spacingPerpendicularM"]) for j in range(f["lines"]) for i in range(f["columns"])]
        if len(points) != c["number"]:
            rows.append({"id": f"en1995.integrity.pattern-count.{f['id']}", "utilization": 1.0, "status": "fail"})
        entered = o.load_angle(c)
        if entered is not None and abs(entered - abs(math.degrees(o.num(f, "loadAngleRad")))) > 1e-6:
            rows.append({"id": f"en1995.scope.angle.fasteners.{f['id']}", "utilization": 0.0, "status": "unverifiedBasis"})
        if c["fastenerType"] != "bolt":
            continue
        gaps = lambda values: [b - a for a, b in zip(sorted(set(values)), sorted(set(values))[1:]) if b - a > 5e-4]
        n = {"d": c["diameterM"] * 1e3, "alpha_deg": math.degrees(o.num(f, "loadAngleRad")), "a3t": min(x for x, _ in points) * 1e3, "a4c": min(y for _, y in points) * 1e3}
        n.update({"a4t": n["a4c"]} if n["alpha_deg"] > 0 else {})
        n.update({key: min(found) * 1e3 for key, found in (("a1", gaps([x for x, _ in points])), ("a2", gaps([y for _, y in points]))) if found})
        rows += [{"id": f"en1995.t-74.{key}.fasteners:{f['id']}:T-74", "utilization": value, "reads": True} for key, value in o.cat_t74({"num": n}).items()]
    return rows


def case_outcomes(o, annex, entry, n, t):
    """🗂️ The utilisations `{outcome: value}` of one design case (N, mm, N/mm2); empty for an unknown strength class or an entry without an independent formula."""
    case = {"annex": annex, "num": n, "text": t}
    row = o.props(t.get("class", ""))
    out = {}
    if row is None:
        return out
    fd = lambda fk: o._fd(case, row, fk) / o.MPA
    prod = row["product"]
    rods = lambda: n["n_rods"] * n["r_ax_k"] * o._kmod(case, row) / o.most(n, "gamma_m_conn", 1.0 if t.get("situation") == "accidental" else 1.3)
    if entry == "T-14":
        out.update(o.cat_t14(case))
    elif entry == "T-61":
        out.update(o.cat_t61(case))
    elif entry == "T-18":
        holes = n["hole_d"] * n["hole_count"]
        a_net = n["b"] * n["h"] - holes * n["b"]
        if a_net <= 0:
            return out
        out["net_section"] = n["n_t"] / a_net / (o._tension_factor(case, row) * fd(row["ft0"]))
        if "hole_d" in n:
            out["hole_limit"] = n["hole_d"] / (0.15 * n["h"])
    elif entry == "T-30":
        _, out["tapered_edge"], out["parallel_edge"] = o._taper_governing(case)
        out["taper_angle"] = n["alpha_deg"] / 10.0
    elif entry == "T-31":
        out.update(o.cat_t31(case))
    elif entry in ("T-32", "T-33"):
        alpha = math.radians(n["alpha_ap_deg"])
        hr = n["h_ap"] / (n["r_in"] + 0.5 * n["h_ap"]) if n["r_in"] > 0 else 0.0
        if kp(alpha, hr) <= 0:
            return out
        sd = max(kp(alpha, hr), kp(0.0, hr)) * 6 * n["m_ap"] / (n["b"] * n["h_ap"] ** 2)
        if entry == "T-32":
            cambered = t["shape"] == "pitched_cambered"
            if cambered and not hr:
                return out
            volume = min(o.most(n, "v_apex", o._apex_zone(n)), 2 / 3 * n["v_beam"])
            capacity = (1.7 if cambered else 1.4) * o.k_vol(prod, volume) * fd(row["ft90"])
            out["apex_tension90"] = sd / capacity
            if "tau_d" in n:
                out["apex_shear_tension"] = n["tau_d"] / fd(row["fv"]) + sd / capacity
        else:
            out["apex_reinforcement"] = sd * n["b"] * n["h_ap"] / rods()
    elif entry == "T-90":
        out.update(jointed_rows(n))
    elif entry == "T-45":
        out["notch_shear"] = o.cat_t45(case)["notch_shear"]
    elif entry == "T-46":
        alpha = n["h_ef"] / n["h"]
        if not 0 < alpha <= 1:
            return out
        out["notch_reinforcement"] = 1.3 * n["v_d"] * (3 * (1 - alpha) ** 2 - 2 * (1 - alpha) ** 3) / rods()
    return out


def judged(row, name):
    """🚧️ A row with the status that its outcome has beside the utilisation: the taper angle has no limit in the standard and is information up to the 10° of the beam model and undecided above, where the edge stresses of the same case do not pass either; the deflection of T-90 reads the unverified divisor."""
    if name == "taper_angle":
        return dict(row, status="unverifiedBasis") if row["utilization"] > 1 else dict(row, status="info", utilization=0.0)
    return dict(row, reads=row["reads"] or name == "deflection")


def case_rows(doc, o):
    """🗂️ Design cases to `en1995.<entry>.<outcome>.<case id>` utilisations; a case without a required input gives the one row that names it."""
    annex = o.annex_of(doc)
    rows = []
    for item in doc.get("cases") or []:
        reads = READS[0]
        n = {x["id"]: x["value"] for x in item.get("numbers", [])}
        t = {x["id"]: x["value"] for x in item.get("texts", [])}
        below = [key for key, value in n.items() if not value >= 0 or math.isinf(value)]
        if below:
            rows += [{"id": f"en1995.{item['entryId'].lower()}.input.{key}.{item['id']}", "utilization": 1.0, "status": "fail"} for key in below]
            continue
        refused = o.case_refuses(n)
        if refused:
            rows += [{"id": f"case.{item['entryId'].lower()}.input.{item['id']}.{key}", "utilization": 1.0, "status": "fail"} for key in refused]
            continue
        if o.case_lacks(item["entryId"], n, t):
            rows.append({"id": f"en1995.{item['entryId'].lower()}.input.{item['id']}", "utilization": 0.0, "status": "unverifiedBasis"})
            continue
        values = case_outcomes(o, annex, item["entryId"], n, t)
        rows += [judged({"id": f"en1995.{item['entryId'].lower()}.{name}.{item['id']}", "utilization": value, "reads": READS[0] > reads}, name) for name, value in values.items()]
    return rows


LINES = {"simplySupported": ("udl_ss", "point_mid"), "cantilever": ("cantilever_udl", "cantilever_point"), "continuousTwoSpan": ("two_span_udl", "two_span_point")}


def moment_line(o, member, combo):
    """📈️ `(load case, point share)` of the moment line of one combination: the share of the midspan or tip load in the peak moment, from the loads or by statics from the forces; `None` when the forces are no line plus point load."""
    support = member.get("support", "simplySupported")
    udl, point = LINES[support]
    l = o.num(member, "spanM")
    if combo["m"] == 0:
        return (udl, 0.0) if l > 0 else None
    q, p = combo["q"], combo["f"]
    if q == 0 and p == 0:
        if l <= 0:
            return None
        names = {"simplySupported": "simply_supported", "cantilever": "cantilever", "continuousTwoSpan": "continuous_two_span"}
        q, p, _ = o._curve_t30_statics({"num": {"l": l, "m_d": abs(combo["m"]), "v_d": abs(combo["v"])}, "text": {"support": names[support]}}, [])
        slack = 1e-9 * (abs(combo["v"]) + abs(combo["m"]) / l)
        if q < -slack or p < -slack:
            return None
        q, p = max(q, 0.0), max(p, 0.0)
    if q * p < 0:
        return None
    of_q = abs(o.internals(member, {"qLineNPerM": q})["m"])
    of_p = abs(o.internals(member, {"fPointN": p})["m"])
    return (udl if of_q > 0 else point, of_p / (of_q + of_p))


def member_entity_rows(doc, o):
    """🪚️ Typed tapers (T-30 to T-33) and cut-outs (T-18, T-45, T-46) as `en1995.<entry>.<outcome>.<collection>:<id>:<entry>`: the design effects of every ultimate combination of the member, each with the k_mod of its own shortest action and γ_M = 1.0 in accidental combinations; the largest utilisation counts."""
    annex, members = o.annex_of(doc), {m["id"]: m for m in doc.get("members") or []}
    reliability_class, ab = int(str(doc["reliabilityClass"])[-1]), doc.get("ulsEquation") == "eq610ab"
    rows = []
    for collection in ("tapers", "cutouts"):
        for item in doc.get(collection) or []:
            member = members.get(item["memberId"])
            if member is None or o.props(member.get("strengthClass", "")) is None or o.lacking(member, o.MEMBER_SIZES) or member["serviceClass"] not in (1, 2, 3) or o.lacking(item, o.ENTITY_INPUTS[collection](item)):
                continue
            idle = dict(dict.fromkeys(o.FORCES, 0.0), kind="uls", rank=o.DURATIONS.index("medium"))
            best = {}
            for combo in o.ultimate(o.combinations(member, annex, reliability_class, ab)) or [idle]:
                for entry, n, t in entity_cases(o, collection, item, member, combo):
                    for name, value in case_outcomes(o, annex, entry, n, t).items():
                        key = f"en1995.{entry.lower()}.{name}.{collection}:{item['id']}:{entry}"
                        best[key] = max(best.get(key, 0.0), value)
            rows += [judged({"id": key, "utilization": value, "reads": True}, key.split(".")[2]) for key, value in best.items()]
    return rows


def entity_cases(o, collection, item, member, combo):
    """🧾️ The design cases of one typed taper or cut-out under one combination; a cut-out as deep as the member and rods without resistance have no defined utilisation and give no case."""
    b, h, l = (o.num(member, key) * 1e3 for key in ("bM", "hM", "spanM"))
    accidental = combo["kind"] == "acc"
    t = {"class": member["strengthClass"], "duration": o.DURATIONS[combo["rank"]], "situation": "accidental" if accidental else "persistent"}
    base = {"b": b, "h": h, "sc": o.service_class(member.get("serviceClass")), "gamma_m_conn": 1.0 if accidental else 1.3}
    if collection == "cutouts":
        depth = o.num(item, "depthM") * 1e3
        if item["kind"] == "hole":
            return [("T-18", dict(base, n_t=max(combo["nt"], 0.0), hole_d=o.num(item, "lengthM") * 1e3, hole_count=1.0, length=l * (2.0 if member.get("support") == "continuousTwoSpan" else 1.0)), t)]
        n = dict(base, v_d=abs(combo["v"]), h_ef=h - depth, x=o.num(item, "distanceM") * 1e3, incl=0.0, n_rods=o.num(item, "rods"), r_ax_k=o.num(item, "rodResistanceN"))
        plain = [("T-45", n, dict(t, side="support"))] if 0 < n["h_ef"] and item.get("face", "bottom") == "bottom" and o.num(item, "slope") == 0 else []
        return plain + ([("T-46", n, t)] if n["n_rods"] * n["r_ax_k"] > 0 and n["h_ef"] > 0 else [])
    line = moment_line(o, member, combo)
    if line is None:
        return []
    if item["kind"] == "single-tapered":
        return [("T-30", dict(base, m_d=abs(combo["m"]) * 1e3, alpha_deg=math.degrees(o.num(item, "taperAngleRad")), l=l, point_share=line[1]), dict(t, side=item["tensionSide"], load_case=line[0]))]
    whole = l * (2.0 if member.get("support") == "continuousTwoSpan" else 1.0)
    apex = abs(float(o._moment_line(line[0], line[1], whole, whole / 2.0))) * abs(combo["m"]) * 1e3
    h_ap = o.num(item, "apexDepthM") * 1e3
    alpha = 0.0 if item["kind"] == "curved" else math.degrees(o.num(item, "apexAngleRad"))
    n = dict(base, m_ap=apex, h_ap=h_ap, r_in=o.num(item, "innerRadiusM") * 1e3, t_lam=o.num(item, "lamellaThicknessM") * 1e3, alpha_ap_deg=alpha, v_beam=b * h_ap * whole, p_d=max(combo["q"], 0.0) / 1e3, tau_d=1.5 * abs(combo["v"]) / (b * h_ap), n_rods=o.num(item, "rods"), r_ax_k=o.num(item, "rodResistanceN"))
    shaped = dict(t, shape="pitched_cambered" if item["kind"] == "pitched-cambered" else "double_tapered")
    return [("T-31", n, t), ("T-32", n, shaped)] + ([("T-33", n, t)] if n["n_rods"] * n["r_ax_k"] > 0 else [])


def evaluate(doc):
    o = base()
    rows = [dict(r, reads=r.get("reads", False) or any(key in r["id"] for key in UNVERIFIED_READS)) for r in o.evaluate(doc)["checks"] if r["utilization"] is not None]
    rows += case_rows(doc, o) + member_entity_rows(doc, o) + entity_rows(doc, o) + pattern_rows(doc, o)
    known = {row["id"] for row in rows}
    return {"checks": rows + [row for row in panel_rows(doc, o) if row["id"] not in known]}


EXAMPLES = HERE.parents[1] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"


def names_kept():
    """🏷️ The number of committed examples; a name that ends in `-pass` promises no failing row and one in `-fail` at least one, every other name is refused."""
    paths = sorted(EXAMPLES.glob("*/🔣️.json"))
    for path in paths:
        name = path.parent.name
        failing = [row["id"] for row in evaluate(json.loads(path.read_text(encoding="utf-8")))["checks"] if row.get("status", "fail" if row["utilization"] > 1 else "") == "fail"]
        assert name.endswith(("-pass", "-fail")) and bool(failing) == name.endswith("-fail"), (name, failing)
    assert paths, EXAMPLES
    return len(paths)


def self_check():
    """📐 Rectangle constants, k_c and the beam deflection against the libraries."""
    from scipy.optimize import brentq
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import rectangular_section
    from Pynite import FEModel3D

    o = base()
    b, h = 0.2, 0.4
    section = Section(rectangular_section(d=h, b=b).create_mesh(mesh_sizes=[1e-4]))
    section.calculate_geometric_properties()
    zxx = section.get_z()[0]
    result = {"area": abs(b * h / section.get_area() - 1), "w_y": abs(b * h * h / 6 / zxx - 1)}
    assert max(result.values()) < 1e-9, result
    for lam in (0.5, 0.9, 1.6):
        kk = 0.5 * (1 + 0.2 * (lam - 0.3) + lam * lam)
        ours = o.k_c(lam, 0.2)
        root = brentq(lambda kc: (1 / kc - kk) ** 2 - (kk * kk - lam * lam), 1e-6, 1.0)
        result[f"k_c_{lam}"] = abs(ours - root)
        assert abs(ours - root) < 1e-9, (lam, ours, root)
    p = o.props("GL28h")
    member = {"bM": b, "hM": h, "spanM": 5.0, "support": "simplySupported"}
    q = 6000.0
    model = FEModel3D()
    model.add_material("T", p["e0"], p["e0"] / 16, 0.3, 450)
    for name, x in (("A", 0.0), ("B", 5.0)):
        model.add_node(name, x, 0, 0)
    model.add_section("S", b * h, h * b ** 3 / 12, b * h ** 3 / 12, 1e-4)
    model.add_member("M", "A", "B", "T", "S")
    model.def_support("A", True, True, True, True, False, False)
    model.def_support("B", False, True, True, False, False, False)
    model.add_member_dist_load("M", "Fy", -q, -q)
    model.analyze()
    theirs = abs(model.members["M"].deflection("dy", 2.5))
    ours = o.deflection(member, p, q, 0.0) - o.shear_part(member, p, q, 0.0)
    result["deflection"] = abs(ours / theirs - 1)
    assert result["deflection"] < 5e-3, result
    result["examples"] = names_kept()
    return result


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        print(json.dumps(self_check()))
        sys.exit(0)
    paths = [a for a in sys.argv[1:] if not a.startswith("--")]
    document = json.load(open(paths[0], encoding="utf8")) if paths else json.load(sys.stdin)
    print(json.dumps(evaluate(document)))
