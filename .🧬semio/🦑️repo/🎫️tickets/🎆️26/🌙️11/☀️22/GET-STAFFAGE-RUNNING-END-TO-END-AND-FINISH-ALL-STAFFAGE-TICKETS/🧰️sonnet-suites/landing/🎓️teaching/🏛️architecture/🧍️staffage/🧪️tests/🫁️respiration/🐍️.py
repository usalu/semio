"""🫁️ Oracle and fixture generator of the respiration model: scipy quad integrates the half-sine flow of every scenario pattern (inhaled and exhaled volume = tidal volume), CoolProp gives the respiratory heat of the exhaled state, and the ASHRAE regression gives the numbers the thermal solver uses.

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.
"""
import bisect
import json
import math
import sys
from pathlib import Path

from CoolProp.CoolProp import HAPropsSI, PropsSI
from scipy.integrate import quad

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🫁️respiration" / "🔣️.json"
SCENARIOS = ROOT / "🧫️fixtures" / "💨️transport" / "🔣️.json"


def half_sine_volume_l(vt_l, duration_s):
    flow = lambda t: math.pi * vt_l / (2 * duration_s) * math.sin(math.pi * t / duration_s)
    return quad(flow, 0, duration_s, epsabs=1e-13, epsrel=1e-13)[0]


def heat(pattern, resp, env):
    p = env["pressurePa"]
    ta, rh = env["airTempC"] + 273.15, env["relativeHumidity"]
    te = resp["exhaledTempC"] + 273.15
    wa = HAPropsSI("W", "T", ta, "P", p, "R", rh)
    we = HAPropsSI("W", "T", te, "P", p, "R", resp["exhaledRelativeHumidity"])
    ha = HAPropsSI("H", "T", ta, "P", p, "W", wa)
    he = HAPropsSI("H", "T", te, "P", p, "W", we)
    v_dry = HAPropsSI("Vda", "T", te, "P", p, "W", we)
    mdot = pattern["rateBpm"] / 60 * pattern["tidalVolumeL"] / 1000 / v_dry
    hfg = PropsSI("H", "T", te, "Q", 1, "Water") - PropsSI("H", "T", te, "Q", 0, "Water")
    latent = mdot * (we - wa) * hfg
    return {"dryAirKgS": mdot, "sensibleW": mdot * (he - ha) - latent, "latentW": latent, "vapourPa": rh * PropsSI("P", "T", ta, "Q", 1, "Water")}


def compute(fixture):
    scenarios = json.loads(SCENARIOS.read_text(encoding="utf-8"))
    resp = scenarios["assets"]["human"]["thermal"]["respiration"]
    env = fixture["heat"]["environment"]
    out = {}
    for pattern in resp["patterns"]:
        period = 60 / pattern["rateBpm"]
        h = heat(pattern, resp, env)
        m, area = fixture["heat"]["metWM2"], fixture["heat"]["areaM2"]
        pa_kpa = h["vapourPa"] / 1000
        out[pattern["id"]] = {
            "inhaleL": half_sine_volume_l(pattern["tidalVolumeL"], period * pattern["inhaleFraction"]),
            "exhaleL": half_sine_volume_l(pattern["tidalVolumeL"], period * pattern["exhaleFraction"]),
            "coolprop": h,
            "ashrae": {"sensibleW": 0.0014 * m * (34 - env["airTempC"]) * area, "latentW": 0.0173 * m * (5.87 - pa_kpa) * area},
        }
    return out


STORED = json.loads(FIXTURE.read_text(encoding="utf-8"))
TRANSPORT = json.loads(SCENARIOS.read_text(encoding="utf-8"))["assets"]
HUMAN = TRANSPORT["human"]
PATTERNS = HUMAN["thermal"]["respiration"]["patterns"]
SWITCH_TRACK = next(c for c in HUMAN["clips"] if c["id"] == "switch")["tracks"][0]["keys"]


def breath_at(pattern, duration, tau):
    v = pattern["tidalVolumeL"]
    c1 = pattern["inhaleFraction"]
    c2 = c1 + pattern["pauseAfterInhaleFraction"]
    c3 = c2 + pattern["exhaleFraction"]
    if tau < c1:
        x = tau / c1
        return "inhale", -math.pi * v / 1000 / (2 * c1 * duration) * math.sin(math.pi * x), v / 2 * (1 - math.cos(math.pi * x))
    if tau < c2:
        return "pause-after-inhale", 0.0, v
    if tau < c3:
        x = (tau - c2) / pattern["exhaleFraction"]
        return "exhale", math.pi * v / 1000 / (2 * pattern["exhaleFraction"] * duration) * math.sin(math.pi * x), v / 2 * (1 + math.cos(math.pi * x))
    return "pause-after-exhale", 0.0, 0.0


def switch_request(t):
    index = SWITCH_TRACK[0]["v"]
    for key in SWITCH_TRACK:
        if key["t"] > t:
            break
        index = key["v"]
    return PATTERNS[round(index)]


def walk_request(t):
    tw = t % 1.2
    rest, active = PATTERNS[0], PATTERNS[1]
    if tw < 0.6:
        return rest if tw < 0.3 else active
    return active if tw < 0.9 else rest


class Ledger:
    def __init__(self, request):
        self.request = request
        self.breaths = []

    def extend(self, t):
        while not self.breaths or self.breaths[-1][0] + self.breaths[-1][1] <= t:
            start = self.breaths[-1][0] + self.breaths[-1][1] if self.breaths else 0.0
            pattern = self.request(start)
            self.breaths.append((start, 60 / pattern["rateBpm"], pattern))

    def at(self, t):
        self.extend(t)
        index = bisect.bisect_right([b[0] for b in self.breaths], t) - 1
        start, duration, pattern = self.breaths[index]
        tau = (t - start) / duration
        phase, flow, volume = breath_at(pattern, duration, tau)
        return {"pattern": pattern["id"], "cycles": index + tau, "rate": pattern["rateBpm"], "phase": phase, "flow": flow, "volume": volume}

    def exhaled_l(self, a, b):
        self.extend(b)
        total = 0.0
        for start, duration, pattern in self.breaths:
            begin = start + duration * (pattern["inhaleFraction"] + pattern["pauseAfterInhaleFraction"])
            end = begin + duration * pattern["exhaleFraction"]
            lo, hi = max(a, begin), min(b, end)
            if hi > lo:
                total += quad(lambda t: breath_at(pattern, duration, (t - start) / duration)[1] * 1000, lo, hi, epsabs=1e-14, epsrel=1e-13, limit=200)[0]
        return total


def constant(pattern_id, passenger=None):
    patterns = PATTERNS if passenger is None else next(p for p in TRANSPORT["carrier"]["thermal"]["passengers"] if p["id"] == passenger)["respiration"]["patterns"]
    return Ledger(lambda t: next(p for p in patterns if p["id"] == pattern_id))


def flow_integral(ctx):
    rows = []
    for pattern in PATTERNS:
        period = 60 / pattern["rateBpm"]
        exhale = half_sine_volume_l(pattern["tidalVolumeL"], period * pattern["exhaleFraction"])
        inhale = half_sine_volume_l(pattern["tidalVolumeL"], period * pattern["inhaleFraction"])
        stored = STORED["expected"][pattern["id"]]
        rows.append({"id": pattern["id"], "exhaleL": round(exhale, 3), "inhaleL": round(inhale, 3), "exhaledVolumeL": round(constant(pattern["id"]).exhaled_l(0, period), 9), "tidalEqualsIntegral": abs(exhale - pattern["tidalVolumeL"]) < 5e-4 and abs(inhale - pattern["tidalVolumeL"]) < 5e-4, "fixtureAgrees": abs(stored["exhaleL"] - exhale) < 1e-10 and abs(stored["inhaleL"] - inhale) < 1e-10})
    return Outcome(rows)


def interval_volumes(ctx):
    return Outcome({"sumL": round(Ledger(switch_request).exhaled_l(0, 14), 9)})


def lung_volume(ctx):
    pattern = PATTERNS[0]
    ledger = constant(pattern["id"])
    period = 60 / pattern["rateBpm"]
    plateau = ledger.at(period * 0.4)
    derivative = True
    t = 0.01
    while t < period * 3:
        slope = (ledger.at(t + 1e-6)["volume"] - ledger.at(t - 1e-6)["volume"]) / 1000 / 2e-6
        derivative = derivative and abs(slope + ledger.at(t)["flow"]) < 2e-7
        t += 0.0137
    return Outcome({"startL": ledger.at(0)["volume"], "endL": round(ledger.at(period - 1e-9)["volume"], 6), "plateauPhase": plateau["phase"], "plateauL": round(plateau["volume"], 9), "derivativeIsMinusFlow": derivative})


def pattern_change(ctx):
    ledger = Ledger(switch_request)
    previous = ledger.at(0)
    changes = []
    monotone = rate_bounded = latched = True
    t = 0.001
    while t < 30:
        s = ledger.at(t)
        monotone = monotone and s["cycles"] >= previous["cycles"]
        rate_bounded = rate_bounded and s["cycles"] - previous["cycles"] < max(s["rate"], previous["rate"]) / 60 * 0.001 * 1.0001 + 1e-9
        if s["pattern"] != previous["pattern"]:
            changes.append(t)
            latched = latched and s["cycles"] % 1 < 0.01
        previous = s
        t += 0.001
    return Outcome({"monotone": monotone, "rateBounded": rate_bounded, "latchedAtBreathBoundary": latched, "changesAtS": [round(t) for t in changes]})


def cycle_integral(ctx):
    ledger = Ledger(switch_request)
    ledger.extend(30)
    starts = [b[0] for b in ledger.breaths if b[0] < 30]
    total = quad(lambda t: ledger.at(t)["rate"] / 60, 0, 30, points=starts[1:], limit=200)[0]
    cycles = ledger.at(30)["cycles"]
    return Outcome({"withinTolerance": abs(total - cycles) < 0.02, "cyclesAt30": round(cycles, 9)})


def loop_continuation(ctx):
    ledger = Ledger(walk_request)
    previous = ledger.at(0)["cycles"]
    monotone = rate_bounded = True
    t = 0.01
    while t < 40:
        c = ledger.at(t)["cycles"]
        monotone = monotone and c >= previous
        rate_bounded = rate_bounded and c - previous < 30 / 60 * 0.01 + 1e-9
        previous = c
        t += 0.01
    return Outcome({"monotone": monotone, "rateBounded": rate_bounded, "cyclesAbove5": previous > 5, "cyclesAtEnd": round(previous, 6)})


def shares(has_nose, has_mouth, pattern):
    wanted = {"nose": 1.0, "mouth": 0.0}.get(pattern["route"], 0.5)
    if has_nose and has_mouth:
        return {"nose": wanted, "mouth": 1 - wanted}
    return {"nose": 1, "mouth": 0} if has_nose else {"nose": 0, "mouth": 1}


def route_shares(ctx):
    return Outcome({"rest": shares(True, True, PATTERNS[0]), "active": shares(True, True, PATTERNS[1]), "mixed": shares(True, True, PATTERNS[2]), "withoutNoseEmitter": shares(False, True, PATTERNS[0])})


def chest_motion(ctx):
    motion = {m["bone"]: m for m in HUMAN["thermal"]["respiration"]["motion"]}
    tidal = PATTERNS[0]["tidalVolumeL"]
    full = constant("rest").at(0.4 * 5)["volume"]
    running = constant("active").at(0.4 * 2)["volume"]
    return Outcome({
        "fullVolumeL": round(full, 9),
        "chest": {"angleDeg": round(motion["chest"]["angleDeg"] * full / tidal, 9), "dy": round(motion["chest"]["dy"] * full / tidal, 9)},
        "abdomenDy": round(motion["abdomen"]["dy"] * full / tidal, 9),
        "runningVolumeL": round(running, 9),
        "runningChestAngleDeg": round(motion["chest"]["angleDeg"] * running / tidal, 9),
        "emptyChest": {"angleDeg": 0.0, "dy": 0.0},
    })


def no_respiration(ctx):
    return Outcome({"machineState": "respiration" in TRANSPORT["machine"]["thermal"] and TRANSPORT["machine"]["thermal"]["respiration"] or None})


def respiratory_heat(ctx):
    resp = HUMAN["thermal"]["respiration"]
    env = STORED["heat"]["environment"]
    rows = []
    for pattern in PATTERNS:
        h = heat(pattern, resp, env)
        stored = STORED["expected"][pattern["id"]]
        m, area = STORED["heat"]["metWM2"], STORED["heat"]["areaM2"]
        pa_kpa = h["vapourPa"] / 1000
        ashrae = {"sensibleW": 0.0014 * m * (34 - env["airTempC"]) * area, "latentW": 0.0173 * m * (5.87 - pa_kpa) * area}
        rel = lambda a, b: abs(a / b - 1)
        pinned = all(rel(h[k], stored["coolprop"][k]) < 1e-6 for k in ("sensibleW", "latentW", "dryAirKgS"))
        rows.append({"id": pattern["id"], "coolpropWithin": pinned, "ashraeWithin": rel(h["sensibleW"], ashrae["sensibleW"]) < STORED["tolerances"]["ashraeSensibleRel"] and rel(h["latentW"], ashrae["latentW"]) < STORED["tolerances"]["ashraeLatentRel"] if pattern["id"] == "rest" else None})
    return Outcome(rows)


def passenger_patterns(ctx):
    carrier = TRANSPORT["carrier"]
    toddler = next(p for p in carrier["thermal"]["passengers"] if p["id"] == "toddler")["respiration"]["patterns"]
    primary = carrier["thermal"]["respiration"]["patterns"]
    pose = {p["id"]: p["thermal"] for p in carrier["poses"]}
    bound = lambda patterns, name: next(p for p in patterns if p["id"] == name)
    toddler_rest = bound(toddler, pose["rest"]["passengers"]["toddler"]["breathing"])
    return Outcome({
        "primaryRateBpm": bound(primary, pose["rest"]["breathing"])["rateBpm"],
        "toddlerRateBpm": toddler_rest["rateBpm"],
        "toddlerTidalL": toddler_rest["tidalVolumeL"],
        "toddlerCycles": round(1.3 / (60 / toddler_rest["rateBpm"]), 9),
        "cryingToddlerPattern": bound(toddler, pose["crying"]["passengers"]["toddler"]["breathing"])["id"],
        "cryingPrimaryPattern": bound(primary, pose["crying"]["breathing"])["id"],
        "unknownSubject": next((p for p in carrier["thermal"]["passengers"] if p["id"] == "nobody"), None),
    })


def passenger_volumes(ctx):
    toddler = Ledger(lambda t: next(p for p in next(p for p in TRANSPORT["carrier"]["thermal"]["passengers"] if p["id"] == "toddler")["respiration"]["patterns"] if p["id"] == "rest"))
    primary = Ledger(lambda t: TRANSPORT["carrier"]["thermal"]["respiration"]["patterns"][0])
    return Outcome({"toddlerL": round(toddler.exhaled_l(0, 2.5), 9), "primaryL": round(primary.exhaled_l(0, 5), 9)})


def adapter() -> "Adapter":
    return (
        Adapter("python")
        .oracle("flow-integral", flow_integral)
        .oracle("interval-volumes", interval_volumes)
        .oracle("lung-volume", lung_volume)
        .oracle("pattern-change", pattern_change)
        .oracle("cycle-integral", cycle_integral)
        .oracle("loop-continuation", loop_continuation)
        .oracle("route-shares", route_shares)
        .oracle("chest-motion", chest_motion)
        .oracle("no-respiration", no_respiration)
        .oracle("respiratory-heat", respiratory_heat)
        .oracle("passenger-patterns", passenger_patterns)
        .oracle("passenger-volumes", passenger_volumes)
    )


if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    computed = compute(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = computed
        FIXTURE.write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        for key, value in computed.items():
            assert abs(value["exhaleL"] - fixture["expected"][key]["exhaleL"]) < 1e-12, "volume drift"
    for key, value in computed.items():
        print("respiration:", key, {k: round(v, 6) for k, v in value["coolprop"].items()}, {k: round(v, 3) for k, v in value["ashrae"].items()}, round(value["exhaleL"], 9))
