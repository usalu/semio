#!/usr/bin/env python3
"""Independent DIN 4108 envelope oracle (±0.5 % vs Rust evaluate JSON)."""
from __future__ import annotations

import itertools
import json
import math
import sys
from pathlib import Path

R_SI_WALL = 0.13
R_SI_ROOF = 0.10
R_SI_FLOOR = 0.17
R_SE = 0.04
F_RSI_MIN = 0.70
R_SI_MOULD = 0.25
DELTA_0 = 2.0e-10
REGISTRY = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json" for parent in Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").is_file())
ROWS = {entry["id"]: entry["naDe"] for entry in json.loads(REGISTRY.read_text(encoding="utf-8"))["entries"] if entry["id"].startswith("ndp.din4108-")}


def ndp(row):
    """📖️ The German value of the registry row `ndp.din4108-<row>`: the row that the Rust reads, so an unconfirmed limit is recorded in one place. An unknown row stops the oracle."""
    return float(ROWS[f"ndp.din4108-{row}"])


def layer_r(d, lam):
    return d / lam if lam > 0 else float("inf")


def total_resistance(layers, r_si, r_se):
    return r_si + r_se + sum(layer_r(L["thicknessM"], L["lambda"]) for L in layers)


def component_resistance(layers):
    """🧱️ R of a homogeneous component without its surface resistances (EN ISO 6946): the value that DIN 4108-2 Table 3 limits."""
    return total_resistance(layers, 0.0, 0.0)


def u_value(r):
    return 1.0 / r if r > 0 else float("inf")


def surface_resistances(kind, adjacent):
    r_si = {"roof": R_SI_ROOF, "floor": R_SI_FLOOR}.get(kind, R_SI_WALL)
    r_se = 0.0 if adjacent in {"ground", "cellar", "unheated", "otherHeated"} else R_SE
    return r_si, r_se


def s_vorhanden(zone):
    """☀️ Sum of window area times g times F_c per net floor area (DIN 4108-2:2013-02 equations 2 and 3)."""
    ag = float(zone["floorAreaM2"])
    if ag <= 0:
        return float("inf")
    total = 0.0
    for w in zone.get("windows") or []:
        total += float(w["areaM2"]) * float(w["gValue"]) * float(w["shadingFc"])
    return total / ag


def n50_limit(mech):
    return 1.5 if mech else 3.0


def n50_outcome(snap):
    """🌬️ Status of the entered air change rate: above the limit it fails, unless a recorded test names a building of more than 1,500 m³, which is judged by its envelope area (GModG §26)."""
    rate = float(snap["airtightnessN50"])
    if not math.isfinite(rate) or rate < 0.0:
        return "fail"
    volumes = [number["value"] for case in snap.get("cases") or [] if case["entryId"] == "G26-02" for number in case["numbers"] if number["id"] == "test_volume"]
    if any(volume > 1500.0 for volume in volumes):
        return "unverifiedBasis"
    return "met" if rate <= n50_limit(snap["hasMechanicalVentilation"]) * (1.0 + 1e-9) else "fail"


def saturation_pa(t_c):
    if t_c >= 0.0:
        return 610.5 * math.exp(17.269 * t_c / (237.3 + t_c))
    return 610.5 * math.exp(21.875 * t_c / (265.5 + t_c))


def interface_temperatures(layers, r_si, r_se, t_int, t_ext):
    import numpy as np

    resistances = [r_si] + [layer_r(L["thicknessM"], L["lambda"]) for L in layers] + [r_se]
    nodes = len(resistances) - 1
    conductance = np.zeros((nodes, nodes))
    source = np.zeros(nodes)
    for index, resistance in enumerate(resistances):
        g = 1.0 / max(resistance, 1e-9)
        left, right = index - 1, index
        for node in (left, right):
            if 0 <= node < nodes:
                conductance[node, node] += g
        if left >= 0 and right < nodes:
            conductance[left, right] -= g
            conductance[right, left] -= g
        if left < 0:
            source[right] += g * t_int
        if right >= nodes:
            source[left] += g * t_ext
    return [float(t) for t in np.linalg.solve(conductance, source)]


def annex_a_applies(element):
    """💧️ True when the Annex A period method covers the element: an outer wall or roof against outside air (DIN 4108-3 5.2.1); every other element needs another proof and has no masses to compare."""
    return element.get("kind", "wall") in {"wall", "roof"} and element.get("adjacent", "exterior") == "exterior"


def annex_a_masses(layers, partial=200):
    """🌧️ Condensate and evaporation capacity of one section. The saturation curve bends inside a layer, so every layer is cut into its share of `partial` equal resistances (DIN 4108-3 A.2.4 and C.2.5)."""
    temperatures = interface_temperatures(layers, 0.25, 0.04, 20.0, -5.0)
    whole = sum(layer_r(layer["thicknessM"], layer["lambda"]) for layer in layers)
    sd, p = [0.0], [1168.0]
    for index, layer in enumerate(layers):
        thickness = layer["thicknessM"] * layer["mu"]
        thickness = max(thickness, 0.1) if index + 1 == len(layers) else thickness
        parts = max(1, math.ceil(partial * layer_r(layer["thicknessM"], layer["lambda"]) / whole))
        warm, cold, start = temperatures[index], temperatures[index + 1], sd[-1]
        for part in range(1, parts + 1):
            sd.append(start + thickness * part / parts)
            p.append(saturation_pa(warm + (cold - warm) * part / parts))
    p[-1] = 321.0
    hull = []
    for point in range(len(sd)):
        while len(hull) > 1:
            a, b = hull[-2:]
            if (p[b] - p[a]) * (sd[point] - sd[b]) < (p[point] - p[b]) * (sd[b] - sd[a]):
                break
            hull.pop()
        hull.append(point)
    duration = 7776000.0
    drying = DELTA_0 * (ndp("3.annex-a.drying-pressure.1700") - 1200.0)
    wet = []
    stored = 0.0
    for left, point, right in zip(hull, hull[1:], hull[2:]):
        incoming = (p[left] - p[point]) / (sd[point] - sd[left])
        outgoing = (p[point] - p[right]) / (sd[right] - sd[point])
        water = DELTA_0 * (incoming - outgoing) * duration
        if water > 0.0:
            wet.append([sd[point], water])
            stored += water
    capacity = 0.0
    while wet and duration > 0.0:
        inward = drying / wet[0][0]
        outward = drying / (sd[-1] - wet[-1][0])
        if len(wet) == 1:
            capacity += duration * (inward + outward)
            break
        stage = min(duration, wet[0][1] / inward, wet[-1][1] / outward)
        capacity += stage * (inward + outward)
        wet[0][1] -= stage * inward
        wet[-1][1] -= stage * outward
        wet = [entry for entry in wet if entry[1] > 1e-14]
        duration -= stage
    return stored, capacity


def sections(layers):
    """🔪️ Every one-dimensional section through a stack: a segmented layer is replaced by each of its segments that has a share."""
    choices = []
    for layer in layers:
        parts = [{**layer, "lambda": part["lambda"], "mu": part["mu"], "segments": []} for part in layer.get("segments") or [] if part["fraction"] > 0.0]
        choices.append(parts or [layer])
    return [list(section) for section in itertools.product(*choices)]


def tried_masses(section):
    """🌬️ The balances of a section as entered and, with an inner layer of s_d below 0.1 m, also with s_d of almost 0 and of 0.1 m in all such layers (DIN 4108-3 A.2.3)."""
    inner = [0 < index < len(section) - 1 and layer["thicknessM"] * layer["mu"] < 0.1 for index, layer in enumerate(section)]
    stacks = [section] + [[{**layer, "mu": sd / layer["thicknessM"]} if thin else layer for thin, layer in zip(inner, section)] for sd in (1e-6, 0.1) if any(inner)]
    return [annex_a_masses(stack) for stack in stacks]


def governing_masses(layers):
    """🌧️ Most condensate of all sections, and condensate and evaporation capacity of the section with the least drying reserve."""
    masses = [balance for section in sections(layers) for balance in tried_masses(section)]
    dried = max(masses, key=lambda row: row[0] / max(row[1], 1e-9))
    return max(row[0] for row in masses), dried[0], dried[1]


def areal_mass(layers):
    """⚖️ Areal mass for the heavy or light column of Table 3: of a segmented layer the lower of the segment mass and the entered layer mass."""
    total = 0.0
    for layer in layers:
        candidates = [layer["density"]] if layer["density"] > 0.0 else []
        if layer.get("segments"):
            candidates.append(sum(part["fraction"] * part["density"] for part in layer["segments"]))
        total += min(candidates, default=0.0) * layer["thicknessM"]
    return total


def qty(obj, *keys):
    if not isinstance(obj, dict):
        return None
    for k in keys:
        if k in obj:
            v = obj[k]
            if isinstance(v, dict) and "value" in v:
                return float(v["value"])
            if isinstance(v, (int, float)):
                return float(v)
    return None


def f_rsi_minimum(t_int, rh_int):
    """DIN 4108-2 6.2: theta_si,min is where the room air reaches the registered humidity at the surface (bisection on the Magnus curve), rounded to 0.1 K; f = (theta_si,min - theta_e)/(theta_i - theta_e) rounded to 0.01."""
    target = rh_int * saturation_pa(t_int) / ndp("2.mould.surface-humidity")
    lo, hi = 0.0, t_int
    for _ in range(200):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if saturation_pa(mid) < target else (lo, mid)
    theta = math.floor((lo + hi) / 2 * 10 + 0.5) / 10
    return math.floor((theta + 5.0) / (t_int + 5.0) * 100 + 0.5) / 100


def f_rsi_limit(t_int, rh_int):
    """🦠️ The governing limit: the entered room climate can raise the 0.70 of the standard climate but never lower it; without an interior temperature only the 0.70 is known."""
    if t_int == 0.0:
        return F_RSI_MIN
    return max(F_RSI_MIN, f_rsi_minimum(t_int, rh_int))


def computable(layers):
    """🚫️ True when every homogeneous layer has a thickness of at least 0 and a conductivity above 0, so R = d / lambda exists (EN ISO 6946 6.1)."""
    return all(float(L["thicknessM"]) >= 0.0 and float(L["lambda"]) > 0.0 for L in layers)


def outcomes(snap):
    """🚦️ Status and utilisation f_min/f_Rsi of the mould criterion (DIN 4108-2 6.2) of every opaque homogeneous element; a stack without a computable resistance and a room climate that no air can have fail with utilisation 1."""
    f_min = f_rsi_limit(float(snap["tIntC"]), float(snap["rhInt"]))
    checks = []
    for el in snap["elements"]:
        if el["kind"] in {"window", "door"} or not el["layers"] or any(L["segments"] for L in el["layers"]):
            continue
        if not computable(el["layers"]) or not 0.0 < float(snap["rhInt"]) <= 1.0 or float(snap["tIntC"]) <= -5.0:
            checks.append({"id": f"din4108-2.frsi.{el['id']}", "status": "fail", "utilization": 1.0})
            continue
        r_se = surface_resistances(el["kind"], el["adjacent"])[1]
        f_rsi = 1.0 - R_SI_MOULD / total_resistance(el["layers"], R_SI_MOULD, r_se)
        status = "fail" if f_rsi < f_min else "unverifiedBasis" if float(snap["tIntC"]) == 0.0 else "met"
        checks.append({"id": f"din4108-2.frsi.{el['id']}", "status": status, "utilization": f_min / f_rsi})
    return {"checks": checks}


def judged(status):
    """📖️ A met comparison is no verdict while its limit is not confirmed in print."""
    return "unverifiedBasis" if status == "met" else status


def entered(value):
    """✍️ True for a value that a thickness, a conductivity, a resistance factor or an area share can have."""
    return math.isfinite(float(value)) and float(value) > 0.0


def missing_moisture_fields(element):
    """🕳️ Paths of the fields without which a section of the Annex A balance is absent or not computable (DIN 4108-3 A.2 needs d, lambda and mu of every layer; EN ISO 6946 6.7.2 needs shares that add up to 1)."""
    missing = []
    for layer in element["layers"]:
        path = f"elements[id={element['id']}].layers[id={layer['id']}]"
        parts = layer.get("segments") or []
        missing += [f"{path}.thicknessM"] * (not entered(layer["thicknessM"]))
        if not parts:
            missing += [f"{path}.{key}" for key in ("lambda", "mu") if not entered(layer[key])]
            continue
        whole = abs(sum(part["fraction"] for part in parts) - 1.0) <= 0.005
        if not whole and all(entered(part["fraction"]) for part in parts):
            missing.append(f"{path}.segments")
        for part in parts:
            if entered(part["fraction"]):
                missing += [f"{path}.segments[id={part['id']}].{key}" for key in ("lambda", "mu") if not entered(part[key])]
            elif not whole or part["fraction"] != 0.0:
                missing.append(f"{path}.segments[id={part['id']}].fraction")
    return missing


NON_ABSORBENT = {"mineral_wool", "glass_wool", "rock_wool", "eps", "eps_w", "xps", "pu", "pir", "pe_foil"}


def mass_limit(element):
    """🧽️ 0.5 kg/m² where condensate can touch a foam, a mineral wool or a foil, else 1.0 (DIN 4108-3 5.2.2). The stack of the examples has such a layer on one side of every wet interface."""
    return 0.5 if any(layer.get("materialId") in NON_ABSORBENT for layer in element["layers"]) else 1.0


def moisture_outcomes(element):
    """🌧️ Annex A rows of a wall or roof whose site conditions are confirmed and whose materials are not: a section with complete entries can prove a failure, an incomplete stack can never pass."""
    missing = missing_moisture_fields(element)
    complete = [stack for stack in sections(element["layers"]) if all(not layer.get("segments") and entered(layer["thicknessM"]) and entered(layer["lambda"]) and entered(layer["mu"]) for layer in stack)]
    if not complete:
        return {"glaser": ("unverifiedBasis", missing), "drying": ("unverifiedBasis", missing)}
    limit = mass_limit(element)
    masses = [balance for stack in complete for balance in tried_masses(stack)]
    condensed = max(mass for mass, _ in masses)
    if condensed > limit:
        glaser = "fail"
    else:
        glaser = "unverifiedBasis" if missing or condensed > 0.0 else "met"
    if any(mass > capacity for mass, capacity in masses):
        drying = "fail"
    elif missing:
        drying = "unverifiedBasis"
    else:
        drying = "met" if condensed > 0.0 else "notApplicable"
    return {name: (status, [] if status == "fail" else missing) for name, status in (("glaser", glaser), ("drying", drying))}


def permissible_solar_entry(snap, zone):
    """☀️ S1 of the living zones of both examples in region B: heavy with increased night ventilation, light without (DIN 4108-2 Table 8)."""
    assert (snap["climateZone"], snap["usage"]) == ("Zone2", "residential"), snap["climateZone"]
    column = f"{zone['heaviness']}.{ {'none': 'no-night', 'moderate': 'night', 'high': 'high-night'}[zone['nightVentilation']]}"
    return ndp(f"2.summer.s-x.b.{column}")


def permissible_with_windows(snap, zone):
    """☀️ S_zul of a residential room as the sum of Table 8 of DIN 4108-2:2013-02, counted window by window: S1, S2 = 0.060 - 0.231 times the window area per floor area, S3 for glass of g up to 0.4 in every window, S4 = -0.035 for the area inclined up to 60 degrees and S5 = 0.10 for the steeper area to the north."""
    first = permissible_solar_entry(snap, zone)
    areas = [float(w["areaM2"]) for w in zone["windows"]]
    corrections = sum(area * (-0.035 if w["inclinationDeg"] <= 60.0 else 0.10 if w["orientation"] in {"N", "NE", "NW"} else 0.0) for area, w in zip(areas, zone["windows"]))
    glass = 0.03 if all(w["gValue"] <= 0.4 for w in zone["windows"]) else 0.0
    return first + 0.060 - 0.231 * sum(areas) / float(zone["floorAreaM2"]) + glass + corrections / sum(areas)


def summer_outcome(snap, zone):
    """☀️ S_vorh against S_zul (DIN 4108-2 8.3): a window without area, g or F_c has no solar entry to compare and fails."""
    if not entered(zone["floorAreaM2"]) or any(not entered(w[key]) for w in zone["windows"] for key in ("areaM2", "gValue", "shadingFc")):
        return "fail", []
    limit = permissible_with_windows(snap, zone)
    return ("fail" if s_vorhanden(zone) > limit else "met"), []


def bridge_outcome(snap):
    """🌉️ Sum of psi times length over the opaque area against the registered flat rate of category A or the one without documented equivalence (DIN 4108 Beiblatt 2, DIN V 18599-2 6.2.5); a junction without a length fails."""
    area = sum(el["areaM2"] for el in snap["elements"] if el["kind"] not in {"window", "door"})
    bridges = snap["thermalBridges"]
    flat = ndp("bb2.delta-u.category-a" if snap["bb2DetailsConform"] and all(b["bb2Type"] == "categoryA" for b in bridges) else "bb2.delta-u.flat")
    if not entered(area) or any(not entered(b["lengthM"]) for b in bridges):
        return "fail", []
    if sum(b["psi"] * b["lengthM"] for b in bridges) / area > flat:
        return "fail", []
    zero = [f"thermalBridges[id={b['id']}].psi" for b in bridges if b["psi"] == 0]
    return ("unverifiedBasis" if zero else "met"), zero


def forgotten_outcomes(snap):
    """🕳️ Status and named fields of every row that a forgotten entry of 0 could turn into a pass."""
    rows = {"din4108-bb2.delta-u": bridge_outcome(snap)}
    for row in outcomes(snap)["checks"]:
        rows[row["id"]] = (row["status"], ["tIntC"] if row["status"] == "unverifiedBasis" else [])
    for zone in snap["zones"]:
        if zone["id"] == "zone-living":
            rows[f"din4108-2.summer.{zone['id']}"] = summer_outcome(snap, zone)
    for element in snap["elements"]:
        if element["kind"] == "wall" and annex_a_applies(element):
            for name, outcome in moisture_outcomes(element).items():
                rows[f"din4108-3.{name}.{element['id']}"] = outcome
    return rows


def within(a, b, tol=0.005):
    if a is None or b is None:
        return False
    if abs(b) < 1e-12:
        return abs(a - b) < 1e-9
    return abs(a - b) / abs(b) <= tol


def compare_report(snap, report):
    checks = {c["id"]: {**c, "status": c["status"][:1].lower() + c["status"][1:]} for c in report.get("checks", [])}
    tol = 0.005
    mismatches = []
    checked = 0

    for el in snap.get("elements") or []:
        eid = el["id"]
        kind = el.get("kind", "wall")
        if kind in {"window", "door"} or not el.get("layers"):
            continue
        r_si, r_se = surface_resistances(kind, el.get("adjacent", "exterior"))
        r = total_resistance(el["layers"], r_si, r_se)
        u = u_value(r)
        r_mould = total_resistance(el["layers"], R_SI_MOULD, r_se)
        f_rsi = 1.0 - R_SI_MOULD / r_mould if r_mould > 0 else 0.0
        inhomogeneous = any(L.get("segments") for L in el["layers"])
        table_id = f"din4108-2.table3.{eid}"
        frsi_id = f"din4108-2.frsi.{eid}"
        if table_id in checks and checks[table_id].get("status") != "notApplicable":
            computed = qty(checks[table_id], "computed")
            if computed is not None:
                checked += 1
                r_layers = r - r_si - r_se if inhomogeneous else component_resistance(el["layers"])
                if not within(computed, r_layers, tol):
                    mismatches.append(f"{table_id} R rust={computed} oracle={r_layers}")
        if frsi_id in checks and checks[frsi_id].get("status") != "notApplicable":
            computed = qty(checks[frsi_id], "computed")
            if computed is not None and not inhomogeneous:
                checked += 1
                if not within(computed, f_rsi, tol):
                    mismatches.append(f"{frsi_id} f_Rsi rust={computed} oracle={f_rsi}")
            limit = qty(checks[frsi_id], "limit")
            f_min = f_rsi_limit(float(snap.get("tIntC", 20.0)), float(snap.get("rhInt", 0.5)))
            if limit is not None:
                checked += 1
                if not within(limit, f_min, 1e-9):
                    mismatches.append(f"{frsi_id} f_Rsi limit rust={limit} oracle={f_min}")
        gl_id = f"din4108-3.glaser.{eid}"
        dry_id = f"din4108-3.drying.{eid}"
        if gl_id in checks and annex_a_applies(el) and qty(checks[gl_id], "limit"):
            want_condensed, want_dried, want_evaporated = governing_masses(el["layers"])
            got = qty(checks[gl_id], "computed")
            checked += 1
            if got is None or not within(got, want_condensed, tol):
                mismatches.append(f"{gl_id} condensed rust={got} oracle={want_condensed}")
            if dry_id in checks and checks[dry_id].get("status") != "notApplicable":
                condensed = qty(checks[dry_id], "computed")
                evaporated = qty(checks[dry_id], "limit")
                checked += 2
                if condensed is None or evaporated is None:
                    mismatches.append(f"{dry_id} masses missing: {condensed} {evaporated}")
                else:
                    if not within(condensed, want_dried, tol):
                        mismatches.append(f"{dry_id} condensed rust={condensed} oracle={want_dried}")
                    if not within(evaporated, max(want_evaporated, 1e-9), tol):
                        mismatches.append(f"{dry_id} evaporated rust={evaporated} oracle={want_evaporated}")

        u_id = f"din4108-6.u.{eid}"
        status = (checks.get(u_id) or {}).get("status")
        if u_id in checks and status not in {"notApplicable", None}:
            computed = qty(checks[u_id], "computed")
            delta = float(el.get("deltaUG", 0) or 0) + float(el.get("deltaUF", 0) or 0) + float(el.get("deltaUR", 0) or 0)
            if computed is not None and computed > 0.0 and not any(L.get("segments") for L in el["layers"]):
                checked += 1
                if not within(computed, u + delta, tol):
                    mismatches.append(f"{u_id} U rust={computed} oracle={u + delta}")
            largest, r_min = qty(checks[u_id], "limit"), qty(checks.get(table_id) or {}, "limit")
            if largest and r_min:
                checked += 1
                if not within(largest, u_value(r_si + r_min + r_se), tol):
                    mismatches.append(f"{u_id} U_max rust={largest} oracle={u_value(r_si + r_min + r_se)}")

    for zone in snap.get("zones") or []:
        zid = zone["id"]
        sid = f"din4108-2.summer.{zid}"
        if sid in checks and checks[sid].get("status") != "notApplicable" and zone.get("windows"):
            s = s_vorhanden(zone)
            computed = qty(checks[sid], "computed")
            if computed is not None:
                checked += 1
                if not within(computed, s, tol):
                    mismatches.append(f"{sid} S rust={computed} oracle={s}")
            limit = qty(checks[sid], "limit")
            if snap["usage"] == "residential" and limit is not None:
                checked += 1
                if not within(limit, max(0.0, permissible_with_windows(snap, zone)), tol):
                    mismatches.append(f"{sid} S_zul rust={limit} oracle={permissible_with_windows(snap, zone)}")

    n50_id = "din4108-7.n50"
    if n50_id in checks:
        computed = qty(checks[n50_id], "computed")
        n50 = float(snap.get("airtightnessN50", 0))
        if computed is not None:
            checked += 1
            if not within(computed, n50, tol):
                mismatches.append(f"{n50_id} n50 rust={computed} oracle={n50}")
            checked += 1
            if checks[n50_id]["status"] != judged(n50_outcome(snap)):
                mismatches.append(f"{n50_id} status rust={checks[n50_id]['status']} oracle={judged(n50_outcome(snap))}")

    return {"ok": len(mismatches) == 0 and checked > 0, "checked": checked, "mismatches": mismatches}


def self_check():
    layers = [{"thicknessM": 0.24, "lambda": 0.81, "mu": 10}, {"thicknessM": 0.14, "lambda": 0.035, "mu": 40}]
    r = total_resistance(layers, R_SI_WALL, R_SE)
    u = u_value(r)
    assert abs(r - 4.466296296) < 1e-6, r
    assert abs(u - 0.223899) < 1e-4, u
    assert abs(component_resistance(layers) - (r - R_SI_WALL - R_SE)) < 1e-12
    zone = {"floorAreaM2": 80.0, "windows": [
        {"areaM2": 8.0, "gValue": 0.5, "shadingFc": 0.5, "orientation": "S", "inclinationDeg": 90},
        {"areaM2": 4.0, "gValue": 0.5, "shadingFc": 0.7, "orientation": "E", "inclinationDeg": 90},
    ]}
    s = s_vorhanden(zone)
    assert abs(s - 0.0425) < 1e-9, s
    room = [{"thicknessM": 0.05, "lambda": 0.035, "mu": 1}, {"thicknessM": 0.24, "lambda": 0.12, "mu": 5}, {"thicknessM": 0.015, "lambda": 0.8, "mu": 20}]
    coarse, fine = annex_a_masses(room)[0], annex_a_masses(room, 4000)[0]
    assert abs(coarse - fine) < 0.01 * fine and annex_a_masses(room, 1)[0] < 0.95 * fine, (coarse, fine)
    assert n50_limit(True) == 1.5
    assert [f_rsi_limit(20.0, rh) for rh in (0.3, 0.5, 0.55)] == [0.70, 0.70, 0.76]
    print("oracle-ok", {"r": r, "u": u, "s": s})


def vector_layers(rows):
    return [{"thicknessM": row["d"], "lambda": row["lam"], "mu": row["mu"], "density": row.get("density", 0.0), "segments": [{"fraction": part["fraction"], "lambda": part["lam"], "mu": part["mu"], "density": part["density"]} for part in row.get("segments", [])]} for row in rows]


def section_check():
    """🔪️ The committed section vectors: section count, governing masses and areal mass of every case; returns the deviations."""
    path = Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "🔪️layer-sections" / "🔣️.json"
    cases = json.loads(path.read_text(encoding="utf-8"))["cases"]
    wrong = {}
    for case in cases:
        layers = vector_layers(case["layers"])
        condensed, dried, capacity = governing_masses(layers)
        found = {"sections": len(sections(layers)), "condensed": condensed, "dryingCondensed": dried, "dryingCapacity": capacity, "massKgM2": areal_mass(layers)}
        if any(not within(value, case[key], 1e-6) for key, value in found.items()):
            wrong[case["id"]] = found
    return len(cases), wrong


def name_check():
    """🏷️ Every example keeps the promise of its name: a `failing-` example has a failing mould criterion, every other example has none; returns the contradictions."""
    root = Path(__file__).resolve().parents[2] / "🖼️assets"
    wrong, seen = {}, 0
    for path in sorted(root.glob("*/🔣️.json")):
        seen += 1
        failing = [row["id"] for row in outcomes(json.loads(path.read_text(encoding="utf-8")))["checks"] if row["status"] == "fail"]
        if bool(failing) != ("failing-" in path.parent.name):
            wrong[path.parent.name] = failing
    if seen != len(list(root.glob("*/🗣️.dsl.semio"))):
        wrong["documents"] = ["an example has no JSON document"]
    return seen, wrong


def edited(document, case):
    """✍️ The example with the entries of one committed case: values by path, and the segments of the insulation layer."""
    snap = json.loads(json.dumps(document))
    for path, value in case.get("edits", []):
        node = snap
        steps = path.split(".")
        for step in steps[:-1]:
            name, _, key = step.rstrip("]").partition("[id=")
            node = node[name] if not key else next(row for row in node[name] if row["id"] == key)
        assert steps[-1] in node, path
        node[steps[-1]] = value
    if "segments" in case:
        wall = next(row for row in snap["elements"] if row["id"] == "wall-north")
        layer = next(row for row in wall["layers"] if row["id"] == "eps")
        layer["segments"] = [{"id": row[0], "fraction": row[1], "lambda": row[2], "mu": row[3] if len(row) > 3 else 10.0, "density": 20.0} for row in case["segments"]]
    return snap


def forgotten_check():
    """🕳️ The committed forgotten entries: status and named fields of every listed row; returns the deviations."""
    root = Path(__file__).resolve().parents[2]
    document = json.loads((root / "🖼️assets" / "🎬️demo" / "🔣️.json").read_text(encoding="utf-8"))
    cases = json.loads((root / "🧬️schema" / "💡️inferences" / "🧪️tests" / "🚫️input-gaps" / "🔣️.json").read_text(encoding="utf-8"))["cases"]
    wrong, seen = {}, 0
    for case in (case for case in cases if "asks" in case and "openings" not in case):
        seen += 1
        rows = forgotten_outcomes(edited(document, case))
        for check, status in case["checks"].items():
            want = (status, case["asks"].get(check, []))
            if check in rows and (judged(rows[check][0]), rows[check][1]) != want:
                wrong[f"{case['id']}: {check}"] = rows[check]
    return seen, wrong


def airtightness_check():
    """🌬️ The committed air change rates with and without mechanical ventilation and in a large building; returns the deviations."""
    root = Path(__file__).resolve().parents[2]
    document = json.loads((root / "🖼️assets" / "🎬️demo" / "🔣️.json").read_text(encoding="utf-8"))
    cases = json.loads((root / "🧬️schema" / "💡️inferences" / "🧪️tests" / "🚫️input-gaps" / "🔣️.json").read_text(encoding="utf-8"))["cases"]
    wrong, seen = {}, 0
    for case in (case for case in cases if "ventilation" in case):
        seen += 1
        snap = {**edited(document, case), "hasMechanicalVentilation": case["ventilation"]}
        if "envelopeTestVolume" in case:
            snap["cases"] = [*snap["cases"], {"entryId": "G26-02", "numbers": [{"id": "test_volume", "value": case["envelopeTestVolume"]}]}]
        found = judged(n50_outcome(snap))
        if found != case["checks"]["din4108-7.n50"]:
            wrong[case["id"]] = found
    return seen, wrong


def main() -> int:
    if len(sys.argv) >= 2 and sys.argv[1] == "--report":
        report = json.loads(sys.stdin.read())
        snap = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
        body = compare_report(snap, report)
        print(json.dumps(body))
        return 0 if body["ok"] else 1
    if sys.argv[1:] == ["--json"]:
        print(json.dumps({"checks": [{**row, "status": judged(row["status"])} for row in outcomes(json.load(sys.stdin))["checks"]]}))
        return 0
    for flag, check in (("--names", name_check), ("--sections", section_check), ("--forgotten", forgotten_check), ("--airtightness", airtightness_check)):
        if sys.argv[1:] == [flag]:
            seen, wrong = check()
            print(json.dumps({"documents": seen, "contradictions": wrong}, ensure_ascii=False))
            return 1 if wrong or not seen else 0
    self_check()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
