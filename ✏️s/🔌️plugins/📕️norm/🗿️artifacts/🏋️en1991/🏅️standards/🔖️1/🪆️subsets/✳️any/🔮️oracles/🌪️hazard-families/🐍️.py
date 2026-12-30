"""🌪️ Independent EN 1991 hazard families, written from the clause text (never from the Rust): bridge traffic LM1 to LM4 with braking and centrifugal force (EN 1991-2 4.2 to 4.5), crane wheel and drive loads (EN 1991-3 2.5, 2.7), silo Janssen pressures solved as an ODE with scipy (EN 1991-4 5.2, 5.3), bridge wind (EN 1991-1-4 8.3), vortex shedding (Annex E), impact (EN 1991-1-7 Annex C), internal gas explosion (Annex D), bridge section temperature (EN 1991-1-5 6.1) and roof snow drift (EN 1991-1-3 5.3.6, 6.2). Every row carries the status the report assigns: `fail` above a utilisation of 1, `warning` above 0.95, `unverifiedBasis` when the verdict rests on a registry row (no EN 1991 row is verified), `notApplicable` for an unclaimed topic. SI throughout; `--self-check` pins the closed forms against brute force and scipy."""

import math
import sys

import numpy as np
from scipy import integrate, optimize

CAP, TOL, NEAR = 1.0e6, 1.0e-9, 0.95
LM1_Q = {1: 300e3, 2: 200e3, 3: 100e3}
LM1_UDL = {1: 9000.0, 2: 2500.0}
AXLE_SPACING = 1.2
BRAKING = (0.6, 0.10, 180e3, 900e3)
CENTRIFUGAL = (200.0, 1500.0, 0.2, 40.0)
CRANE_WHEEL = {"HC1": 50e3, "HC2": 100e3, "HC3": 160e3, "HC4": 250e3}
CRANE_PHI2 = {"HC1": (1.05, 0.17), "HC2": (1.10, 0.34), "HC3": (1.15, 0.51), "HC4": (1.20, 0.68)}
PHI5, MU_DRIVE = 1.5, 0.2
VORTEX_ONSET, NU_AIR, VEHICLE_K = 1.25, 15.0e-6, 300e3
G = 9.81
GAS_VOLUME = (5.0, 1000.0)
SV_SPACING, SV_WIDTH = 1.5, 3.0
BRIDGE_CFX0 = (2.4, 1.3, 0.5, 4.0)
BRIDGE_CFZ, BRIDGE_LONG = 0.9, 0.25
PARAPET_OPEN, TRAFFIC_ADD = 0.3, {0: 0.0, 1: 2.0, 2: 4.0}
SHIFT = {1: (-3.0, 16.0), 2: (4.0, 4.0), 3: (8.0, 2.0)}
DTM = {1: (18.0, 13.0), 2: (15.0, 18.0), 3: (10.0, 5.0), 4: (15.0, 8.0), 5: (15.0, 8.0)}
OMEGA_N, OMEGA_M = 0.35, 0.75


def ratio(demand, capacity):
    if not (math.isfinite(demand) and math.isfinite(capacity)):
        return CAP
    if capacity < 2.2e-16:
        return 0.0 if demand < 2.2e-16 else CAP
    return min(demand / capacity, CAP)


class Emit:
    """🧾 Collects rows; `registry` says that a value rests on an unverified registry entry, directly or through a value it is derived from, so the row is `unverifiedBasis` unless it fails, whatever row precedes it."""

    def __init__(self, rows, status, values):
        self.rows, self.status, self.values = rows, status, values

    def put(self, key, util, state, value=None):
        self.rows[key], self.status[key] = util, state
        if value is not None:
            self.values[key] = value

    def covers(self, key, required, assumed, registry=False, value=None):
        effective = min(required, assumed) if required <= assumed + 1e-9 else required
        util = ratio(effective, max(assumed, abs(effective) * 1e-6, 5e-324))
        state = "fail" if util > 1.0 + TOL else "warning" if util > NEAR else "pass"
        if state != "fail" and registry:
            state = "unverifiedBasis"
        self.put(key, util, state, required if value is None else value)

    def limit(self, key, computed, limit, state_when_ok="pass", registry=False, value=None, warn=False):
        util = ratio(computed, limit)
        state = "fail" if util > 1.0 + TOL else "warning" if warn and util > NEAR else state_when_ok
        if state in ("pass", "warning") and registry:
            state = "unverifiedBasis"
        self.put(key, util, state, computed if value is None else value)

    def info(self, key, value, registry=True):
        self.put(key, 0.0, "unverifiedBasis" if registry else "info", value)

    def entered(self, key, value, faulty, registry=True):
        """🖊️ A value the document enters: an entry error (utilisation 1) when the document contradicts it, otherwise an informative row."""
        if faulty:
            self.put(key, 1.0, "fail", value)
        else:
            self.info(key, value, registry)

    def outside(self, *keys):
        """🚧 Opens rows whose calculation model does not apply: no utilisation, neither covered nor failing."""
        for key in keys:
            if key in self.rows:
                self.rows[key], self.status[key] = 0.0, "unverifiedBasis"

    def na(self, key):
        self.put(key, 0.0, "notApplicable")

    def invalid(self, collection, row_id, leaf):
        self.put(f"en1991.input.{collection}.{row_id}.{leaf}", 1.0, "fail")


MOST_LANES, WIDEST, MOST_ENTERED = 32, 96.0, 255
"""🚧 Most notional lanes, widest carriageway (m) and most entered lanes of the model, a bound of the model and not of the standard."""


def lane_layout(carriageway, widths):
    if widths:
        total = sum(widths)
        return len(widths), total / len(widths), max(carriageway - total, 0.0)
    w = max(carriageway, 0.0)
    if w < 5.4:
        return 1, 3.0, max(w - 3.0, 0.0)
    if w < 6.0:
        return 2, w / 2.0, 0.0
    n = int(min(w // 3.0, MOST_LANES))
    return n, 3.0, w - 3.0 * n


def tandem_moment(axle, span, spacing=AXLE_SPACING):
    """🏗️ Largest mid-span-governing moment of two equal axles on a simple span, found by bounded minimisation of -M(x) (scipy), the closed form P (L - s/2)^2 / (2 L) being the check."""
    if span <= spacing:
        return axle * span / 4.0
    def under_front(x):
        reaction = axle * (2 * span - 2 * x - spacing) / span
        return reaction * x
    best = optimize.minimize_scalar(lambda x: -under_front(x), bounds=(0.0, span - spacing), method="bounded", options={"xatol": 1e-10})
    return max(-best.fun, axle * span / 4.0)


def traffic(doc, out):
    bridge = doc.get("structureKind") == "bridge"
    for lane in doc.get("bridgeLanes", []):
        if not bridge:
            out.na(f"en1991.2.lane.{lane['id']}.none")
    for vehicle in doc.get("specialVehicles", []):
        if not bridge:
            out.na(f"en1991.2.lm3-vehicle.{vehicle['id']}.none")
    if not bridge:
        out.na("en1991.2.bridge.none")
        return
    widths = [lane["width"] for lane in doc.get("bridgeLanes", [])]
    carriageway, span = doc["bridgeLaneWidth"], doc["bridgeSpan"]
    n, w_lane, w_rem = lane_layout(carriageway, widths)
    selected = doc["bridgeLane"]
    ok = 1 <= selected <= n
    beyond = len(widths) > MOST_ENTERED if widths else carriageway > WIDEST
    if beyond and selected >= 1:
        out.put("en1991.2.notional-lanes", 0.0, "unverifiedBasis")
    else:
        out.entered("en1991.2.notional-lanes", float(selected), not ok, registry=not widths)
    deck = range(1, max(n, 1) + 1)
    q_tandem, q_udl = max(LM1_Q.get(i, 0.0) for i in deck), max(LM1_UDL.get(i, 2500.0) for i in deck)
    assumed_t, assumed_u = doc["assumedBridgeTandem"], doc["assumedBridgeUdl"]
    out.covers("en1991.2.lm1-tandem", tandem_moment(q_tandem, span), tandem_moment(assumed_t, span) if assumed_t > 0 else 0.0, value=tandem_moment(q_tandem, span), registry=True)
    half = AXLE_SPACING / 2.0
    x = doc["bridgeTandemX"]
    on_deck = x - half >= 0 and x + half <= span
    out.entered("en1991.2.lm1-tandem-position", x, not on_deck and span >= AXLE_SPACING)
    first = next((r["width"] for r in doc.get("bridgeLanes", []) if r["lm1Lane"] == 1), lane_layout(carriageway, [])[1])
    for lane_row in doc.get("bridgeLanes", []):
        lid, number = lane_row["id"], lane_row["lm1Lane"]
        if number == 0:
            out.invalid("bridgeLanes", lid, "lm1Lane")
            continue
        out.covers(f"en1991.2.lane-width.{lid}", lane_row["width"], 3.0, registry=True)
        reach = abs(lane_row["offset"]) + lane_row["width"] / 2.0
        out.entered(f"en1991.2.lane-inside.{lid}", reach, reach > max(carriageway, 0.0) / 2.0 + 1e-9, registry=False)
        out.covers(f"en1991.2.lm1-lane.{lid}", LM1_Q.get(number, 0.0), assumed_t, registry=True)
        out.covers(f"en1991.2.lm1-lane-udl.{lid}", LM1_UDL.get(number, 2500.0), assumed_u, registry=True)
    special_vehicles(doc, out, span, carriageway)
    low, high = BRAKING[2], BRAKING[3]
    q_lk = min(max(BRAKING[0] * 2.0 * LM1_Q[1] + BRAKING[1] * LM1_UDL[1] * first * span, low), high)
    out.info("en1991.2.braking", q_lk)
    radius = doc["bridgeCurveRadius"]
    if radius < 0 or not math.isfinite(radius):
        out.put("en1991.input.bridgeCurveRadius", 1.0, "fail")
    elif radius == 0:
        out.na("en1991.2.centrifugal")
    else:
        q_v = sum(2.0 * LM1_Q[i] for i in range(1, min(max(n, lane_layout(carriageway, [])[0]), 3) + 1))
        q_tk = 0.0 if radius > CENTRIFUGAL[1] else CENTRIFUGAL[2] * q_v if radius < CENTRIFUGAL[0] else CENTRIFUGAL[3] * q_v / radius
        out.info("en1991.2.centrifugal", q_tk)
    out.covers("en1991.2.lm1-udl", q_udl, assumed_u, registry=True)
    if w_rem > 1e-9 and not beyond:
        out.covers("en1991.2.lm1-remaining", 2500.0, assumed_u, registry=True)
    out.covers("en1991.2.lm2", 400e3, doc["assumedBridgeLm2"], registry=True)
    out.covers("en1991.2.footway", 5000.0, doc["assumedBridgeFootway"], registry=True)
    out.covers("en1991.2.lm3", 200e3, doc["assumedBridgeLm3"], registry=True)
    out.covers("en1991.2.lm4", 5000.0, doc["assumedBridgeLm4"], registry=True)
    members = {"gr1a": (1, 0, 0, 0, 1), "gr1b": (0, 1, 0, 0, 0), "gr2": (1, 0, 0, 0, 0), "gr3": (0, 0, 0, 0, 1), "gr4": (0, 0, 0, 1, 0), "gr5": (1, 0, 1, 0, 0)}
    selected_group = doc["bridgeLoadGroup"].strip()
    if selected_group not in members:
        out.put("en1991.input.bridgeLoadGroup", 1.0, "fail")
        return
    need = {"t": q_tandem, "u": q_udl, "lm2": 400e3, "lm3": 200e3, "lm4": 5000.0, "fw": 5000.0}
    have = {"t": assumed_t, "u": assumed_u, "lm2": doc["assumedBridgeLm2"], "lm3": doc["assumedBridgeLm3"], "lm4": doc["assumedBridgeLm4"], "fw": doc["assumedBridgeFootway"]}
    rt = lambda key, scale=1.0: (0.0 if need[key] * scale <= 0 else need[key] * scale / max(have[key], 1e-9))
    demand = {}
    for group, (lm1, lm2, lm3, lm4, fw) in members.items():
        parts = ([rt("t"), rt("u")] if lm1 else []) + ([rt("lm2")] if lm2 else []) + ([rt("lm3")] if lm3 else []) + ([rt("lm4")] if lm4 else []) + ([rt("fw", 3000.0 / 5000.0 if group == "gr1a" else 1.0)] if fw else [])
        demand[group] = max(parts + [0.0])
    chosen = demand[selected_group]
    covered = chosen <= 1.0 + TOL
    state = "unverifiedBasis" if covered else "fail"
    out.put("en1991.2.group.selected", ratio(chosen, 1.0), state, chosen)


def special_vehicles(doc, out, span, carriageway):
    for v in doc.get("specialVehicles", []):
        try:
            total, axle = (float(x) for x in v["designation"].strip().split("/"))
        except ValueError:
            out.put(f"en1991.input.specialVehicles.{v['id']}.designation", 1.0, "fail")
            continue
        lines = total / axle
        if not (total > 0 and axle in (150.0, 200.0) and 2.0 <= lines <= 30.0 and abs(lines - round(lines)) < 1e-9):
            out.put(f"en1991.input.specialVehicles.{v['id']}.designation", 1.0, "fail")
            continue
        out.covers(f"en1991.2.lm3-vehicle.{v['id']}", axle * 1000.0, doc["assumedBridgeLm3"], registry=True)
        length = (round(lines) - 1) * SV_SPACING
        out.info(f"en1991.2.lm3-vehicle-length.{v['id']}", length)
        front, rear = v["x"] - length / 2.0, v["x"] + length / 2.0
        out.entered(f"en1991.2.lm3-vehicle-position.{v['id']}", v["x"], rear < 0.0 or front > span)
        kerb, road = v["y"] - SV_WIDTH / 2.0, max(carriageway, 0.0)
        out.entered(f"en1991.2.lm3-vehicle-lateral.{v['id']}", v["y"], kerb < -1e-9 or kerb + SV_WIDTH > road + 1e-9)


def crane(doc, out):
    if not doc.get("craneClaimed"):
        out.na("en1991.3.crane.none")
        return
    runway, base, trolley = doc["craneRunwayLength"], doc["craneWheelBase"], doc["craneX"]
    out.entered("en1991.3.crane-position", trolley, trolley - base / 2.0 < -1e-9 or trolley + base / 2.0 > runway + 1e-9, registry=False)
    cls, hoist = doc["craneClass"], doc["hoistClass"]
    if cls not in CRANE_WHEEL or hoist not in CRANE_PHI2:
        for key, value in (("craneClass", cls), ("hoistClass", hoist)):
            if (key == "craneClass" and cls not in CRANE_WHEEL) or (key == "hoistClass" and hoist not in CRANE_PHI2):
                out.put(f"en1991.input.{key}", 1.0, "fail")
        return
    phi_min, beta = CRANE_PHI2[hoist]
    wheel = CRANE_WHEEL[cls] * (phi_min + beta * max(doc["hoistingSpeed"], 0.0))
    horizontal = PHI5 * MU_DRIVE * CRANE_WHEEL[cls]
    if runway > 0 and base > 0:
        sections = np.linspace(0.0, runway, 41)
        best = 0.0
        for c in sections:
            for front in (0.0, c, runway, c + base, c - base, base, runway - base, runway + base):
                load = [front, front - base]
                m = sum(wheel * (x * (runway - c) / runway if x <= c else c * (runway - x) / runway) for x in load if 0 <= x <= runway)
                best = max(best, m)
        reaction = max(wheel * ((runway - x) / runway if 0 <= x <= runway else 0.0) + wheel * ((runway - (x - base)) / runway if 0 <= x - base <= runway else 0.0) for x in (0.0, base))
        out.info("en1991.3.crane-runway", reaction)
    out.covers("en1991.3.crane-vertical", wheel, doc["assumedCraneWheel"], registry=True)
    out.covers("en1991.3.crane-horizontal", horizontal, doc["assumedCraneHorizontal"], registry=True)


def janssen_hf(gamma, mu, k, a, z):
    sol = integrate.solve_ivp(lambda s, y: [gamma - mu * k * y[0] / a], [0.0, z], [0.0], rtol=1e-11, atol=1e-9)
    return k * sol.y[0][-1]


SOLID_LEAST, SOLID_MOST = (1.07, 1.07, 0.4), (1.28, 1.31, 1.0)
"""🌾 Smallest and largest a_mu, a_K and C_op among the named solids of EN 1991-4:2006 Table E.1, read in print."""


def silo(doc, out, comp):
    if not doc.get("siloClaimed"):
        out.na("en1991.4.silo.none")
        return
    gamma, h, a, mu, k = doc["siloBulkDensity"], doc["siloHeight"], doc["siloHydraulicRadius"], doc["siloMu"], doc["siloK"]
    if doc["siloKind"] == "tank":
        out.covers("en1991.4.tank", gamma * h, doc["assumedSiloPressure"])
        return
    if doc["siloKind"] != "silo":
        out.put("en1991.input.siloKind", 1.0, "fail")
        return
    d = doc["siloDiameter"]
    out.info("en1991.4.silo-hydraulic-radius", a, registry=abs(a - d / 4.0) > 1e-6)
    out.entered("en1991.4.silo-eccentricity", doc["siloEccentricity"], doc["siloEccentricity"] > d / 2.0 + 1e-9)
    angle = doc["siloHopperAngleDeg"]
    out.entered("en1991.4.silo-hopper", angle, not 0.0 <= angle < 90.0)
    a = max(a, d / 4.0)
    slender, e = h / d, 2.0 * doc["siloEccentricity"] / d
    shape = 0.42 * (1.0 + 2.0 * e * e) * -math.expm1(-1.5 * (slender - 1.0))
    shape = shape if slender > 1.2 else max(shape, 0.272 * (slender - 1.0 + e), 0.0)
    needs = []
    for a_mu, a_k, c_op in (SOLID_LEAST, SOLID_MOST):
        p_h = janssen_hf(gamma, mu / a_mu, a_k * k, a, h)
        p_w = a_mu * mu * janssen_hf(gamma, a_mu * mu, a_k * k, a, h)
        needs.append({"pressure": p_h, "patch": shape * c_op * 1.15 * p_h, "wall-friction": p_w, "discharge": 1.15 * p_h, "discharge-friction": 1.1 * p_w})
    entered = {"pressure": "Pressure", "patch": "Patch", "wall-friction": "WallFriction", "discharge": "Pressure", "discharge-friction": "WallFriction"}
    for row, leaf in entered.items():
        assumed = doc[f"assumedSilo{leaf}"]
        out.covers(f"en1991.4.silo-{row}", needs[1][row], assumed, registry=True)
        if needs[0][row] <= assumed + 1e-9 < needs[1][row]:
            out.outside(f"en1991.4.silo-{row}")
    mass_t = math.pi / 4.0 * d * d * h * gamma / G / 1000.0
    out.info("en1991.4.silo-class", h / d)
    if h / d <= comp.ndp("4.slenderness-retaining-max", "en"):
        out.outside(*(f"en1991.4.silo-{row}" for row in ("pressure", "patch", "wall-friction", "discharge", "discharge-friction")))


def qp_at(doc, z, comp):
    de = str(doc.get("annex", "de")).lower() == "de"
    vb0 = {1: 22.5, 2: 25.0, 3: 27.5, 4: 30.0}.get(int(doc.get("windZone", 2))) if de else doc.get("enVb", 25.0)
    return comp.site_pressure(doc, z), vb0


def wind_site_fault(doc, reads_upwind):
    """🌬️ The first site value of the document without which a row has no wind."""
    de = str(doc.get("annex", "de")).lower() == "de"
    if not doc.get("airDensity", 1.25) > 0:
        return "airDensity"
    if not de and not doc.get("enVb", 25.0) > 0:
        return "enVb"
    if not doc.get("orographyFactor", 1.0) >= 0:
        return "orographyFactor"
    if de and int(doc.get("windZone", 2)) not in (1, 2, 3, 4):
        return "windZone"
    if int(doc.get("terrainCategory", 2)) not in range(5):
        return "terrainCategory"
    if reads_upwind and doc.get("mixedTerrainDistance", 0.0) > 0 and int(doc.get("mixedTerrainUpwind", 2)) not in range(5):
        return "mixedTerrainUpwind"
    return None


def wind(doc, out, comp):
    for r in doc.get("windBridges", []):
        pk, tk = r["parapetKind"], r["trafficKind"]
        if pk not in (0, 1, 2):
            out.put(f"en1991.input.windBridges.{r['id']}.parapetKind", 1.0, "fail")
            continue
        if tk not in TRAFFIC_ADD:
            out.put(f"en1991.input.windBridges.{r['id']}.trafficKind", 1.0, "fail")
            continue
        bad = next((leaf for leaf in ("deckWidth", "deckDepth", "span", "heightAboveGround") if not r[leaf] > 0), None)
        if bad:
            out.put(f"en1991.input.windBridges.{r['id']}.{bad}", 1.0, "fail")
            continue
        fault = wind_site_fault(doc, True)
        if fault:
            out.invalid("windBridges", r["id"], fault)
            continue
        qp, _ = qp_at(doc, r["heightAboveGround"], comp)
        if qp is None:
            out.na(f"en1991.1-4.bridge-wind.{r['id']}")
            continue
        parapet = {0: 0.0, 1: 2.0 * PARAPET_OPEN, 2: 2.0 * max(r["parapetHeight"], 0.0)}[pk]
        d_tot = r["deckDepth"] + max(parapet, TRAFFIC_ADD[tk])
        ratio_bd = r["deckWidth"] / d_tot
        narrow, wide, lo, hi = BRIDGE_CFX0
        cfx = narrow if ratio_bd <= lo else wide if ratio_bd >= hi else float(np.interp(ratio_bd, [lo, hi], [narrow, wide]))
        fx = qp * cfx * d_tot
        out.covers(f"en1991.1-4.bridge-wind.{r['id']}", fx, r["assumedForce"], registry=True)
        out.info(f"en1991.1-4.bridge-wind-vertical.{r['id']}", qp * BRIDGE_CFZ * r["deckWidth"])
        out.info(f"en1991.1-4.bridge-wind-longitudinal.{r['id']}", BRIDGE_LONG * fx)
        out.info(f"en1991.1-4.bridge-wind-reaction.{r['id']}", fx * r["span"] / 2.0)
    for r in doc.get("dynamicElements", []):
        if not all(r[leaf] > 0 for leaf in ("height", "width", "logDecrement", "strouhal", "massPerLength")):
            continue
        fault = wind_site_fault(doc, False)
        if fault:
            out.invalid("dynamicElements", r["id"], fault)
            continue
        n1 = r["firstFrequency"] if r["firstFrequency"] > 0 else 46.0 / r["height"]
        terrain = int(doc.get("terrainCategory", 2))
        _, vb = qp_at(doc, 10.0, comp)
        if vb is None or terrain not in range(5):
            continue
        out.info(f"en1991.1-4.dyn-frequency.{r['id']}", n1, registry=not r["firstFrequency"] > 0)
        vm = comp.en_profile(r["height"], terrain, vb, doc.get("airDensity", 1.25), max(doc.get("orographyFactor", 1.0), 1.0))[2]
        vcrit = r["width"] * n1 / r["strouhal"]
        out.limit(f"en1991.1-4.vortex-shedding.{r['id']}", VORTEX_ONSET * vm, vcrit, state_when_ok="pass", registry=True, warn=False, value=vcrit)
        if out.status[f"en1991.1-4.vortex-shedding.{r['id']}"] == "fail":
            out.status[f"en1991.1-4.vortex-shedding.{r['id']}"] = "unverifiedBasis"
        out.info(f"en1991.1-4.vortex-scruton.{r['id']}", 2.0 * r["logDecrement"] * r["massPerLength"] / (doc.get("airDensity", 1.25) * r["width"] ** 2), registry=False)
        out.info(f"en1991.1-4.vortex-reynolds.{r['id']}", r["width"] * vcrit / NU_AIR)


def accidental(doc, out):
    for r in doc.get("impactActions", []):
        if r["kind"] > 2:
            out.put(f"en1991.input.impactActions.{r['id']}.kind", 1.0, "fail")
            continue
        if not r["mass"] > 0:
            out.put(f"en1991.input.impactActions.{r['id']}.mass", 1.0, "fail")
            continue
        if r["kind"] != 2 and not r["speed"] > 0:
            out.put(f"en1991.input.impactActions.{r['id']}.speed", 1.0, "fail")
            continue
        if r["kind"] == 1 and r["stiffness"] <= 0:
            out.put(f"en1991.input.impactActions.{r['id']}.stiffness", 1.0, "fail")
            continue
        k = r["stiffness"] if r["stiffness"] > 0 else VEHICLE_K
        fx = 5.0 * r["mass"] * G if r["kind"] == 2 else r["speed"] * math.sqrt(k * r["mass"])
        out.covers(f"en1991.1-7.impact-force.{r['id']}", fx, r["assumedForce"], registry=True)
        if r["kind"] != 1:
            out.info(f"en1991.1-7.impact-lateral.{r['id']}", 0.5 * fx)
        if r["kind"] != 2:
            out.info(f"en1991.1-7.impact-energy.{r['id']}", 0.5 * r["mass"] * r["speed"] ** 2, registry=False)
    for r in doc.get("internalExplosions", []):
        if not (r["volume"] > 0 and r["ventArea"] > 0):
            out.put(f"en1991.input.internalExplosions.{r['id']}.{'volume' if not r['volume'] > 0 else 'ventArea'}", 1.0, "fail")
            continue
        av_v, pv = r["ventArea"] / r["volume"], r["ventPressure"] / 1000.0
        vented = 0.0 if av_v > 0.15 + 1e-9 else 3.0 + pv / 2.0 + 0.04 / max(av_v, 0.05) ** 2
        pd = min(max(3.0 + pv, vented), 50.0) * 1000.0
        out.covers(f"en1991.1-7.gas-explosion.{r['id']}", pd, r["assumedPressure"], registry=True)
        if not 0.05 - 1e-9 <= av_v <= 0.15 + 1e-9 and r["assumedPressure"] + 1e-9 >= pd:
            out.outside(f"en1991.1-7.gas-explosion.{r['id']}")
        out.info(f"en1991.1-7.gas-explosion-domain.{r['id']}", r["volume"])
        if not GAS_VOLUME[0] <= r["volume"] <= GAS_VOLUME[1]:
            out.outside(f"en1991.1-7.gas-explosion.{r['id']}")
    if not doc.get("accidentalCases"):
        out.na("en1991.1-7.accidental.none")
    for case in doc.get("accidentalCases", []):
        for i, ex in enumerate(case.get("explosion", [])):
            z = ex["standoff"] / ex["explosionMass"] ** (1.0 / 3.0) if ex["standoff"] > 1e-16 and ex["explosionMass"] > 0 else None
            required = 0.0 if z is None else max(1772.0 / z ** 3 - 114.0 / z ** 2 + 108.0 / z, 0.0) * 1000.0
            out.covers(f"en1991.1-7.explosion.{case['id']}.{i}", required, ex["assumedPressure"], registry=True)


def thermal(doc, out, comp):
    for r in doc.get("thermalSections", []):
        deck, surf = r["deckType"], r["surfacing"]
        cls = {1: 1, 2: 2, 3: 3, 4: 3, 5: 3}.get(deck)
        if cls is None:
            out.put(f"en1991.input.thermalSections.{r['id']}.deckType", 1.0, "fail")
            continue
        if surf not in range(5):
            out.put(f"en1991.input.thermalSections.{r['id']}.surfacing", 1.0, "fail")
            continue
        bad = next((leaf for leaf in ("length", "depth", "alphaMicro") if not r[leaf] > 0), None)
        if bad:
            out.put(f"en1991.input.thermalSections.{r['id']}.{bad}", 1.0, "fail")
            continue
        if not doc["tMax"] > doc["tMin"]:
            out.invalid("thermalSections", r["id"], "tMax")
            continue
        shift_min, shift_max = SHIFT[cls]
        con, exp = doc["t0"] - (doc["tMin"] + shift_min), doc["tMax"] + shift_max - doc["t0"]
        span_k = con + exp
        heat0, cool0 = DTM[deck]
        table = comp.SURFACING[{1: "steel", 2: "composite"}.get(deck, "concrete")]
        kh, kc = list(table.values())[surf]
        heat, cool = kh * heat0, kc * cool0
        out.covers(f"en1991.1-5.section-range.{r['id']}", span_k, r["assumedRange"], registry=True)
        out.info(f"en1991.1-5.section-gradient.{r['id']}", heat)
        alpha, m = r["alphaMicro"] * 1e-6, max(heat, cool)
        out.info(f"en1991.1-5.section-curvature.{r['id']}", alpha * m / r["depth"])
        out.info(f"en1991.1-5.section-rotation.{r['id']}", alpha * m * r["length"] / (2.0 * r["depth"]))
        out.info(f"en1991.1-5.section-expansion.{r['id']}", alpha * span_k * r["length"])
        n = max(con, exp)
        out.info(f"en1991.1-5.section-combination.{r['id']}", max(n + OMEGA_M * m, OMEGA_N * n + m))


def snow(doc, out, comp):
    de = str(doc.get("annex", "de")).lower() == "de"
    if de and doc.get("northGermanLowlandSnow"):
        sk = comp.snow_ground(str(doc.get("snowZone", "2")), doc.get("altitude", 150.0))
        for roof in doc.get("roofs", []):
            alpha = roof.get("pitchDeg", 0.0)
            guarded = any(guard["roofId"] == roof["id"] for guard in doc.get("snowGuards", []))
            mu = 0.8 if alpha <= 30 or guarded else 0.8 * (60.0 - alpha) / 30.0 if alpha < 60 else 0.0
            out.info(f"en1991.1-3.snow-exceptional.{roof['id']}", mu * comp.snow_exposure(doc, roof) * 2.3 * sk)
    surfaces = doc.get("roofSurfaces", [])
    sk = comp.snow_ground(str(doc.get("snowZone", "2")), doc.get("altitude", 150.0)) if de else doc.get("enSk", 850.0)
    faces = {f["id"]: f for f in doc.get("windFaces", [])}
    for i, s in enumerate(surfaces):
        face = faces.get(s["face"])
        if face is None or face["zone"].strip().upper() not in "FGHIJKLMN":
            continue
        shape = s["shape"].strip().lower()
        if shape not in ("flat", "monopitch", "duopitch", "hipped"):
            continue
        out.entered(f"en1991.1-4.roof-surface-extent.{s['id']}", s["extent"], s["extent"] > doc["depth"] + 1e-9, registry=False)
        alpha = s["pitchDeg"]
        mu1 = lambda a: 0.8 if a <= 30 else 0.8 * (60.0 - a) / 30.0 if a < 60 else 0.0
        if shape in ("flat", "monopitch", "duopitch"):
            out.info(f"en1991.1-3.roof-surface-mu.{s['id']}", mu1(alpha))
        height = 0.0 if shape == "flat" else max(s["extent"], 0.0) * math.tan(math.radians(min(max(alpha, 0.0), 60.0)))
        later = [o for o in surfaces[i + 1:] if o["face"] == s["face"]]
        cap = 2.0 if de else 4.0
        if later and height > 1e-6:
            nxt = later[0]
            slid = 0.5 * 0.8 * s["extent"] if alpha > 15.0 else 0.0
            mu_s = 2.0 * slid / comp.drift_length(height)
            drawn, room = (s["extent"] + nxt["extent"]) / (2.0 * height), comp.ndp("1-3.snow-density", "en") * height / sk
            if de:
                least = 1.2 if sk > 3000.0 else 0.8
                step = min(max(mu_s + min(max(drawn, least), 2.4, max(room, least), max(room - mu_s, 0.0)), least), 2.4)
            else:
                step = mu_s + min(max(min(drawn, room), 0.8), 4.0)
            out.info(f"en1991.1-3.roof-step-drift.{nxt['id']}", max(step, mu1(nxt["pitchDeg"])))
        roof = next((r for r in doc.get("roofs", []) if s["face"].startswith(r["id"])), (doc.get("roofs") or [None])[0])
        if roof and not later and roof.get("hasParapet") and roof.get("parapetHeight", 0.0) > 0:
            out.info(f"en1991.1-3.roof-parapet-drift.{s['id']}", min(max(comp.ndp("1-3.snow-density", "en") * roof["parapetHeight"] / sk, 0.8), cap))


CONSTRUCTION_QK = {"storage": 200.0, "scaffolding": 1000.0, "formwork": 1000.0, "personnel": 1000.0}


def stage_return_years(days):
    """🗓️ EN 1991-1-6 Table 3.1 (spec E16.01, EN annex only; the DE NA table is modified and not keyed): up to 3 days 2 years, up to 3 months 5, up to 1 year 10, longer 50."""
    return 2.0 if days <= 3.0 else 5.0 if days <= 90.0 else 10.0 if days <= 365.0 else 50.0


def c_prob(p, k, n):
    """📆 EN 1991-1-4 Eq. (4.2)."""
    return ((1.0 - k * math.log(-math.log(1.0 - p))) / (1.0 - k * math.log(-math.log(0.98)))) ** n


def stages(doc, out, comp):
    de = str(doc.get("annex", "de")).lower() == "de"
    for r in doc.get("constructionStages", []):
        if r["activity"] not in CONSTRUCTION_QK and r["activity"] not in ("machinery", "concreting"):
            out.put(f"en1991.input.constructionStages.{r['id']}.activity", 1.0, "fail")
            continue
        if r["durationDays"] <= 0:
            out.put(f"en1991.input.constructionStages.{r['id']}.durationDays", 1.0, "fail")
            continue
        if r["activity"] in CONSTRUCTION_QK:
            out.covers(f"en1991.1-6.stage-load.{r['id']}", CONSTRUCTION_QK[r["activity"]], r["assumedQk"], registry=True)
        if de:
            out.put(f"en1991.1-6.stage-return-period.{r['id']}", 0.0, "unverifiedBasis")
        else:
            out.covers(f"en1991.1-6.stage-return-period.{r['id']}", stage_return_years(r["durationDays"]), r["returnYears"], registry=True)
        out.info(f"en1991.1-6.stage-wind.{r['id']}", c_prob(1.0 / max(r["returnYears"], 1.01), comp.ndp("1-4.prob-shape", "de" if de else "en"), comp.ndp("1-4.prob-exponent", "de" if de else "en")) ** 2)


def walls(doc, out, comp):
    """🧱 The entered coefficients of every wind face against the nearest tabulated load case, and the coefficient of the face each roof surface names against the table of the surface."""
    for face in doc.get("windFaces", []):
        cases = comp.face_cases(doc, face)
        for index, (suffix, user) in enumerate((("cpe10", face["cPe10"]), ("cpe1", face["cPe1"]))):
            if cases:
                out.limit(f"en1991.1-4.{suffix}.{face['id']}", min(abs(user - case[index]) for case in cases), 0.05, warn=True, registry=True)
    faces, roofs = {f["id"]: f for f in doc.get("windFaces", [])}, doc.get("roofs", [])
    for surface in doc.get("roofSurfaces", []):
        face, shape = faces.get(surface["face"]), surface["shape"].strip().lower()
        if face is None or face["zone"].strip().upper() not in "FGHIJ" or shape not in ("flat", "monopitch", "duopitch") or surface["extent"] <= 0:
            continue
        roof = next((r for r in roofs if face["id"].startswith(r["id"])), roofs[0] if roofs else {})
        ratio_h = roof["parapetHeight"] / max(doc["height"], 0.1) if roof.get("hasParapet") else 0.0
        cases = comp.roof_cpe_cases(face["zone"], shape, surface["pitchDeg"], ratio_h)
        if cases:
            out.limit(f"en1991.1-4.roof-surface-cpe.{surface['id']}", min(abs(face["cPe10"] - case[0]) for case in cases), 0.05, warn=True, registry=True)


def isotherm(doc, out):
    lapse = 0.5 * max(doc.get("altitude", 0.0), 0.0) / 100.0
    margin = min(doc["tMax"] - (37.0 - lapse), (-24.0 - lapse) - doc["tMin"])
    out.info("en1991.1-5.isotherm", abs(margin))


def hazards(doc, rows, status, values, comp):
    out = Emit(rows, status, values)
    traffic(doc, out)
    crane(doc, out)
    silo(doc, out, comp)
    wind(doc, out, comp)
    accidental(doc, out)
    thermal(doc, out, comp)
    snow(doc, out, comp)
    stages(doc, out, comp)
    walls(doc, out, comp)
    isotherm(doc, out)


def self_check():
    import importlib.util
    import pathlib
    from math import isclose
    spec = importlib.util.spec_from_file_location("en1991_compliance", pathlib.Path(__file__).resolve().parent.parent / "⚖️compliance" / "🐍️.py")
    comp = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(comp)
    for span in (2.0, 5.0, 12.0, 30.0, 60.0):
        closed = max((span - AXLE_SPACING / 2.0) ** 2 / (2.0 * span), span / 4.0) if span > AXLE_SPACING else span / 4.0
        brute = max(max(f * (2 * span - 2 * f - AXLE_SPACING) / span for f in np.linspace(0.0, span - AXLE_SPACING, 40001)) if span > AXLE_SPACING else 0.0, span / 4.0)
        assert isclose(brute, closed, rel_tol=1e-6) or span <= AXLE_SPACING, (span, brute, closed)
        assert isclose(tandem_moment(1.0, span), closed, rel_tol=1e-6), span
    a, gamma, mu, k, z = 1.5, 8000.0, 0.4, 0.5, 12.0
    z_o = a / (k * mu)
    assert isclose(janssen_hf(gamma, mu, k, a, z), gamma * a / mu * (1 - math.exp(-z / z_o)), rel_tol=1e-8)
    assert lane_layout(7.0, [])[:2] == (2, 3.0) and lane_layout(5.7, [])[:2] == (2, 2.85) and lane_layout(5.0, []) == (1, 3.0, 2.0)
    assert isclose(15.0 * math.sqrt(300e3 * 1500.0) / 1000.0, 318.198, rel_tol=1e-4)
    silo_doc = {"siloClaimed": True, "siloKind": "silo", "siloBulkDensity": 8000.0, "siloHydraulicRadius": 2.5, "siloMu": 0.4, "siloK": 0.5, "siloDiameter": 10.0, "siloEccentricity": 0.0, "siloHopperAngleDeg": 60.0, "assumedSiloPressure": 1.0, "assumedSiloPatch": 1.0, "assumedSiloWallFriction": 1.0}
    for height, expected in ((4.0, "unverifiedBasis"), (4.1, "fail")):
        out = Emit({}, {}, {})
        silo({**silo_doc, "siloHeight": height}, out, comp)
        assert out.status["en1991.4.silo-pressure"] == out.status["en1991.4.silo-discharge"] == expected, height
    for volume, expected in ((4.9, "unverifiedBasis"), (5.0, "fail"), (1000.0, "fail"), (1000.1, "unverifiedBasis")):
        out = Emit({}, {}, {})
        accidental({"internalExplosions": [{"id": "r", "volume": volume, "ventArea": 0.1 * volume, "ventPressure": 5000.0, "assumedPressure": 1.0}]}, out)
        assert out.status["en1991.1-7.gas-explosion.r"] == expected and out.status["en1991.1-7.gas-explosion-domain.r"] == "unverifiedBasis", volume
    vehicle = {"assumedBridgeLm3": 200e3, "specialVehicles": [{"id": "v", "designation": "3000/200", "x": 6.0, "y": 1.5}]}
    for x, y, along, across in ((6.0, 1.5, "unverifiedBasis", "unverifiedBasis"), (-10.6, 1.4, "fail", "fail"), (-10.4, 5.6, "unverifiedBasis", "fail")):
        out = Emit({}, {}, {})
        special_vehicles({**vehicle, "specialVehicles": [{**vehicle["specialVehicles"][0], "x": x, "y": y}]}, out, 12.0, 7.0)
        assert (out.status["en1991.2.lm3-vehicle-position.v"], out.status["en1991.2.lm3-vehicle-lateral.v"]) == (along, across), (x, y)
    print("hazard families self-check ok")


if __name__ == "__main__":
    self_check()
