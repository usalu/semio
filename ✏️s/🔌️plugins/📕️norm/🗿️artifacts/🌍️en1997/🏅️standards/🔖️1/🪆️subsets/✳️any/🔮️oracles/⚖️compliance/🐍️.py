#!/usr/bin/env python3
"""🌍️ EN 1997 compliance oracle (stdlib only, run with `python3 -I`).

Modes
  --json        evaluates a snapshot read from stdin with the independent library `📚️geo.py` and prints the utilisation of every check it reproduces.
  --catalogue   evaluates the catalogue fixture read from stdin entry by entry with `📇️catalogue.py`.
  --reference   asserts the hand-check numbers of the specification (`📌️reference-values.py`) and prints them.
  (none)        prints the Annex D factors for phi = 30 degrees.

The slice search of the layered Bishop check mirrors the Rust circle grid (documented in the report); every other value has its own formulation.
"""
from __future__ import annotations

import functools
import importlib.util
import itertools
import json
import math
import pathlib
import sys
from typing import Any


def _load(name: str, file: str):
    spec = importlib.util.spec_from_file_location(name, pathlib.Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


G = _load("en1997_geo", "📚️geo.py")
C = _load("en1997_catalogue", "📇️catalogue.py")
R = math.radians
PRESUMPTIVE_GK1_PA = {"gravel": 400000.0, "sand": 200000.0, "silt": 150000.0, "clay": 120000.0}  # unverified: no table in the specs


def effective_gamma_below(gamma, gamma_prime, embedment, gwl, width):
    zone = max(width, 0.1)
    if gwl >= embedment + zone:
        return gamma
    if gwl <= embedment:
        return max(gamma_prime, 1.0)
    wet = (embedment + zone - gwl) / zone
    return gamma * (1 - wet) + max(gamma_prime, 1.0) * wet


def is_cohesive(layer):
    t = layer.get("soilType", "").lower()
    return layer.get("cohesionUndrained", 0.0) > 1.0 or any(k in t for k in ("clay", "ton", "cohesive"))


def layer_at(layers, depth):
    for layer in layers:
        if layer["depthTop"] <= depth <= layer["depthBottom"]:
            return layer
    return layers[0] if layers else None


def phi_cpt(qc, sigma):
    return 17.6 + 11 * math.log10((qc / 1e5) / math.sqrt(sigma / 1e5))


def phi_spt(n, sigma):
    return math.sqrt(20 * n * min(math.sqrt(1e5 / sigma), 1.7)) + 20


def sounding_overburden(layers, layer, depth, gwl):
    """🔨️ Overburden of a sounding correlation: the own unit weight over the whole depth or the effective stress of the real layers, the larger one."""
    return max(layer["gamma"] * max(depth, 0.5), effective_stress(layers, depth, gwl))


def investigation_phi(layer, overburden):
    sigma = max(overburden, 50000.0)
    best = None
    if layer.get("cptQc", 0.0) > 0:
        best = phi_cpt(layer["cptQc"], sigma)
    if layer.get("sptN", 0.0) > 0:
        v = phi_spt(layer["sptN"], sigma)
        best = v if best is None or v < best - 1e-9 else best
    return best


def xi_ground(n):
    return C.lerp_table(C.XI_GROUND, max(n, 1))


def stress_sublayers(layers, width, length, embedment, q, gwl):
    """🏔️ Stress-strain settlement: Boussinesq under the centre, sublayers of at most 0.5 m, cut-off at sigma_z <= 0.2 sigma'_v0."""
    total = 0.0
    contrib = {}
    for layer in layers:
        top, bot = max(layer["depthTop"] - embedment, 0.0), max(layer["depthBottom"] - embedment, 0.0)
        if bot <= top + 1e-12:
            continue
        parts = max(math.ceil((bot - top) / 0.5), 1)
        dz = (bot - top) / parts
        e = max(layer["oedometricModulus"], 1.0)
        part_sum = 0.0
        for k in range(parts):
            zmid = top + (k + 0.5) * dz
            sz = G.sigma_z_rect_centre(q, width, max(length, width), max(zmid, 1e-3), 120)
            if sz <= 0.2 * effective_stress(layers, embedment + zmid, gwl):
                contrib[layer["id"]] = part_sum
                return total + part_sum, contrib
            part_sum += sz / e * dz
        contrib[layer["id"]] = part_sum
        total += part_sum
    return total, contrib


def remaining_stress_ratio(layers, width, length, embedment, q, gwl):
    """🏔️ sigma_z/sigma'_v0 at the lower end of the entered layers; above 0.2 the settlement sum is cut short by missing ground."""
    bottom = max((layer["depthBottom"] for layer in layers), default=0.0)
    return G.sigma_z_rect_centre(q, width, max(length, width), max(bottom - embedment, 1e-3), 120) / max(effective_stress(layers, bottom, gwl), 1.0)


def effective_stress(layers, depth, gwl):
    sigma = 0.0
    for layer in layers:
        top, bot = min(layer["depthTop"], depth), min(layer["depthBottom"], depth)
        if bot <= top:
            continue
        dry = max(min(min(gwl, bot) - top, bot - top), 0.0)
        sigma += layer["gamma"] * dry + layer["gammaPrime"] * (bot - top - dry)
    return sigma


def centre_settlement_halfspace(p, b, l, nu, e, n=4000):
    """📉️ w = p(1-nu^2)/(pi E) * integral of the boundary distance R(theta) over the full angle (flexible rectangle, centre)."""
    total, h = 0.0, 2 * math.pi / n
    for i in range(n + 1):
        th = i * h
        c, s = abs(math.cos(th)), abs(math.sin(th))
        r = min((b / 2) / c if c > 1e-12 else 1e18, (l / 2) / s if s > 1e-12 else 1e18)
        total += (1 if i in (0, n) else 4 if i % 2 else 2) * r
    return p * (1 - nu * nu) / (math.pi * e) * total * h / 3


def elastic_equivalent(layers, b, embedment):
    """📐️ Equivalent half-space of the ground below a base over the depth 2B: (nu, E_m) with E_m = sum h / sum (h / E) and the thickness-weighted nu; None without ground in range."""
    limit = 2 * max(b, 0.1)
    sh = she = shn = 0.0
    for layer in layers:
        top = max(layer["depthTop"] - embedment, 0.0)
        if top >= limit:
            continue
        h = max(min(max(layer["depthBottom"] - embedment, top), limit) - top, 0.0)
        if h < 1e-9:
            continue
        e = max(layer["oedometricModulus"], 1.0)
        sh, she, shn = sh + h, she + h / e, shn + layer["poissonRatio"] * h
    if sh < 1e-9:
        return None
    return min(max(shn / sh, 0.0), 0.49), sh / she


def averaging_depth_uncovered(layers, b, embedment):
    """🏔️ Whether the entered layers end above 2B under the base, the depth the immediate settlement averages over."""
    return max((layer["depthBottom"] for layer in layers), default=0.0) + 1e-9 < embedment + 2.0 * max(b, 0.1)


def elastic_layered(layers, b, l, embedment, q):
    equivalent = elastic_equivalent(layers, b, embedment)
    if equivalent is None:
        return 0.0
    return centre_settlement_halfspace(q, max(b, 0.1), max(l, b), equivalent[0], equivalent[1])


def boussinesq_stress(q, b, l, px, py, z):
    """🏔️ Vertical stress at offset (px, py) from the centre of a rectangle and depth z: scipy.integrate.dblquad of the point-load kernel 3 P z^3 / (2 pi R^5) over the area (third party, independent of the corner solution)."""
    from scipy import integrate

    kernel = lambda y, x: 3.0 * q * z**3 / (2.0 * math.pi * ((x - px) ** 2 + (y - py) ** 2 + z * z) ** 2.5)
    return integrate.dblquad(kernel, -b / 2, b / 2, -l / 2, l / 2, epsabs=1e-3, epsrel=1e-9)[0]


def halfspace_displacement(q, b, l, px, py, nu, e):
    """📉️ Surface displacement at offset (px, py) outside a flexible rectangle: scipy.integrate.dblquad of the point-load kernel (1 - nu^2) P / (pi E r)."""
    from scipy import integrate

    kernel = lambda y, x: q * (1 - nu * nu) / (math.pi * e * math.hypot(x - px, y - py))
    return integrate.dblquad(kernel, -b / 2, b / 2, -l / 2, l / 2, epsabs=1e-12, epsrel=1e-9)[0]


def interaction_settlements(layers, footings, places, values, annex, receivers=None):
    """🤝 Adds the influence of every neighbour to the isolated settlements: oedometric = Boussinesq stress over 10 sublayers per layer below the loaded base to twice its longer side, elastic = half-space displacement with the equivalent nu and E_m of the receiving footing; point in the loaded footing's frame (yaw about +Z). `receivers` limits the settled footings to the first ones."""
    out = {"oed": list(values["oed"]), "el": list(values["el"])}
    for i, receiver in enumerate(footings[:receivers]):
        equivalent = elastic_equivalent(layers, receiver["width"], receiver["embedment"])
        for j, loaded in enumerate(footings):
            if i == j:
                continue
            at, frm = places[receiver["id"]], places[loaded["id"]]
            dx, dy = at["x"] - frm["x"], at["y"] - frm["y"]
            yaw = frm.get("yaw", 0.0)
            px, py = dx * math.cos(yaw) + dy * math.sin(yaw), -dx * math.sin(yaw) + dy * math.cos(yaw)
            b, l, d = loaded["width"], loaded["length"], loaded["embedment"]
            q = service_pressure(loaded, annex)
            limit = 2 * max(b, l)
            for layer in layers:
                top, bot = max(layer["depthTop"], d), min(layer["depthBottom"], d + limit)
                if bot <= top or layer["oedometricModulus"] <= 0.0:
                    continue
                h = (bot - top) / 10
                out["oed"][i] += sum(boussinesq_stress(q, b, l, px, py, max(top + (k + 0.5) * h - d, 1e-3)) * h / layer["oedometricModulus"] for k in range(10))
            if equivalent is not None:
                out["el"][i] += halfspace_displacement(q, b, l, px, py, equivalent[0], equivalent[1])
    return out


def pile_factors(pile_type, n, f, approach):
    x3, x4 = xi_ground(n)
    key = (pile_type or "").lower()
    if G.approach_key(approach) == "da1c1":
        return {"bored": 1.25, "bohr": 1.25, "bohrpfahl": 1.25, "cfa": 1.1, "sob": 1.1, "schnecke": 1.1}.get(key, 1.0), 1.0, x3, x4
    if G.approach_key(approach) != "da1c2":
        return f["gamma_b"], f["gamma_s"], x3, x4
    if key in ("bored", "bohr", "bohrpfahl"):
        return 1.6, 1.3, x3, x4
    if key in ("cfa", "sob", "schnecke"):
        return 1.45, 1.3, x3, x4
    return 1.3, 1.3, x3, x4


def reached_depth(doc):
    """🔎️ Depth below the ground reached by the deepest investigation point; the declared depth only without a point."""
    return max([point["depth"] for point in doc.get("investigations", [])] or [doc.get("investigationDepth", 0.0)])


def investigation_extent_checks(doc, annex):
    """🔭️ GI-01 spacing and pile depth from the committed rows (registry spacing 20-40 m for GK1-2, 10-25 m for GK3; pile: length + max(5 m, 3 D_b, smaller side of its widest group))."""
    out = []
    points = doc.get("investigations", [])
    if len(points) > 1:
        row = "gc3" if doc.get("geotechnicalCategory", 2) >= 3 else "gc12"
        hi = C.ndp_number(f"ndp.en1997.2.4.2.spacing.{row}.max", annex)
        nearest = [min(math.hypot(a["positionX"] - b["positionX"], a["positionY"] - b["positionY"]) for b in points if b is not a) for a in points]
        out.append({"id": "en1997.gi-01.spacing", "utilization": max(nearest) / hi})
    for pile in doc.get("piles", []):
        sides = [(min(g["rows"], g["columns"]) - 1) * g["spacing"] + pile["diameter"] for g in doc.get("pileGroups", []) if g["pileId"] == pile["id"]]
        out.append(resting({"id": f"en1997.gi-01.pile.{pile['id']}", "utilization": minimum_util(reached_depth(doc), pile["length"] + max(5.0, 3 * pile["diameter"], *sides))}, bool(sides) or pile.get("count", 1) <= 1))
    return out


def minimum_util(computed, minimum):
    if minimum <= 0.0:
        return 0.0
    ratio = min(minimum / computed, 1.0e6) if computed > 0 else 1.0e6
    return ratio if computed >= minimum else max(ratio, 1.0)


def entity_checks(doc: dict[str, Any], annex: str, approach: str) -> list[dict[str, Any]]:
    """🌐️ The catalogue cases that the snapshot entities (anchors, embedded walls, pile groups, laboratory series, layer water) raise, evaluated by the independent catalogue implementation."""
    out: list[dict[str, Any]] = []
    text = {"approach": approach, "situation": doc.get("designSituation") or "persistent"}
    gamma_w = 10000.0 if annex.lower() == "de" else 9810.0
    layers = {layer["id"]: layer for layer in doc.get("layers", [])}
    piles = {pile["id"]: pile for pile in doc.get("piles", [])}

    def util(demand, capacity):
        if capacity <= 1e-9:
            return 0.0 if demand <= 1e-9 else 1.0e6
        return demand / capacity

    def refused(entry, subject):
        out.append(open_input(f"en1997.{entry}.input.{subject}", "unverifiedBasis"))

    for a in doc.get("anchors", []):
        if a["designForce"] <= 0:
            out.extend(open_input(f"en1997.{key}.{a['id']}", "unverifiedBasis") for key in ("anc-01.pullout", "anc-02.pullout", "anc-03.a_d", "anc-04.tendon"))
            continue
        num = {f"ra{i + 1}": t["pullOutResistance"] for i, t in enumerate(a["tests"])}
        num.update(xi_a=a["testFactor"], a_d=a["designForce"])
        if a["tests"]:
            out.append({"id": f"en1997.anc-01.pullout.{a['id']}", "utilization": C.evaluate("ANC-01", annex, num, text)["pullout"]})
        else:
            refused("anc-01", a["id"])
        if min(a["fixedDiameter"], a["fixedLength"], a["bondStress"]) > 0:
            empirical = C.evaluate("ANC-02", annex, dict(d=a["fixedDiameter"], l_f=a["fixedLength"], tau_f=a["bondStress"], a_d=a["designForce"]), text)
            out.append({"id": f"en1997.anc-02.pullout.{a['id']}", "utilization": empirical["pullout"]})
        elif a["bondStress"] != 0 or not a["tests"]:
            out.append(open_input(f"en1997.anc-02.pullout.{a['id']}", "unverifiedBasis"))
        if a["tendonYieldForce"] <= 0:
            refused("anc-04", a["id"])
            continue
        tendon = C.evaluate("ANC-04", annex, dict(a_d=a["designForce"], p_t_k=a["tendonYieldForce"], l_min=a["minFreeLength"], l_free=a["freeLength"]), {**text, "tendon": a["tendon"]})
        out.append({"id": f"en1997.anc-04.tendon.{a['id']}", "utilization": tendon["tendon"]})
        out.append({"id": f"en1997.anc-04.free_length.{a['id']}", "utilization": tendon["free_length"]})

    for w in doc.get("embeddedWalls", []):
        num = dict(h=w["retainedHeight"], gamma=w["backfillGamma"], phi_deg=w["phiDeg"], delta_a_deg=w["deltaActiveDeg"], delta_p_deg=w["deltaPassiveDeg"], q=w["surcharge"])
        kind = "cantilever" if w["kind"] == "cantilever" else "free_earth"
        if kind != "cantilever":
            num["prop_depth"] = w["propDepth"]
        if w["undrainedStrength"] > 0:
            num.update(cu_k=w["undrainedStrength"], nc=5.14)
        result = C.evaluate("RW-07", annex, num, {**text, "kind": kind})
        out.append({"id": f"en1997.rw-07.embedment.{w['id']}", "utilization": util(result["t_design"], w["embedment"])})
        head = w["retainedHeight"] - doc.get("groundwaterLevel", 0.0)
        soil = layer_at(doc.get("layers", []), w["retainedHeight"] + 0.5 * w["embedment"])
        gwl = doc.get("groundwaterLevel", 0.0)
        if w["embedment"] > 1e-6 and gwl < w["retainedHeight"] + w["embedment"] and not covered(doc.get("layers", []), w["retainedHeight"] + 0.5 * w["embedment"]):
            out.append(open_input(f"en1997.input.embeddedWalls.{w['id']}"))
        if w["embedment"] > 1e-6 and gwl < w["retainedHeight"] + w["embedment"] and soil is not None:
            level, foot = max(gwl, 0.0), w["retainedHeight"] + w["embedment"]
            light = min((l["gammaPrime"] for l in doc["layers"] if l["depthTop"] < foot - 1e-9 and l["depthBottom"] > level + 1e-9), default=soil["gammaPrime"])
            heavier = sum(max(l["gammaPrime"] - light, 0.0) * max(min(l["depthBottom"], w["retainedHeight"]) - max(l["depthTop"], level), 0.0) for l in doc["layers"])
            wet = C.evaluate("RW-12", annex, {**num, "q": w["surcharge"] + heavier, "gamma_w": gamma_w, "gamma_sat": light + gamma_w, "z_w": max(gwl, 0.0), "z_wf": max(w["retainedHeight"], gwl), "t_provided": w["embedment"]}, {**text, "kind": kind, "water_table": "level"})
            out.append({"id": f"en1997.rw-12.embedment.{w['id']}", "utilization": wet["embedment"]})
        if head > 1e-6 and w["embedment"] > 1e-6 and soil is not None:
            dredge, toe = w["retainedHeight"], w["retainedHeight"] + w["embedment"]
            buoyant = min((l["gammaPrime"] for l in doc["layers"] if l["depthTop"] < toe - 1e-9 and l["depthBottom"] > dredge + 1e-9), default=soil["gammaPrime"])
            piping = C.evaluate("HYD-02", annex, dict(delta_h=head, gamma_prime=buoyant, gamma_w=gamma_w, d_embed=w["embedment"]), text)
            out.append({"id": f"en1997.hyd-02.piping.{w['id']}", "utilization": piping["piping"]})
            flow = C.evaluate("HYD-03", annex, dict(delta_h=head, gamma_prime=buoyant, gamma_w=gamma_w, d_embed=w["embedment"], t_layer=max(reached_depth(doc) - w["retainedHeight"], 2 * w["embedment"]), cells=8), text)
            out.append({"id": f"en1997.hyd-03.heave_prism.{w['id']}", "utilization": flow["heave_prism"]})
            out.append({"id": f"en1997.hyd-03.piping.{w['id']}", "utilization": flow["piping"]})

    for g in doc.get("pileGroups", []):
        pile = piles.get(g["pileId"])
        if pile is None:
            continue
        d, s_, m, n = pile["diameter"], g["spacing"], g["rows"], g["columns"]
        if min(d, s_, m, n) <= 0:
            refused("pile-06", g["id"])
            continue
        num = dict(m=m, n=n, s=s_, sx=s_, sy=s_, nc=g.get("blockBearingFactor") or 9.0, d=d, v=g["capVertical"], mx=g["capMomentX"], my=g["capMomentY"], r_c_d=min(g["singleResistance"], compression_resistance(pile, annex, approach, text["situation"])),
                   block_b=(n - 1) * s_ + d, block_l=(m - 1) * s_ + d, cu_h_sum=g["shaftCohesionSum"], cu_b=g["baseCohesion"])
        result = C.evaluate("PILE-06", annex, num, text)
        unloaded = g["capVertical"] == 0
        out.append(open_input(f"en1997.pile-06.max_pile.{g['id']}", "unverifiedBasis") if unloaded and result["max_pile"] <= 1.0 else {"id": f"en1997.pile-06.max_pile.{g['id']}", "utilization": result["max_pile"]})
        if result["n_min"] < 0:
            out.append({"id": f"en1997.pile-06.tension.{g['id']}", "utilization": -result["n_min"] / max(shaft_resistance(pile) / G.factors(annex, approach, text["situation"])["gamma_st"], 1.0)})
        if "block" in result:
            out.append({"id": f"en1997.pile-06.block.{g['id']}", "utilization": result["block"]})
        elif unloaded:
            out.append(open_input(f"en1997.pile-06.block.{g['id']}", "unverifiedBasis"))

    for t in doc.get("labTests", []):
        layer = layers.get(t["layerId"])
        if t["kind"] == "oedometer" or layer is None:
            continue
        pts = t["points"]
        if len(pts) < 3:
            refused("gi-17", t["id"])
        if len(pts) < (2 if t["kind"] == "triaxial" else 3):
            refused("gi-11" if t["kind"] == "triaxial" else "gi-12", t["id"])
            continue
        if t["kind"] == "triaxial":
            num = {**{f"p{i + 1}": p["normalStress"] for i, p in enumerate(pts)}, **{f"q{i + 1}": p["shearStress"] for i, p in enumerate(pts)}}
            result, entry = C.evaluate("GI-11", annex, num, text), "gi-11"
        else:
            num = {**{f"sigma{i + 1}": p["normalStress"] for i, p in enumerate(pts)}, **{f"tau{i + 1}": p["shearStress"] for i, p in enumerate(pts)}}
            result, entry = C.evaluate("GI-12", annex, num, text), "gi-12"
        measured = all(p["normalStress"] != 0 and p["shearStress"] != 0 for p in pts) and any_strength(layer)
        out.append(resting({"id": f"en1997.{entry}.phi_layer.{t['id']}", "utilization": util(layer["phiPrimeDeg"], result["phi_deg"])}, measured))
        out.append(resting({"id": f"en1997.{entry}.c_layer.{t['id']}", "utilization": util(layer["cohesionEffective"], max(result["c"], 0.0))}, measured))
        if len(pts) < 3:
            continue
        bound = C.evaluate("GI-17", annex, {**num, "phi_assumed_deg": layer["phiPrimeDeg"], "c_assumed": layer["cohesionEffective"]}, {**text, "kind": "triaxial" if t["kind"] == "triaxial" else "shear"})
        if bound["phi_k_deg"] <= 0.0:
            out.append(open_input(f"en1997.gi-17.{'input' if measured else 'phi_assumed'}.{t['id']}", "unverifiedBasis"))
            continue
        out.append(resting({"id": f"en1997.gi-17.phi_assumed.{t['id']}", "utilization": bound["phi_assumed"]}, measured))
        out.append(resting({"id": f"en1997.gi-17.c_assumed.{t['id']}", "utilization": bound["c_assumed"]}, measured))

    for w in doc.get("layerWaters", []):
        layer = layers.get(w["layerId"])
        if layer is None:
            continue
        if w["headDifference"] == 0:
            out.append(open_input(f"en1997.hyd-01.heave.{w['id']}", "unverifiedBasis"))
            continue
        if min(w["headDifference"], w["flowLength"], layer["gammaPrime"]) <= 0:
            refused("hyd-01", w["id"])
            continue
        result = C.evaluate("HYD-01", annex, dict(delta_h=w["headDifference"], l_flow=w["flowLength"], gamma_prime=layer["gammaPrime"], gamma_w=gamma_w), text)
        out.append({"id": f"en1997.hyd-01.heave.{w['id']}", "utilization": result["heave"]})
    out.extend(lateral_and_seismic_checks(doc, annex, approach, text["situation"]))
    return out


LATERAL_LIMIT_M = 0.010
SEISMIC_GAMMA = 1.0


def lateral_head_deflection(ei, k_h, d, length, head_load):
    """🪵️ Head deflection of a finite free-tip pile on a Winkler foundation: `scipy.integrate.solve_bvp` of EI·y'''' + k_h·D·y = 0 with y'' = 0, y''' = H/EI at the head and a free tip."""
    import numpy as np
    from scipy.integrate import solve_bvp

    ks = k_h * d
    x = np.linspace(0.0, length, 400)
    solution = solve_bvp(lambda _, s: np.vstack([s[1], s[2], s[3], -ks / ei * s[0]]), lambda a, b: np.array([a[2], a[3] - head_load / ei, b[2], b[3]]), x, np.zeros((4, x.size)), tol=1e-12, max_nodes=200000)
    assert solution.status == 0, "solve_bvp did not converge"
    return float(solution.sol(0.0)[0])


def winkler_critical_load(ei, length, line_stiffness, nodes=800):
    """🪵️ Elastic critical load of a pinned beam on a Winkler foundation: smallest generalised eigenvalue of the finite-difference stiffness matrix (`scipy.linalg.eigh`)."""
    import numpy as np
    from scipy.linalg import eigh

    h, n = length / nodes, nodes - 1
    second = (np.diag(-2.0 * np.ones(n)) + np.diag(np.ones(n - 1), 1) + np.diag(np.ones(n - 1), -1)) / h**2
    geometric = (np.diag(2.0 * np.ones(n)) - np.diag(np.ones(n - 1), 1) - np.diag(np.ones(n - 1), -1)) / h
    return float(eigh(ei * (second @ second.T) * h + line_stiffness * h * np.eye(n), geometric, eigvals_only=True, subset_by_index=[0, 0])[0])


def seismic_wedge_thrust(gamma, h, phi_deg, delta_deg, kh, vertical, surcharge=0.0, batter_deg=0.0, slope_deg=0.0):
    """🌋 Mononobe-Okabe thrust by maximising the sliding-wedge force polygon over the plane angle with `scipy.optimize.minimize_scalar`, independent of the closed form. The wedge lies between the wall back through the heel, leaning by the batter, the plane through the heel and the ground line rising by the slope from the wall top; a surcharge scales its weight."""
    from scipy.optimize import minimize_scalar

    phi, batter, slope = math.radians(phi_deg), math.radians(batter_deg), math.radians(slope_deg)
    inclination = math.radians(delta_deg) + batter
    top = (-h * math.tan(batter), h)

    def thrust(rho):
        a, b = -math.sin(rho) + math.tan(phi) * math.cos(rho), math.cos(rho) + math.tan(phi) * math.sin(rho)
        length = (top[1] * math.cos(slope) - top[0] * math.sin(slope)) / math.sin(rho - slope)
        area = 0.5 * length * (top[1] * math.cos(rho) - top[0] * math.sin(rho))
        return (gamma + 2.0 * surcharge / h) * area * (kh * b - vertical * a) / (math.cos(inclination) * b - math.sin(inclination) * a)

    best = minimize_scalar(lambda rho: -thrust(rho), bounds=(slope + math.radians(1.0), math.radians(89.0)), method="bounded", options={"xatol": 1e-12})
    return -float(best.fun), math.degrees(best.x)


def active_coefficient(phi, delta, batter=0.0, slope=0.0):
    """🧱️ Active coefficient of the static wedge; the level ground and vertical back keep the trial wedge of the geometry module."""
    if batter == 0.0 and slope == 0.0:
        return G.ka_coulomb(phi, delta)
    return seismic_wedge_thrust(1.0, 1.0, phi, delta, 0.0, 1.0, 0.0, batter, slope)[0] * 2.0


def wall_ground(wall):
    """⛰️ The entered batter of the back, slope of the ground and height the thrust acts on: the ground above the heel."""
    batter, slope = wall.get("backBatterDeg") or 0.0, wall.get("backfillSlopeDeg") or 0.0
    return batter, slope, wall["height"] + wall["baseWidth"] * math.tan(math.radians(slope))


def seismic_wall_sliding(wall, psi):
    """🌋 Base sliding of a wall with the share psi of its surcharge on the wedge, under the pseudo-static thrust of the more onerous vertical sign (inertia of the wall k_h·W included), partial factor 1.0 (unverified); `None` where theta exceeds phi and no limit equilibrium exists."""
    phi = min(max(wall["backfillPhiDeg"], 0.0), 50.0)
    delta = min(max(wall["wallFrictionDeg"], 0.0), phi)
    kh, kv = abs(wall["seismicKh"]), wall.get("seismicKv", 0.0)
    batter, slope, h = wall_ground(wall)
    weight = wall["verticalPermanent"] + wall["stemThickness"] * (wall["height"] + wall["baseWidth"]) * max(wall["concreteGamma"], 1000.0)
    best = None
    for sign in (1.0, -1.0):
        vertical = 1.0 - sign * kv
        if math.radians(phi - slope) - math.atan(kh / vertical) < 0.0:
            return None
        thrust, _ = seismic_wedge_thrust(wall["backfillGamma"], h, phi, delta, kh, vertical, psi * max(wall["surcharge"], 0.0), batter, slope)
        if best is None or thrust > best[0]:
            best = (thrust, vertical)
    thrust, vertical = best
    demand = thrust * math.cos(math.radians(delta + batter)) + wall["horizontalPermanent"] + kh * weight
    resistance = (weight * vertical + thrust * math.sin(math.radians(delta + batter))) * math.tan(math.radians(wall["baseFrictionDeg"] if wall.get("baseFrictionDeg") is not None else phi))
    return demand / (resistance / SEISMIC_GAMMA)


def design_situations(doc):
    """🗓️ The situation of the document and those of its footing load cases."""
    own = doc.get("designSituation") or "persistent"
    return list(dict.fromkeys([own] + [lc.get("designSituation") or own for footing in doc.get("footings", []) for lc in footing.get("loadCases", [])]))


def row_shares(rows, kind, annex):
    """🌊️ The variable actions of a pile or an uplift case as (effect, psi_0) in one effect."""
    return [(a[kind], psi_table()[REGISTRY_PSI[a["category"]]][str(annex).lower() == "de"]) for a in rows]


def enumerated(rows, kind, annex):
    """🎚️ Every combined value of one effect: each action leads once with 1, the others have psi_0, each is present or absent."""
    shares = row_shares(rows, kind, annex)
    return [sum(x * s[0] for x, s in zip(factors, shares)) for led in led_factors([(v, 0.0, 0.0, psi) for v, psi in shares]) for factors in led]


def axial_actions(f, pile, annex):
    """🪵️ Largest design compression and tension of a pile over all combinations; a negative action of one kind acts as the other."""
    rows = pile["variableActions"]
    c, t = pile.get("compressionPermanent", 0.0), pile.get("tensionPermanent", 0.0)
    down, up = enumerated(rows, "compression", annex), enumerated(rows, "tension", annex)
    worst = lambda g, qs, sign: max(G.largest(f, sign * g, sign * q) for q in qs)
    return max(worst(c, down, 1.0), worst(t, up, -1.0), 0.0), max(worst(t, up, 1.0), worst(c, down, -1.0), 0.0)


def shaft_resistance(pile):
    """🪵️ Characteristic shaft resistance of one pile from the profiles, bounded by the model value."""
    model = pile.get("alphaS", 0.7) * math.pi * pile["diameter"] * pile.get("unitShaftResistance", 0.0) * pile["length"]
    shafts = [t["shaftResistance"] for t in pile.get("testProfiles") or []] or [model]
    x3, x4 = xi_ground(len(shafts))
    return min(C.characteristic(shafts, x3, x4)[2], model / max(xi_ground(1)))


def compression_resistance(pile, annex, approach, situation):
    """🪵️ Design compression resistance of one pile from its profiles, bounded by the model value."""
    profiles, area = pile.get("testProfiles") or [], math.pi * pile["diameter"] ** 2 / 4
    base = pile.get("unitBaseResistance", 0.0) * area
    gb, gs, x3, x4 = pile_factors(pile.get("pileType", "bored"), max(len(profiles), 1), G.factors(annex, approach, situation), approach)
    tip = min(C.characteristic([t["baseResistance"] for t in profiles] or [base], x3, x4)[2], base / max(xi_ground(1)))
    return max(tip / gb + shaft_resistance(pile) / gs, 1.0 / max(pile.get("count", 1), 1))


def open_input(check, status="fail"):
    """🕳️ A verification whose declared demand lacks an input: no number, only the verdict (a failure counts as 1)."""
    return {"id": check, "utilization": 1.0 if status == "fail" else 0.0, "status": status}


def resting(row, *given):
    """🕳️ A kept limit that rests on an entry of 0 proves nothing: the row stays open; an exceeded limit is a failure with or without the entry."""
    if all(given) or (row["status"] == "fail" if "status" in row else row["utilization"] > 1.0 + 1e-9):
        return row
    return {**row, "status": "unverifiedBasis"}


def acting(rows, *effects):
    """🌊️ Whether every listed variable action states a load; an action without any effect is a forgotten entry."""
    return all(any(a.get(effect, 0.0) != 0 for effect in effects) for a in rows)


def case_loaded(lc):
    """🏋️ Whether a load case states its permanent vertical load and a load in every variable action."""
    return lc.get("verticalPermanent", 0.0) != 0 and acting(lc.get("variableActions", []), "vertical", "horizontal", "moment")


def carries_load(footing):
    """🏋️ Whether every load case is loaded; a footing carries at least its own weight, so 0 or no load case is a missing entry."""
    cases = footing.get("loadCases", [])
    return bool(cases) and all(map(case_loaded, cases))


def pile_permanent(pile):
    """🏋️ Whether a pile states a permanent axial load, compression or tension."""
    return pile.get("compressionPermanent", 0.0) != 0 or pile.get("tensionPermanent", 0.0) != 0


def pile_loaded(pile):
    """🏋️ Whether a pile states a permanent axial load and a load in every variable action."""
    return pile_permanent(pile) and acting(pile.get("variableActions", []), "compression", "tension")


def has_strength(layer):
    """⛰️ Whether a layer states a drained strength, friction or cohesion (EN 1997-1 11.5.1 needs one along every slip surface)."""
    return layer.get("phiPrimeDeg", 0.0) > 0 or layer.get("cohesionEffective", 0.0) > 0


def any_strength(layer):
    """⛰️ Whether a layer states a strength at all, drained or undrained."""
    return any(layer.get(key, 0.0) != 0 for key in ("phiPrimeDeg", "cohesionEffective", "cohesionUndrained"))


def bound_failures(doc):
    """📏️ One failure per number outside the bounds that the snapshot schema itself declares."""
    import json
    from pathlib import Path

    schema = json.loads((Path(__file__).resolve().parents[2] / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"))
    out = []

    def visit(row, rules, key):
        for field, rule in rules["properties"].items():
            value = row.get(field)
            if rule.get("type") == "array" and "$ref" in rule["items"]:
                for item in value or []:
                    visit(item, schema["$defs"][rule["items"]["$ref"].split("/")[-1]], f"{key}.{field}.{item['id']}".removeprefix("."))
            elif rule.get("type") in ("number", ["number", "null"]) and value is not None:
                if value < rule.get("minimum", -math.inf) or value <= rule.get("exclusiveMinimum", -math.inf) or value > rule.get("maximum", math.inf) or value >= rule.get("exclusiveMaximum", math.inf):
                    out.append(open_input(f"en1997.input.{field}.{key or 'project'}"))

    visit(doc, schema, "")
    return out


def covered(layers, depth):
    """🌍️ Whether an entered soil layer contains the depth."""
    return any(layer["depthTop"] <= depth <= layer["depthBottom"] for layer in layers)


def lateral_and_seismic_checks(doc, annex, approach, situation):
    """🌋 PILE-04 lateral deflection, PILE-07 buckling and the seismic wall sliding of the entities, from third-party numerics (scipy boundary value solver, scipy eigenvalue solver, scipy scalar optimiser)."""
    out = []
    for pile in doc.get("piles", []):
        ei, k_h = pile.get("bendingStiffnessEi", 0.0), pile.get("horizontalSubgradeModulus", 0.0)
        d, length, head = pile["diameter"], pile["length"], abs(pile.get("lateralHeadLoad", 0.0))
        if head > 0:
            check = f"en1997.pile-04.deflection.{pile['id']}"
            out.append({"id": check, "utilization": lateral_head_deflection(ei, k_h, d, length, head) / LATERAL_LIMIT_M} if min(ei, k_h, d, length) > 0 else open_input(check))
        n_ed = max(axial_actions(G.factors(annex, approach, s), pile, annex)[0] for s in design_situations(doc)) / max(pile.get("count", 1), 1)
        check = f"en1997.pile-07.buckling.{pile['id']}"
        ratio = 0.0 if n_ed <= 0 else n_ed / winkler_critical_load(ei, length, k_h * d) if min(ei, length) > 0 else None
        if ratio is None or (not pile_loaded(pile) and ratio <= 1.0):
            out.append(open_input(check, "unverifiedBasis"))
        elif n_ed > 0:
            out.append({"id": check, "utilization": ratio})
    for wall in doc.get("retainingWalls", []):
        if min(wall["height"], wall["backfillGamma"]) <= 0:
            out.append(open_input(f"en1997.input.retainingWalls.{wall['id']}"))
        if wall.get("seismicKh", 0.0) == 0 and wall.get("seismicKv", 0.0) != 0:
            out.append(open_input(f"en1998.5.7.3.seismic-sliding.{wall['id']}"))
        if wall.get("seismicKh", 0.0) != 0 and wall["height"] > 0:
            full, bare = seismic_wall_sliding(wall, 1.0), seismic_wall_sliding(wall, 0.0)
            if full is None:
                out.append(open_input(f"en1998.5.7.3.seismic-sliding.{wall['id']}", "unverifiedBasis"))
            else:
                open_share = max(full, bare) > 1.0 >= bare
                out.append({"id": f"en1998.5.7.3.seismic-sliding.{wall['id']}", "utilization": max(full, bare), **({"status": "unverifiedBasis"} if open_share else {})})
    return out


def plan(footing, place):
    """🧱️ The base of a placed footing in plan as a shapely polygon."""
    from shapely import affinity
    from shapely.geometry import box

    b, l = footing["width"] / 2, footing["length"] / 2
    return affinity.translate(affinity.rotate(box(-b, -l, b, l), place.get("yaw", 0.0), origin=(0, 0), use_radians=True), place["x"], place["y"])


def sls_pair_checks(doc, layers, gwl):
    """📏️ Angular distortion, relative rotation and tilt from the footing placements with the neighbours superposed (scipy.integrate.dblquad of the Boussinesq kernel); the settlement plane is fitted with numpy.linalg.lstsq (third party)."""
    import numpy as np

    places = {p["id"]: p for p in doc.get("placements", [])}
    footings = [f for f in doc.get("footings", []) if f["id"] in places and f["width"] > 1e-6 and f["length"] > 1e-6]
    if len(footings) < 2 or not layers:
        return []
    gaps = [open_input(f"en1997.6.6.placement.{f['id']}", "unverifiedBasis") for f in doc["footings"] if f["id"] not in places]
    for i, a in enumerate(footings):
        for b in footings[i + 1:]:
            if math.hypot(places[a["id"]]["x"] - places[b["id"]]["x"], places[a["id"]]["y"] - places[b["id"]]["y"]) < 1e-6:
                gaps.append(open_input(f"en1997.6.6.coincident.{a['id']}.{b['id']}"))
        beside = [b for b in footings[i + 1:] if math.hypot(places[a["id"]]["x"] - places[b["id"]]["x"], places[a["id"]]["y"] - places[b["id"]]["y"]) >= 1e-6 and plan(a, places[a["id"]]).intersection(plan(b, places[b["id"]])).area > 1e-6]
        gaps.extend(open_input(f"en1997.6.6.overlap.{a['id']}.{b['id']}", "unverifiedBasis") for b in beside[:1])
    values = {"oed": [], "el": []}
    for f in footings:
        b, l, d = f["width"], f["length"], f["embedment"]
        q = service_pressure(f, doc["annex"])
        values["oed"].append(stress_sublayers(layers, b, l, d, q, gwl)[0])
        values["el"].append(elastic_layered(layers, b, l, d, q))
    values = interaction_settlements(layers, footings, places, values, doc["annex"])
    out = gaps
    cut = {"oed": [remaining_stress_ratio(layers, f["width"], f["length"], f["embedment"], service_pressure(f, doc["annex"]), gwl) > 0.2 for f in footings],
           "el": [averaging_depth_uncovered(layers, f["width"], f["embedment"]) for f in footings]}

    def ratio(check, utilization, short):
        out.append(resting({"id": check, "utilization": utilization, **({"status": "unverifiedBasis"} if short and utilization <= 1.0 else {})}, *map(carries_load, footings)))

    beta_limit, tilt_limit = 0.002, 0.004
    xy = np.array([[places[f["id"]]["x"], places[f["id"]]["y"]] for f in footings])
    for method, s in values.items():
        s = np.array(s)
        plane = None
        if len(footings) >= 3:
            design = np.column_stack([np.ones(len(footings)), xy[:, 0], xy[:, 1]])
            if np.linalg.matrix_rank(design) == 3:
                plane = np.linalg.lstsq(design, s, rcond=None)[0]
        for i in range(len(footings)):
            for j in range(i + 1, len(footings)):
                d_xy = xy[j] - xy[i]
                length = float(np.hypot(*d_xy))
                if length < 1e-6:
                    continue
                delta = float(s[j] - s[i])
                ids = f"{footings[i]['id']}.{footings[j]['id']}"
                ratio(f"en1997.6.6.angular.{method}.{ids}", abs(delta) / length / beta_limit, cut[method][i] or cut[method][j])
                if plane is not None:
                    ratio(f"en1997.6.6.rotation.{method}.{ids}", abs(delta / length - float(plane[1] * d_xy[0] + plane[2] * d_xy[1]) / length) / beta_limit, any(cut[method]))
        if plane is not None:
            tilt = float(math.hypot(plane[1], plane[2]))
        else:
            tilt = abs(float(s[1] - s[0])) / float(np.hypot(*(xy[1] - xy[0])))
        ratio(f"en1997.6.6.tilt.{method}", tilt / tilt_limit, any(cut[method]))
    return out


def precaution_status(exceeded, load_case):
    """🧾️ EN 1997-1 6.5.4: recorded precautions (reference, assessment) concluded as adequate meet the clause at every eccentricity; concluded as inadequate they fail a resultant beyond B/3. Beyond B/3 everything else is open; within it the row has no status of its own, because it rests on the registry row of the third."""
    recorded = all((load_case.get(key) or "").strip() for key in ("precautionReference", "precautionAssessment"))
    conclusion = load_case.get("precautionConclusion") if recorded else None
    if conclusion == "adequate":
        return {"status": "pass"}
    if not exceeded:
        return {}
    return {"status": "fail" if conclusion == "inadequate" else "unverifiedBasis"}


def evaluate(doc: dict[str, Any]) -> dict[str, Any]:
    """🔁️ The checks of a document; design approach 1 verifies both combinations (EN 1997-1 2.4.7.3.4.2), so each check keeps the worse one, a failure first."""
    if G.approach_key(doc.get("designApproach", "da2")) not in ("da1c1", "da1c2"):
        return combination(doc)
    worst: dict[str, dict[str, Any]] = {}
    for approach in ("da1str", "da1geo"):
        for row in combination({**doc, "designApproach": approach})["checks"]:
            key = lambda c: (c.get("status") == "fail" or ("status" not in c and c["utilization"] > 1.0 + 1e-9), c["utilization"])
            held = worst.get(row["id"])
            if held is None or key(row) > key(held):
                worst[row["id"]] = row
    return {"ok": True, "checks": list(worst.values())}


REGISTRY_PSI = {"residential": "residential", "office": "office", "congregation": "congregation", "retail": "retail", "storage": "storage", "trafficLight": "traffic_light", "trafficHeavy": "traffic_heavy", "roof": "roof", "snow": "snow", "snowHigh": "snow_high", "wind": "wind", "temperature": "temperature", "roadTraffic": "road_traffic", "footbridgeCrowd": "footbridge_crowd", "railTraffic": "rail_traffic", "windBridge": "wind_bridge", "temperatureBridge": "temperature_bridge", "other": "variable_other"}


@functools.lru_cache(maxsize=None)
def psi_table():
    """🔑️ The combination values psi_0 of the shared registry as {key: (EN, DE)}."""
    here = pathlib.Path(__file__).resolve()
    path = next(p for p in here.parents if (p / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json").is_file()) / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
    found, stack = {}, [json.loads(path.read_text(encoding="utf8"))]
    while stack:
        node = stack.pop()
        if isinstance(node, dict):
            key = str(node.get("id", ""))
            if key.startswith("ndp.en1990.psi.") and key.endswith(".0"):
                found[key[len("ndp.en1990.psi."):-2]] = (node["recommended"], node["naDe"])
            stack.extend(node.values())
        elif isinstance(node, list):
            stack.extend(node)
    return found


def variable_shares(lc, annex):
    """🌊️ The variable actions of a load case as (vertical, horizontal, moment, psi_0, horizontal along the length, moment along the length)."""
    german = str(annex).lower() == "de"
    return [(a["vertical"], a["horizontal"], a["moment"], psi_table()[REGISTRY_PSI[a["category"]]][german], a.get("horizontalLengthwise") or 0.0, a.get("momentLengthwise") or 0.0) for a in lc["variableActions"]]


def led_factors(shares):
    """🎚️ The factors of every combination of the variable actions, by full enumeration: one leads with 1, the others have psi_0, each is present or absent; returned per leading action."""
    for lead in range(max(len(shares), 1)):
        led = [1.0 if i == lead else s[3] for i, s in enumerate(shares)]
        yield [tuple(a * b for a, b in zip(led, on)) for on in itertools.product((0.0, 1.0), repeat=len(shares))]


def combined(factors, shares, kind):
    return sum(x * s[kind] for x, s in zip(factors, shares))


def permanent_effects(lc):
    return tuple(lc.get(f"{kind}Permanent", 0.0) for kind in ("vertical", "horizontal", "moment")) + tuple(lc.get(f"{kind}PermanentLengthwise") or 0.0 for kind in ("horizontal", "moment"))


def service_pressure(footing, annex):
    """📐️ Largest vertical load of the characteristic combination over the base area."""
    area = max(footing["width"] * footing["length"], 1e-9)
    return max([(permanent_effects(lc)[0] + max(combined(x, shares, 0) for led in led_factors(shares) for x in led)) / area for lc in footing.get("loadCases", []) for shares in [variable_shares(lc, annex)]] + [0.0])


def footing_actions(f, permanent, shares):
    """🦶️ Every (V, |H_B|, |M_B|, |H_L|, |M_L|): each variable action leads once, V has its own favourable or unfavourable factors, the horizontal forces and moments share those of one combination."""
    vg, q, out = permanent[0], f["gamma_q"], set()
    sides = list(zip(permanent[1:], (1, 2, 4, 5)))
    for led in led_factors(shares):
        vertical = {a * vg + q * combined(x, shares, 0) for a in (f["gamma_g"], 1.0) for x in led}
        joint = {tuple(abs(g * own + q * combined(x, shares, kind)) for own, kind in sides) for g in (f["gamma_g"], 1.0) for x in led}
        out |= {(v, *rest) for v in vertical for rest in joint}
    return sorted(out)


def characteristic_eccentricity(lc, shares, along=False):
    """📏️ Largest |M / V| of the characteristic combination across the width or along the length, V and M with their own present or absent parts."""
    effects = permanent_effects(lc)
    vg, mg, kind = effects[0], effects[4 if along else 2], 5 if along else 2
    return max(abs(mg + combined(x, shares, kind)) / max(vg + combined(y, shares, 0), 1.0) for led in led_factors(shares) for x in led for y in led)


def governing_utilisation(actions, resistance):
    """🏛️ Largest V / R over the combinations; a base without compression has no resistance."""
    return max(v / max(resistance(v, h, m / max(v, 1.0), hl, ml / max(v, 1.0)), 1.0) if v > 0 else max(abs(v), math.hypot(h, hl)) for v, h, m, hl, ml in actions)


def characteristic_phi(layers, layer, depth, gwl):
    """🔨️ Friction angle of a layer at a depth: the stated one, not above the smallest correlation of its soundings."""
    derived = investigation_phi(layer, sounding_overburden(layers, layer, depth, gwl))
    return layer["phiPrimeDeg"] if derived is None else min(layer["phiPrimeDeg"], derived)


def layers_below(layers, footing, lc, base, phi, actions, f, gwl, loaded):
    """🪨️ `6.5.bearing.below`: the least favourable weaker layer below the bearing one under the load spread 2:1 (half the depth to each side), with the weight of the ground in the spread and the lever of the horizontal force. Own assumption, so a kept limit stays open."""
    d, b, l = footing["embedment"], footing["width"], footing["length"]
    ratios, given = [], True
    for deeper in layers:
        top, clay = deeper["depthTop"], is_cohesive(deeper) and deeper.get("cohesionUndrained", 0.0) > 0
        if top <= d + 1e-9 or deeper["id"] == base["id"]:
            continue
        angle, cohesion = characteristic_phi(layers, deeper, top, gwl), deeper.get("cohesionEffective", 0.0)
        if not (angle < phi - 1e-9 or cohesion < base.get("cohesionEffective", 0.0) - 1e-9 or clay):
            continue
        given = given and any_strength(deeper)
        z = top - d
        wide, long, stress = b + z, l + z, effective_stress(layers, top, gwl)
        ground = f["gamma_g"] * max(stress - effective_stress(layers, d, gwl), 0.0) * wide * long
        below = effective_gamma_below(deeper["gamma"], deeper["gammaPrime"], top, gwl, wide)

        def resistance(v, h, e, h_l, e_l):
            def cohesive(strength, gamma_c):
                bb, ll = G.eff_dims(wide, long, e, e_l)
                design = strength / gamma_c
                return G.bearing_undrained(wide, long, top, 0.0, v, h, h_l, e, e_l, design, min(below * top, stress) / f["gamma_gamma"])["r_k"] if math.hypot(h, h_l) <= bb * ll * design else 0.0

            found = [cohesive(deeper["cohesionUndrained"], f["gamma_cu"])] if clay else []
            if angle >= 1.0:
                try:
                    found.append(G.bearing_drained(wide, long, top, 0.0, v, h, h_l, e, e_l, math.degrees(math.atan(math.tan(R(angle)) / f["gamma_phi"])), cohesion / f["gamma_c"], below / f["gamma_gamma"], stress / f["gamma_gamma"])["r_k"])
                except ValueError:
                    found.append(0.0)
            elif cohesion > 0.0:
                found.append(cohesive(cohesion, f["gamma_cu"]))
            least = min(found, default=0.0)
            return least / f["gamma_r_v"]

        ratios.append(governing_utilisation([(v + ground, h, m + h * z, hl, ml + hl * z) for v, h, m, hl, ml in actions], resistance))
    if not ratios:
        return []
    check = f"en1997.6.5.bearing.below.{footing['id']}.{lc['id']}"
    if not given:
        return [open_input(check, "unverifiedBasis")]
    return [resting({"id": check, "utilization": max(ratios), **({"status": "unverifiedBasis"} if max(ratios) <= 1.0 else {})}, loaded)]


def combination(doc: dict[str, Any]) -> dict[str, Any]:
    checks = bound_failures(doc)
    approach, annex = doc.get("designApproach", "da2"), doc.get("annex", "de")
    layers, gwl, gk = doc.get("layers", []), doc.get("groundwaterLevel", 0.0), doc.get("geotechnicalCategory", 2)
    situations = design_situations(doc)

    for layer in layers:
        if layer["gammaPrime"] == 0 or not any_strength(layer):
            checks.append(open_input(f"en1997.layer.model.{layer['id']}", "unverifiedBasis"))
        overburden = sounding_overburden(layers, layer, (layer["depthTop"] + layer["depthBottom"]) / 2, gwl)
        sigma = max(overburden, 50000.0)
        if layer.get("cptQc", 0.0) > 0:
            checks.append(resting({"id": f"en1997.2.phi.cpt.{layer['id']}", "utilization": layer["phiPrimeDeg"] / max(phi_cpt(layer["cptQc"], sigma), 1e-6)}, any_strength(layer)))
        if layer.get("sptN", 0.0) > 0:
            checks.append(resting({"id": f"en1997.2.phi.spt.{layer['id']}", "utilization": layer["phiPrimeDeg"] / max(phi_spt(layer["sptN"], sigma), 1e-6)}, any_strength(layer)))
        derived = investigation_phi(layer, overburden)
        if derived is not None:
            checks.append(resting({"id": f"en1997.2.phi.derived.{layer['id']}", "utilization": layer["phiPrimeDeg"] / max(derived, 1e-6)}, any_strength(layer)))

    for footing in doc.get("footings", []):
        if not covered(layers, footing["embedment"]):
            checks.append(open_input(f"en1997.input.footings.{footing['id']}"))
        layer = next((l for l in layers if l["depthTop"] <= footing["embedment"] < l["depthBottom"]), layer_at(layers, footing["embedment"]))
        if layer is None:
            continue
        d, b, l = footing["embedment"], footing["width"], footing["length"]
        phi = characteristic_phi(layers, layer, d, gwl)
        overburden = effective_stress(layers, d, gwl)
        g_below = effective_gamma_below(layer["gamma"], layer["gammaPrime"], d, gwl, b)
        if not footing.get("loadCases"):
            checks.append(open_input(f"en1997.footing.{footing['id']}.loads", "unverifiedBasis"))
        for lc in footing.get("loadCases", []):
            sit = lc.get("designSituation") or doc.get("designSituation") or "persistent"
            f = G.factors(annex, approach, sit)
            shares = variable_shares(lc, annex)
            actions = footing_actions(f, permanent_effects(lc), shares)
            hd = math.hypot(max(a[1] for a in actions), max(a[3] for a in actions))
            short = G.situation_key(sit) in ("T", "A")
            undrained = is_cohesive(layer) and short and layer.get("cohesionUndrained", 0.0) > 0
            area = b * l

            def resistance_undrained(cu):
                def resistance(v, h, e, h_l, e_l):
                    bb, ll = G.eff_dims(b, l, e, e_l)
                    cud = cu / f["gamma_cu"]
                    return G.bearing_undrained(b, l, d, 0.0, v, h, h_l, e, e_l, cud, min(g_below * d, overburden) / f["gamma_gamma"])["r_k"] / f["gamma_r_v"] if math.hypot(h, h_l) <= bb * ll * cud else 0.0

                return resistance

            def resistance_drained(v, h, e, h_l, e_l):
                phid = math.degrees(math.atan(math.tan(R(phi)) / f["gamma_phi"]))
                try:
                    return G.bearing_drained(b, l, d, footing.get("baseInclinationDeg", 0.0), v, h, h_l, e, e_l, phid, layer.get("cohesionEffective", 0.0) / f["gamma_c"], g_below / f["gamma_gamma"], overburden / f["gamma_gamma"])["r_k"] / f["gamma_r_v"]
                except ValueError:
                    return 0.0

            if gk == 1 and layer["soilType"] != "fill":
                q_all = PRESUMPTIVE_GK1_PA[layer["soilType"]] * (1.0 + 0.1 * min(d, 3.0))
                resistance = lambda v, h, e, h_l, e_l: q_all * area / f["gamma_r_v"]
            else:
                resistance = resistance_undrained(layer["cohesionUndrained"]) if undrained else resistance_drained
            loaded, permanent = case_loaded(lc), lc.get("verticalPermanent", 0.0) != 0
            checks.append(resting({"id": f"en1997.6.5.bearing.{footing['id']}.{lc['id']}", "utilization": governing_utilisation(actions, resistance)}, loaded))
            checks.extend(layers_below(layers, footing, lc, layer, phi, actions, f, gwl, loaded))
            if undrained:
                rh = area * layer["cohesionUndrained"] / f["gamma_cu"] / f["gamma_r_h"]
            else:
                interface = footing.get("baseInterfaceFrictionDeg")
                measured = isinstance(interface, (int, float)) and math.isfinite(interface) and 0 <= interface < 90
                sliding_phi = min(interface, phi) if measured else phi
                rh = max(lc.get("verticalPermanent", 0.0) + f["gamma_q"] * min(combined(x, shares, 0) for led in led_factors(shares) for x in led), 0.0) * math.tan(R(sliding_phi)) / f["gamma_phi"] / f["gamma_r_h"]
            evidenced = not undrained and measured and bool((footing.get("baseInterfaceReference") or "").strip()) and d <= 0
            checks.append(resting({"id": f"en1997.6.5.3.sliding.{footing['id']}.{lc['id']}", "utilization": min(hd / rh, 1.0e6) if rh > 0 else (1.0e6 if hd > 0 else 0.0), **({} if undrained or evidenced else {"status": "unverifiedBasis"})}, loaded))
            if layer.get("cohesionUndrained", 0.0) > 0 or is_cohesive(layer):
                cu = max(layer.get("cohesionUndrained", 0.0), 1.0)
                checks.append(resting({"id": f"en1997.6.5.bearing.undrained.{footing['id']}.{lc['id']}", "utilization": governing_utilisation(actions, resistance_undrained(cu))}, loaded))
                checks.append(resting({"id": f"en1997.6.5.3.sliding.undrained.{footing['id']}.{lc['id']}", "utilization": hd / max(area * cu / f["gamma_cu"] / f["gamma_r_h"], 1.0)}, loaded))
            e_perm = lc.get("momentPermanent", 0.0) / max(lc.get("verticalPermanent", 0.0), 1.0)
            e_tot = characteristic_eccentricity(lc, shares)
            e_perm_l, e_tot_l = (lc.get("momentPermanentLengthwise") or 0.0) / max(lc.get("verticalPermanent", 0.0), 1.0), characteristic_eccentricity(lc, shares, True)
            largest = max(max(abs(e_perm), abs(e_tot)) / b, max(abs(e_perm_l), abs(e_tot_l)) / l)
            checks.append(resting({"id": f"en1997.6.5.4.eccentricity.{footing['id']}.{lc['id']}", "utilization": 3.0 * largest, **precaution_status(3.0 * largest > 1.0, lc)}, loaded))
            if annex.lower() == "de":
                checks.append(resting({"id": f"en1997.a6.6.5.kern.{footing['id']}.{lc['id']}", "utilization": 6 * (abs(e_perm) / b + abs(e_perm_l) / l)}, permanent))
                checks.append(resting({"id": f"en1997.a6.6.5.kern-total.{footing['id']}.{lc['id']}", "utilization": 3 * math.hypot(e_tot / b, e_tot_l / l)}, loaded))
        q_sls = service_pressure(footing, doc["annex"])
        placed = {p["id"]: p for p in doc.get("placements", [])}
        others = [f for f in doc["footings"] if f["id"] != footing["id"] and f["id"] in placed and f["width"] > 1e-6 and f["length"] > 1e-6] if footing["id"] in placed else []
        settled = interaction_settlements(layers, [footing, *others], placed, {"oed": [stress_sublayers(layers, b, l, d, q_sls, gwl)[0]] + [0.0] * len(others), "el": [elastic_layered(layers, b, l, d, q_sls)] + [0.0] * len(others)}, doc["annex"], 1)
        s, loaded_all = settled["oed"][0], all(carries_load(f) for f in (footing, *others))
        limit = footing.get("settlementLimit", 0.025)
        short = s <= limit and remaining_stress_ratio(layers, b, l, d, q_sls, gwl) > 0.2
        checks.append(resting({"id": f"en1997.6.6.settlement.{footing['id']}", "utilization": s / limit, **({"status": "unverifiedBasis"} if short else {})}, loaded_all))
        elastic = settled["el"][0] / limit
        checks.append(resting({"id": f"en1997.6.6.elastic.{footing['id']}", "utilization": elastic, **({"status": "unverifiedBasis"} if elastic <= 1.0 and averaging_depth_uncovered(layers, b, d) else {})}, loaded_all))
        z_min = footing["embedment"] + max(6.0, 3 * min(b, l))
        checks.append({"id": f"en1997.2.4.2.investigation.{footing['id']}", "utilization": minimum_util(reached_depth(doc), z_min)})

    checks.extend(investigation_extent_checks(doc, annex))
    checks.extend(sls_pair_checks(doc, layers, gwl))

    for pile in doc.get("piles", []):
        profiles = pile.get("testProfiles") or []
        a_base = math.pi * (pile["diameter"] / 2) ** 2
        if profiles:
            shafts, bases = [t["shaftResistance"] for t in profiles], [t["baseResistance"] for t in profiles]
        else:
            shafts = [pile.get("alphaS", 0.7) * math.pi * pile["diameter"] * pile.get("unitShaftResistance", 0.0) * pile["length"]]
            bases = [pile.get("unitBaseResistance", 0.0) * a_base]
        n = len(shafts)
        pile_model = (pile.get("unitBaseResistance", 0.0) * a_base, pile.get("alphaS", 0.7) * math.pi * pile["diameter"] * pile.get("unitShaftResistance", 0.0) * pile["length"])
        best_c, best_t = None, None
        for sit in situations:
            f = G.factors(annex, approach, sit)
            gb, gs, x3, x4 = pile_factors(pile.get("pileType", "bored"), n, f, approach)
            m3, m4 = xi_ground(1)
            rbk = min(C.characteristic(bases, x3, x4)[2], pile_model[0] / max(m3, m4))
            rsk = min(C.characteristic(shafts, x3, x4)[2], pile_model[1] / max(m3, m4))
            rcd = max((rbk / gb + rsk / gs) * pile.get("count", 1), 1.0)
            ned, ted = axial_actions(f, pile, annex)
            u = ned / rcd
            best_c = u if best_c is None or u > best_c else best_c
            if ted > 1.0 or pile.get("tensionPermanent", 0.0) > 0 or any(a["tension"] > 0 for a in pile["variableActions"]):
                rtd = max(rsk / f["gamma_st"] * pile.get("count", 1), 1.0)
                best_t = ted / rtd if best_t is None or ted / rtd > best_t else best_t
        checks.append(resting({"id": f"en1997.7.6.2.compression.{pile['id']}", "utilization": best_c}, pile_loaded(pile)))
        if best_t is not None:
            checks.append(resting({"id": f"en1997.7.6.3.tension.{pile['id']}", "utilization": best_t}, pile_loaded(pile)))

    for wall in doc.get("retainingWalls", []):
        mode = wall.get("earthPressureMode", "active").lower().replace("-", "").replace("_", "")
        phi0 = min(max(wall["backfillPhiDeg"], 0.0), 50.0)
        gamma, (batter, slope, h) = wall["backfillGamma"], wall_ground(wall)
        phi_base = wall["baseFrictionDeg"] if wall.get("baseFrictionDeg") is not None else phi0
        delta0 = min(max(wall["wallFrictionDeg"], 0.0), phi0)

        def earth(gamma_phi, q):
            phi = math.degrees(math.atan(math.tan(R(phi0)) / gamma_phi))
            delta = min(delta0, phi)
            if mode in ("atrest", "k0", "ruhe"):
                k, dr = G.k0(phi, wall.get("ocr", 1.0), slope), 0.0
            elif mode in ("increasedactive", "increased"):
                k, dr = 0.5 * (active_coefficient(phi, delta, batter, slope) + G.k0(phi, wall.get("ocr", 1.0), slope)), R(delta + batter)
            else:
                k, dr = active_coefficient(phi, delta, batter, slope), R(delta + batter)
            eg, eq = 0.5 * k * gamma * h * h, k * q * h
            return k, eg * math.cos(dr), eq * math.cos(dr), (eg + eq) * math.sin(dr), phi, delta

        gw, gc = 9810.0, max(wall["concreteGamma"], 1000.0)
        area_stem = wall["stemThickness"] * (wall["height"] + wall["baseWidth"])
        frac_sub_h = wall["height"] + wall["embedment"]
        gc_p = max(gc - gw, 1000.0)
        below = max(min(wall["embedment"] - gwl, frac_sub_h), 0.0)
        if gwl >= frac_sub_h:
            sw = area_stem * gc
        elif gwl <= 0.0:
            sw = area_stem * gc_p
        else:
            fs = min(max(below / max(frac_sub_h, 0.1), 0.0), 1.0)
            sw = area_stem * (gc * (1 - fs) + gc_p * fs)
        gp = max(gamma - gw, 1000.0) if gwl < wall["embedment"] else gamma
        own = wall["horizontalPermanent"]
        consolidated = wall.get("ocr", 1.0) != 0 or mode not in ("atrest", "k0", "ruhe", "increasedactive", "increased")
        loads = [wall["surcharge"], 0.0] if wall["surcharge"] > 0 else [wall["surcharge"]]
        worst = None
        for sit in situations:
            f = G.factors(annex, approach, sit)
            for q in loads:
                k, eg, eq, eav, phi_d, delta_d = earth(f["gamma_phi"], q)
                hd = f["gamma_g"] * eg + f["gamma_q"] * eq + max(f["gamma_g"] * own, own)
                epk = 0.5 * gp * wall["embedment"] ** 2 * G.kp_log_spiral(phi_d, delta_d) if wall["embedment"] > 0 else 0.0
                rslide = (wall["verticalPermanent"] + sw + eav) * math.tan(R(phi_base)) / f["gamma_phi"] / f["gamma_r_h"] + 0.5 * epk / f["gamma_r_e"]
                u = hd / rslide if rslide > 1e-9 else 0.0
                if worst is None or u > worst[0]:
                    worst = (u, k, phi_d, delta_d)
        u, k, phi_d, delta_d = worst
        movement = str(wall.get("wallMovement", "free")).lower().replace("-", "").replace("_", "").replace(" ", "")
        if mode in ("active", "atrest", "k0", "increasedactive", "increased", "ruhe") and movement in ("free", "rigid", "propped", ""):
            ka = active_coefficient(phi_d, delta_d, batter, slope)
            k_required = ka if movement in ("free", "") else 0.5 * (ka + G.k0(phi_d, wall.get("ocr", 1.0), slope))
            checks.append(resting({"id": f"en1997.9.earthPressure.{wall['id']}", "utilization": k_required / k}, consolidated))
        checks.append(resting({"id": f"en1997.9.sliding.{wall['id']}", "utilization": u}, consolidated))
        moments = []
        for sit in situations:
            equ = G.equ_upl_hyd(annex, sit)
            for q in loads:
                _, eg, eq, eav, _, _ = earth(max(G.factors(annex, approach, sit)["gamma_phi"], equ["equ_phi"]), q)
                b = wall["baseWidth"]
                arm = wall["weightArm"] if wall.get("weightArm") is not None else b / 2
                mstb, mdst = G.equilibrium(equ, [eg * h / 3, own * wall["height"] / 2, -wall["verticalPermanent"] * arm, -sw * arm, -eav * b], [eq * h / 2])
                moments.append((mdst / mstb if mstb > 1e-9 else math.inf, mstb, mdst))
        _, mstb, mdst = max(moments)
        checks.append(resting({"id": f"en1997.9.overturning.{wall['id']}", "utilization": minimum_util(mstb, mdst)}, consolidated))

    for slope in doc.get("slopes", []):
        if not any(l["id"] == slope.get("governingLayerId") for l in layers):
            continue
        geo3 = G.factors(annex, "geo3", "persistent")
        if not has_strength(next(l for l in layers if l["id"] == slope["governingLayerId"])):
            checks.append(open_input(f"en1997.slope-03.infinite_slope.{slope['id']}", "unverifiedBasis"))
        sources = [("", searched_circles(layers, slope, gwl, geo3))]
        if slope.get("circleRadius", 0.0) > 1e-6:
            sources.append(("-entered", [(slope.get("circleCentreX", 0.0), slope.get("circleCentreZ", 0.0), slope["circleRadius"])]))
        for suffix, circles in sources:
            uncovered = [slope["height"] + searched_depth(slope, layers)] if suffix == "" and max((l["depthBottom"] for l in layers), default=0.0) < 2 * slope["height"] else []
            rows = slope_factors(layers, slope, gwl, geo3, circles, uncovered)
            plane = f"en1997.11.bishop{suffix}.{slope['id']}"
            lowest = slope["height"] + searched_depth(slope, layers) if suffix == "" else slope["height"] - min(yc - r for _, yc, r in circles)
            given = [slope.get("angleDeg", 0.0) != 0, slope.get("length", 0.0) != 0, *(has_strength(l) for l in layers if l["depthTop"] < lowest)]
            if rows:
                fos = rows[0][0]
                checks.append(resting({"id": plane, "utilization": minimum_util(fos, 1.0), **({"status": "unverifiedBasis"} if uncovered and fos >= 1.0 else {})}, *given))
            else:
                checks.append(open_input(plane, "unverifiedBasis"))
            if slope.get("width", 0.0) > 1e-6:
                extruded = f"en1997.11.bishop3d{suffix}.{slope['id']}"
                f3 = extruded_factor(layers, slope, gwl, geo3, rows)
                checks.append(open_input(extruded, "unverifiedBasis") if f3 is None else {"id": extruded, "utilization": minimum_util(f3, 1.0), **({"status": "unverifiedBasis"} if f3 >= 1.0 else {})})

    for case in doc.get("upliftCases", []):
        worst, variable = (-1.0, situations[0]), max(enumerated(case["variableActions"], "destabilizing", annex))
        for sit in situations:
            u = G.equ_upl_hyd(annex, sit)
            stab = case["permanentStabilizing"] * u["upl_stb"]
            dest = u["upl_dst"] * max(case["permanentDestabilizing"], 0.0) + u["upl_q"] * variable
            ratio = dest / stab if stab > 1e-9 else 0.0
            if ratio > worst[0]:
                worst = (ratio, sit)
        u = G.equ_upl_hyd(annex, worst[1])
        stab = case["permanentStabilizing"] * u["upl_stb"]
        dest = u["upl_dst"] * max(case["permanentDestabilizing"], 0.0) + u["upl_q"] * variable
        checks.append(resting({"id": f"en1997.10.upl.{case['id']}", "utilization": minimum_util(stab, dest)}, case["permanentDestabilizing"] != 0, acting(case.get("variableActions", []), "destabilizing")))
        if case["porePressure"] <= 1.0:
            checks.append(open_input(f"en1997.10.hyd.{case['id']}", "unverifiedBasis"))
            continue
        pore = case["porePressure"]
        checks.append({"id": f"en1997.10.hyd.{case['id']}", "utilization": minimum_util(case["totalStress"], pore * max(s["hyd_h"] / s["hyd_stb"] for s in (G.equ_upl_hyd(annex, sit) for sit in situations)))})
    checks.extend(entity_checks(doc, annex, approach))
    return {"ok": True, "checks": checks}


def layer_containing(layers, depth):
    return next((layer for layer in layers if layer["depthTop"] - 1e-9 <= depth <= layer["depthBottom"] + 1e-9), None)


WATER_TABLES = ("parallel", "horizontal")


LEAST_THICKNESS = 0.05


def slope_frame(slope):
    """📐️ Height, slope angle, horizontal length of the face and the length searched beside it."""
    height, beta = slope.get("height", 1.0), max(0.05, min(1.45, math.radians(slope.get("angleDeg", 30.0))))
    run = height / math.tan(beta)
    return height, beta, run, max(slope.get("length", 0.0), run)


def searched_depth(slope, layers):
    """🕳️ Greatest searched depth [m] below the toe: one slope height, or the end of the entered layers as far as a circle fits between the ends of the slope."""
    height, _, run, margin = slope_frame(slope)
    reach = (margin + run / 2) / math.sqrt(3)
    return max([height] + [min(layer["depthBottom"] - height, reach) for layer in layers])


def circle_factors(layers, slope, gwl, water, factors, circles, columns=240, n=60):
    """🌀️ Simplified Bishop factors of many circles `(xc, yc, r)` at once with numpy; infinite for a circle without a sliding mass, thinner than `LEAST_THICKNESS`, overhanging at its entry, deeper than `searched_depth` or through ground without layers or strength."""
    import numpy as np

    height, beta, run, margin = slope_frame(slope)
    crest = (slope.get("crestLoad") or 0.0) * factors["gamma_q"]
    ground = lambda x: np.clip(height - np.maximum(x, 0.0) * math.tan(beta), 0.0, height)
    xc, yc, r = (np.asarray(part, float)[:, None] for part in circles)
    base = lambda x: yc - np.sqrt(np.maximum(r * r - (x - xc) ** 2, 0.0))
    span = xc - r + 2 * r * np.linspace(0.0, 1.0, columns)[None, :]
    inside = base(span) < ground(span)
    first, last = inside.argmax(1)[:, None], columns - 1 - inside[:, ::-1].argmax(1)[:, None]
    xa, xb = np.take_along_axis(span, first, 1), np.take_along_axis(span, last, 1)
    ok = (inside.any(1)[:, None] & (xb - xa > 1e-6) & (xa >= -margin - 1e-9) & (xb <= run + margin + 1e-9) & (yc >= ground(xa) - 2 * r / columns) & (r - yc <= searched_depth(slope, layers) + 1e-9))[:, 0]
    width = (xb - xa) / n
    x = xa + (np.arange(n) + 0.5) * width
    top, low = ground(x), base(x)
    slab = np.maximum(top - low, 0.0)
    level = top - gwl if water == "parallel" else np.minimum(height - gwl, top)
    weight, filled, tan_phi, cohesion, strong = np.where(x <= 0.0, crest, 0.0), np.zeros_like(x), np.zeros_like(x), np.zeros_like(x), np.zeros_like(x, bool)
    for layer in reversed(layers):
        upper, lower = np.minimum(top, height - layer["depthTop"]), np.maximum(low, height - layer["depthBottom"])
        part = np.maximum(upper - lower, 0.0)
        wet = np.clip(level - lower, 0.0, part)
        weight, filled = weight + layer["gamma"] * (part - wet) + (layer["gammaPrime"] + 9810.0) * wet, filled + part
        here = (height - low >= layer["depthTop"] - 1e-9) & (height - low <= layer["depthBottom"] + 1e-9)
        tan_phi = np.where(here, math.tan(math.radians(layer["phiPrimeDeg"])) / factors["gamma_phi"], tan_phi)
        cohesion = np.where(here, layer.get("cohesionEffective", 0.0) / factors["gamma_c"], cohesion)
        strong = np.where(here, layer["phiPrimeDeg"] > 0.0 or layer.get("cohesionEffective", 0.0) > 0.0, strong)
    cut = slab >= 1e-9
    ok &= (slab.max(1) >= LEAST_THICKNESS * height) & (np.where(cut, strong & (filled + 1e-6 >= slab), True)).all(1)
    alpha = np.arcsin(np.clip((xc - x) / r, -1.0, 1.0))
    weight, pore = np.where(cut, weight * width, 0.0), 9810.0 * np.maximum(level - low, 0.0) * width
    drive = (weight * np.sin(alpha)).sum(1)
    ok &= drive > 1e-9
    f = np.full(len(drive), 1.5)
    with np.errstate(all="ignore"):
        cosine, sine, friction, holding = np.cos(alpha), np.sin(alpha) * tan_phi, np.maximum(weight - pore, 0.0) * tan_phi, cohesion * width
        for _ in range(100):
            m = cosine + sine / f[:, None]
            following = np.where(cut, (holding + friction) / m, 0.0).sum(1) / drive
            ok &= np.where(cut, m > 0.2, True).all(1) & np.isfinite(following) & (following > 0.0)
            following = np.where(ok, following, 1.5)
            settled, f = np.abs(following - f).max() < 1e-7, following
            if settled:
                break
    return np.where(ok, f, np.inf)


@functools.lru_cache(maxsize=256)
def _searched(problem):
    """🧬️ The visited circles of `searched_circles`, kept per slope and ground."""
    import numpy as np
    from scipy.optimize import differential_evolution

    layers, slope, gwl, factors = json.loads(problem)
    height, _, run, margin = slope_frame(slope)
    if height <= 0.0:
        return []
    deepest = searched_depth(slope, layers)
    touching = sorted({round(height - layer["depthBottom"], 9) for layer in layers if height > height - layer["depthBottom"] >= -deepest - 1e-9} | {round(-deepest, 9), 0.0})
    kept = []
    for water in WATER_TABLES:
        for low, high in ((0.15 * height, height), (height, 4.0 * height), (4.0 * height, 40.0 * height)):
            for level in (None, *touching):
                for floor, ceiling in ((-deepest, 0.0), (0.0, height)) if level is None else ((level, level),):
                    visited = []

                    def factor(points):
                        xc, yc, bottom = points if level is None else (*points, np.full_like(points[0], level))
                        radius = np.maximum(yc - bottom, 1e-3)
                        found = circle_factors(layers, slope, gwl, water, factors, (xc, yc, radius))
                        visited.extend((float(f), a, b, c) for f, a, b, c in zip(found, xc, yc, radius) if math.isfinite(f))
                        return np.where(np.isfinite(found), found, 1e6)

                    box = [(-margin, run + margin), (low, high)] + ([(floor, ceiling)] if level is None else [])
                    differential_evolution(factor, box, popsize=20, maxiter=45, tol=1e-7, seed=1997, init="sobol", polish=False, vectorized=True, updating="deferred")
                    kept.extend(sorted(visited)[:20])
    return [tuple(circle) for _, *circle in sorted(kept)[:120]]


def searched_circles(layers, slope, gwl, factors):
    """🧬️ The least favourable circles of an own search, independent of the grids of the Rust: scipy's differential evolution over the centre and the lowest point, separately for low, middle and high centres, for circles that end above or below the toe and for circles that touch each layer boundary, under both water tables."""
    ground = [{key: layer.get(key, 0.0) for key in ("depthTop", "depthBottom", "gamma", "gammaPrime", "phiPrimeDeg", "cohesionEffective")} for layer in layers]
    shape = {key: slope.get(key) or 0.0 for key in ("height", "angleDeg", "length", "crestLoad")}
    return _searched(json.dumps([ground, shape, gwl, {key: factors[key] for key in ("gamma_phi", "gamma_c", "gamma_q")}]))


def slope_factors(layers, slope, gwl, factors, circles, uncovered=None):
    """💧 Layered simplified Bishop factors `(F, table, circle)` of the circles under both water tables a groundwater depth can mean, the least favourable first: the table parallel to the ground surface, or the horizontal level that leaves the ground at the slope face. Circles without an admissible sliding mass are left out."""
    height, beta = slope.get("height", 1.0), max(0.05, min(1.45, math.radians(slope.get("angleDeg", 30.0))))
    run = height / math.tan(beta)
    horiz = max(slope.get("length", 0.0), run)
    crest = (slope.get("crestLoad") or 0.0) * factors["gamma_q"]
    found = [(_bishop_one_circle(layers, height, beta, run, horiz, *circle, gwl, water, factors["gamma_phi"], factors["gamma_c"], 60, uncovered, crest), water, circle) for water in WATER_TABLES for circle in circles]
    return sorted((row for row in found if row[0] is not None and math.isfinite(row[0]) and row[0] > 0.0), key=lambda row: row[0])


def extruded_factor(layers, slope, gwl, factors, rows):
    """🧱️ Least 3D factor over the rows of `slope_factors`; the critical body can have another circle than the critical plane section. The gain is never negative, so no row whose plane factor exceeds the best body can win."""
    best = None
    for plane, water, circle in rows:
        if best is not None and plane >= best:
            break
        extruded = plane + end_face_gain(layers, slope, gwl, water, circle, factors["gamma_c"], (slope.get("crestLoad") or 0.0) * factors["gamma_q"])
        best = extruded if best is None else min(best, extruded)
    return best


def end_face_gain(layers, slope, gwl, water, circle, gamma_c, crest=0.0):
    """🧱️ Gain of the extruded slip body, 2 ∬ c_d rho dA / (R sum(W sin alpha) B): every part of an end face carries the cohesion of the layer it cuts, no friction; scipy `quad` over the arc span with the closed antiderivative of the distance to the centre over the height."""
    from scipy import integrate

    height, beta = slope["height"], max(0.05, min(1.45, math.radians(slope["angleDeg"])))
    xc, yc, r = circle
    ground = lambda x: min(height, max(height - x * math.tan(beta), 0.0))
    base = lambda x: yc - math.sqrt(max(r * r - (x - xc) ** 2, 0.0))
    below = lambda d, y: 0.5 * (y * math.hypot(d, y) + d * d * math.asinh(y / max(abs(d), 1e-12)))

    def cut(x):
        for layer in layers:
            upper, lower = min(ground(x), height - layer["depthTop"]), max(base(x), height - layer["depthBottom"])
            if upper > lower:
                yield layer, upper, lower

    def driving(x):
        level = ground(x) - gwl if water == "parallel" else min(height - gwl, ground(x))
        wet = lambda upper, lower: min(max(level - lower, 0.0), upper - lower)
        return sum(l["gamma"] * (a - b - wet(a, b)) + (l["gammaPrime"] + 9810.0) * wet(a, b) for l, a, b in cut(x)) * (xc - x) / r + (crest * (xc - x) / r if x <= 0.0 and base(x) < ground(x) else 0.0)

    holding = lambda x: sum(max(l.get("cohesionEffective", 0.0), 0.0) / gamma_c * (below(x - xc, a - yc) - below(x - xc, b - yc)) for l, a, b in cut(x))
    total = lambda f: sum(integrate.quad(f, xc - r + 2 * r * i / 40, xc - r + 2 * r * (i + 1) / 40, epsrel=1e-7, epsabs=1e-3, limit=200)[0] for i in range(40))
    return 2.0 * total(holding) / (r * total(driving) * slope["width"])


def bishop_factor(layers, slope, gwl, water, gamma_phi, gamma_c):
    """🌀️ Layered simplified Bishop factor of the circle a slope states, under one water table."""
    height, beta = slope["height"], math.radians(slope["angleDeg"])
    run = height / math.tan(beta)
    return _bishop_one_circle(layers, height, beta, run, max(slope["length"], run), slope["circleCentreX"], slope["circleCentreZ"], slope["circleRadius"], gwl, water, gamma_phi, gamma_c, 60)


def _bishop_one_circle(layers, height, beta, run, margin, xc, yc, r, gwl, water, gamma_phi, gamma_c, n, uncovered=None, crest=0.0):
    def ground(x):
        return height if x <= 0 else 0.0 if x >= run else height - x * math.tan(beta)

    def base(x):
        u = r * r - (x - xc) ** 2
        return None if u < 0 else yc - math.sqrt(u)

    xs = [xc - r + 2 * r * i / 2000 for i in range(2001)]
    inside = [x for x in xs if base(x) is not None and base(x) < ground(x)]
    if not inside:
        return None
    xa, xb = inside[0], inside[-1]
    if xb - xa < 1e-6 or xa < -margin - 1e-9 or xb > run + margin + 1e-9:
        return None
    dx = (xb - xa) / n
    slices, drive, outside = [], 0.0, False
    for i in range(n):
        x = xa + (i + 0.5) * dx
        yb, yg = base(x), ground(x)
        h = max(yg - yb, 0.0)
        if h < 1e-9:
            continue
        y_w = yg - gwl if water == "parallel" else min(height - gwl, yg)
        weight, filled = crest if x <= 0.0 else 0.0, 0.0
        for layer in layers:
            upper, lower = min(yg, height - layer["depthTop"]), max(yb, height - layer["depthBottom"])
            if upper > lower:
                wet = min(max(y_w - lower, 0.0), upper - lower)
                weight += layer["gamma"] * (upper - lower - wet) + (layer["gammaPrime"] + 9810.0) * wet
                filled += upper - lower
        at_base = layer_containing(layers, height - yb)
        if at_base is None or filled + 1e-6 < h:
            outside = True
            if uncovered is not None:
                uncovered.append(height - yb)
            continue
        if not has_strength(at_base):
            return None
        w = weight * dx
        u = 9810.0 * max(y_w - yb, 0.0) * dx
        al = math.asin((xc - x) / r)
        drive += w * math.sin(al)
        slices.append((w, al, math.tan(math.radians(at_base["phiPrimeDeg"])) / gamma_phi, at_base.get("cohesionEffective", 0.0) / gamma_c, dx, u))
    if outside or drive <= 1e-9:
        return None
    f = 1.5
    for _ in range(200):
        resist = 0.0
        for w, al, t, c, b, u in slices:
            m = math.cos(al) + math.sin(al) * t / f
            if m <= 0.2:
                return None
            resist += (c * b + max(w - u, 0.0) * t) / m
        nf = resist / drive
        if not math.isfinite(nf) or nf <= 0:
            return None
        if abs(nf - f) < 1e-9:
            return nf
        f = nf
    return f


def self_check() -> None:
    assert abs(G.nq(30) - 18.401) < 0.05
    assert abs(G.nc(30) - 30.14) < 0.1
    assert abs(G.ng(30) - 20.093) < 0.15
    assert abs(G.ka_coulomb(30, 20) - 0.29731) < 1e-4


def catalogue(fixture: dict[str, Any]) -> dict[str, Any]:
    cases = []
    for row in fixture["cases"]:
        case = row["case"]
        cases.append({"entry": row["entry"], "values": C.evaluate(row["entry"], case["annex"], case.get("num", {}), case.get("text", {}))})
    return {"cases": cases}


def reference() -> dict[str, Any]:
    ka = G.ka_coulomb(30, 20)
    sq = 1 + math.sin(R(30))
    out = {
        "ka_30_20": ka,
        "ka_30_0": G.ka_coulomb(30, 0),
        "sc_square": (sq * G.nq(30) - 1) / (G.nq(30) - 1),
        "mu_ex97_01": 555.0 / ((18 * G.nq(30) + 0.5 * 18 * 2 * G.ng(30)) * 2 / 1.4),
        "rcd_ex97_12": min(1533.333 / 1.15, 1450 / 1.05) / 1.1,
        "kp_rankine_30": G.kp_rankine(30),
        "kp_curved_30_15": G.kp_log_spiral(30, 15),
    }
    assert abs(out["ka_30_20"] - 0.29731) < 1e-4 and abs(out["sc_square"] - 1.5287) < 1e-3
    assert abs(out["mu_ex97_01"] - 0.5607) < 1e-3 and abs(out["rcd_ex97_12"] - 1212.12) < 0.05
    assert 4.0 <= out["kp_curved_30_15"] <= 4.9
    return out


def combination_vectors() -> dict[str, int]:
    """🧮️ The combination of this oracle against the shared EN 1990 vectors (`📇️registry/🧮️combination-vectors`), with the factors of the vectors. All variable loads of a case form one load case with the psi_0 of the vectors, an accidental load is one more action with the psi_0 of the category `other`; the targets this cannot reach are listed with the value it gives in the fixture `🧮️combination-vectors`."""
    here = pathlib.Path(__file__).resolve()
    limits = json.loads((here.parents[2] / "🧪️tests" / "🧫️fixtures" / "🧮️combination-vectors" / "🔣️.json").read_text(encoding="utf8"))
    shared = next(p for p in here.parents if (p / "📇️registry" / "🧮️combination-vectors").is_dir()) / "📇️registry" / "🧮️combination-vectors" / "🧫️fixtures"
    document = json.loads((shared / "🔣️.json").read_text(encoding="utf8"))
    listed = {(r["case"], r["situation"], r["target"], r["side"]): r["own"] for r in limits["targets"]}
    category = {psi_table()[key][0]: name for name, key in REGISTRY_PSI.items()}
    skipped, compared, met = {r["situation"] for r in limits["situations"]}, 0, set()
    ultimate, equal = document["factors"]["fundamental"], document["factors"]["equilibrium"]
    assert ultimate["permanentInf"] == min(g for g, _ in G.action_pairs({"gamma_g": 1.35, "gamma_q": 1.5}))
    for case in document["cases"]:
        share = {e["id"]: e["characteristic"] for e in case["effects"]}
        fixed = [l["id"] for l in case["loads"] if l["class"] == "permanent"]
        variable = [l["id"] for l in case["loads"] if l["class"] == "variable"]
        for expected in case["situations"]:
            situation = expected["situation"]
            if situation in skipped:
                continue
            full = situation == "fundamental"
            f = {"gamma_g": ultimate["permanentSup"] if full else 1.0, "gamma_q": ultimate["variable"] if full else 1.0}
            acting = [l for l in case["loads"] if l["class"] == "variable" or (situation == "accidental" and l["class"] == "accidental")]
            permanent = lambda name: sum(share[name][g] for g in fixed)
            shares = lambda axial, bending: [(share[axial][l["id"]], 0.0, share[bending][l["id"]] if bending else 0.0, (l["psi"] or [psi_table()["variable_other"][0]])[0], 0.0, 0.0) for l in acting]
            found = {}
            for name in share:
                if situation == "equilibrium":
                    e = {"equ_dst": equal["permanentSup"], "equ_stb": equal["permanentInf"], "equ_q": equal["variable"]}
                    for side, sign in (("max", 1.0), ("min", -1.0)):
                        stb, dst = G.equilibrium(e, [sign * share[name][g] for g in fixed], [sign * share[name][q] for q in variable])
                        found[name, side] = sign * (dst - stb)
                else:
                    values = [row[0] for row in footing_actions(f, (permanent(name), 0.0, 0.0, 0.0, 0.0), shares(name, None))]
                    found[name, "max"], found[name, "min"] = max(values), min(values)
                    rows = [{"category": category[(l["psi"] or [psi_table()["variable_other"][0]])[0]], "compression": share[name][l["id"]], "tension": 0.0} for l in acting]
                    axial = axial_actions(f, {"compressionPermanent": permanent(name), "variableActions": rows}, "en")
                    assert all(abs(a - b) < 1e-9 for a, b in zip(axial, (max(max(values), 0.0), max(-min(values), 0.0)))), (name, axial)
            for item in case["interactions"]:
                axial, bending = item["weights"]["N-base"], item["weights"]["M-base"]
                found[item["id"], "max"] = max(axial * v + bending * m for v, _, m, _, _ in footing_actions(f, (permanent("N-base"), 0.0, permanent("M-base"), 0.0, 0.0), shares("N-base", "M-base")))
            for name, r in expected["resistances"].items():
                found[name, "utilisation"] = max(found[name, "max"] / r["positive"], -found[name, "min"] / r["negative"])
            for (name, side), value in found.items():
                target = (case["id"], situation, name, side)
                right = expected["utilisations"][name] if side == "utilisation" else (expected["effects"].get(name, {}).get(side) or expected["interactions"].get(name))["value"]
                assert abs(value - listed.get(target, right)) < 1e-9, (target, value, right)
                assert target not in listed or abs(value - right) > 1e-3, (target, "is reached, remove it from the list")
                met |= {target} & set(listed)
                compared += target not in listed
    assert met == set(listed), set(listed) - met
    return {"compared": compared, "outOfReach": len(listed)}


def main(argv: list[str]) -> int:
    self_check()
    if "--json" in argv:
        json.dump(evaluate(json.load(sys.stdin)), sys.stdout)
    elif "--catalogue" in argv:
        json.dump(catalogue(json.load(sys.stdin)), sys.stdout)
    elif "--combination-vectors" in argv:
        json.dump(combination_vectors(), sys.stdout)
    elif "--reference" in argv:
        json.dump(reference(), sys.stdout)
    else:
        json.dump({"ok": True, "n_q_30": G.nq(30), "n_c_30": G.nc(30), "n_gamma_30": G.ng(30)}, sys.stdout)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
