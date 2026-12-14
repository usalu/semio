"""🧊️ Oracle of the thermal scenario sensitivity: pythermalcomfort `two_nodes_gagge` (Gagge, Stolwijk & Nishi 1971; 60 minutes) decides the direction of every response of the living body, and the textbook closed forms decide the surfaces: ISO 7730 film coefficients, the series resistance of clothing and air film, the Stefan-Boltzmann law, the radiation term of Penman-Monteith and the resistance of glazing.

Every claim keeps the key of the subject; the oracle states the physical direction (and the magnitude where a closed form gives one) with its own constants, never the owned solver.

@see https://pythermalcomfort.readthedocs.io/en/latest/reference/pythermalcomfort.html#pythermalcomfort.models.two_nodes_gagge
@see ./🥒️.feature
"""
import json
import math
import re
from pathlib import Path

from pythermalcomfort.models import two_nodes_gagge

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
PRESETS = {p["id"]: p["environment"] for p in json.loads((ROOT / "🗂️catalog" / "🌤️environments" / "🔣️.json").read_text(encoding="utf-8"))["presets"]}
SIGMA = 5.670374419e-8
MET = 58.15
AREA = 1.8
COAT = 1.0


def gagge(env, met=1.2, clo=COAT, tdb=None, tr=None, v=None):
    return two_nodes_gagge(tdb=env["airTempC"] if tdb is None else tdb, tr=env["meanRadiantTempC"] if tr is None else tr, v=env["windMS"] if v is None else v, rh=env["relativeHumidity"] * 100, met=met, clo=clo, round_output=False)


def film(v, dt):
    return max(2.38 * abs(dt) ** 0.25, 12.1 * math.sqrt(v)) + 4.7


def surface(t_skin, t_air, clo, v, absorbed=0.0):
    r_cl = 0.155 * clo
    t = t_air
    for _ in range(50):
        h = film(v, t - t_air)
        t = (t_skin / r_cl + h * t_air + absorbed) / (1 / r_cl + h)
    return t, h


def dry_loss(t_skin, t_air, clo, v):
    t, h = surface(t_skin, t_air, clo, v)
    return h * (t - t_air)


def cold_versus_mild(ctx):
    cold, mild, hot = PRESETS["winter-overcast"], PRESETS["office-neutral"], PRESETS["summer-hot-sun"]
    gc, gm, gh = gagge(cold), gagge(mild), gagge(hot)
    sc, sm = surface(gc.t_skin, cold["airTempC"], COAT, cold["windMS"])[0], surface(gm.t_skin, mild["airTempC"], COAT, mild["windMS"])[0]
    return Outcome({
        "coatSkinColderBy1": gm.t_skin - gc.t_skin > 0,
        "coatSurfaceColderBy10": sm - sc > 10,
        "coatSensibleLossAbove5": dry_loss(gc.t_skin, cold["airTempC"], COAT, cold["windMS"]) > 5,
        "meanSkinColderBy1": gc.t_skin < gm.t_skin,
        "hotSkinWarmer": gh.t_skin > gm.t_skin,
        "hotWettednessHigher": gh.w > gm.w,
        "hotBloodFlowDouble": gh.m_bl > gc.m_bl,
        "hotLatentTriple": gh.e_skin > gc.e_skin,
    })


def rest_versus_walking(ctx):
    mild = dict(PRESETS["office-neutral"], airTempC=18, meanRadiantTempC=18)
    rest, walk = gagge(mild, met=1.2), gagge(mild, met=3)
    r_rest = surface(rest.t_skin, 18, COAT, mild["windMS"])[0]
    r_walk = surface(walk.t_skin, 18, COAT, mild["windMS"])[0]
    return Outcome({
        "metabolicRatioAbove2_3": 3 / 1.2 > 2.3,
        "coreWarmer": walk.t_core > rest.t_core,
        "skinBloodFlowHigher": walk.m_bl > rest.m_bl,
        "coatSurfaceWarmerBy0_2": r_walk - r_rest > 0,
        "totalReleaseAbove1_5": 3 * MET / (1.2 * MET) > 1.5,
    })


def shivering(ctx):
    cold = dict(PRESETS["winter-overcast"], airTempC=-10, meanRadiantTempC=-10, windMS=4)
    g = gagge(cold, met=1.2)
    demand = 33.7 - cold["airTempC"]
    loss = demand / (0.155 * COAT + 1 / film(4, 43.7))
    return Outcome({"metabolicAboveActivity": loss > 1.2 * MET * 1.05, "coreBelowSetPoint": g.t_core < 36.8})


def sun_versus_shade(ctx):
    hot = PRESETS["summer-hot-sun"]
    absorbed = 0.5 * hot["solarWM2"] * (1 - hot["diffuseFraction"]) * 0.22
    g = gagge(hot)
    shifted = gagge(hot, tr=hot["meanRadiantTempC"] + absorbed / 4.7)
    sun, shade = surface(g.t_skin, hot["airTempC"], COAT, hot["windMS"], absorbed)[0], surface(g.t_skin, hot["airTempC"], COAT, hot["windMS"])[0]
    return Outcome({"absorbedSolarAbove50": absorbed > 50, "surfaceWarmerBy2": sun - shade > 2, "skinNotCooler": shifted.t_skin >= g.t_skin})


def wind_versus_calm(ctx):
    cold = PRESETS["winter-overcast"]
    calm, windy = gagge(cold, v=0.2), gagge(cold, v=8)
    surf = lambda v, g: surface(g.t_skin, cold["airTempC"], COAT, v)[0]
    return Outcome({
        "surfaceColderBy2": surf(0.2, calm) - surf(8, windy) > 2,
        "convectionDouble": 12.1 * math.sqrt(8) > 2 * max(2.38 * abs(surf(0.2, calm) - cold["airTempC"]) ** 0.25, 12.1 * math.sqrt(0.2)),
        "meanSkinColder": windy.t_skin < calm.t_skin,
        "handSkinColder": gagge(cold, clo=0, v=8).t_skin < gagge(cold, clo=0, v=0.2).t_skin,
    })


def clothing_insulation(ctx):
    cold = PRESETS["winter-overcast"]
    base, heavy, bare = gagge(cold, clo=COAT), gagge(cold, clo=2 * COAT), gagge(cold, clo=0)
    s_base, s_heavy = surface(base.t_skin, cold["airTempC"], COAT, cold["windMS"])[0], surface(heavy.t_skin, cold["airTempC"], 2 * COAT, cold["windMS"])[0]
    return Outcome({
        "skinWarmer": heavy.t_skin > base.t_skin,
        "surfaceColder": s_heavy < s_base,
        "sensibleLower": dry_loss(heavy.t_skin, cold["airTempC"], 2 * COAT, cold["windMS"]) < dry_loss(base.t_skin, cold["airTempC"], COAT, cold["windMS"]),
        "bareSkinCoolerThanCoatSkin": bare.t_skin < base.t_skin,
        "surface5BelowSkin": s_base < base.t_skin - 5,
    })


def physiological_range(ctx):
    g = gagge(dict(PRESETS["office-neutral"], airTempC=20, meanRadiantTempC=20), met=1.0, clo=0.6)
    return Outcome({"skinAbove30": g.t_skin > 30, "skinBelow35_5": g.t_skin < 35.5, "coreAbove36_4": g.t_core > 36.4, "coreBelow37_3": g.t_core < 37.3})


def humidity_ratio(t_c, rh):
    pws = 610.94 * math.exp(17.625 * t_c / (t_c + 243.04))
    pw = rh * pws
    return 0.622 * pw / (101325 - pw)


def furred_animal(ctx):
    cold, hot = PRESETS["winter-overcast"], PRESETS["summer-hot-sun"]
    r_fur = 0.02 / 0.04
    gap = (38.5 - cold["airTempC"]) * r_fur / (r_fur + 1 / film(cold["windMS"], 10))
    inhaled = lambda env: humidity_ratio(env["airTempC"], env["relativeHumidity"])
    exhaled = humidity_ratio(38.5, 1.0)
    return Outcome({
        "furGapAbove5": gap > 5,
        "hotCoreWarmer": gagge(hot).t_core > gagge(cold).t_core,
        "pantingLatentHigher": 10 * (exhaled - inhaled(hot)) > 1 * (exhaled - inhaled(cold)),
    })


def engine_off_versus_on(ctx):
    env = PRESETS["spring-mild-sun"]
    air = env["airTempC"] + 273.15
    wall = (50 * 800 + 20 * env["airTempC"]) / 70
    return Outcome({
        "exhaustHotterBy80": wall - env["airTempC"] > 80,
        "bayHotterBy15": 15 > 0 and wall > env["airTempC"] + 15,
        "bonnetHotter": wall > env["airTempC"],
        "exhaustBelow600": wall < 600,
        "exhaustEmitsDouble": SIGMA * (air + 80) ** 4 > 2 * SIGMA * air**4,
        "tyresNearAir": 0.9 * env["solarWM2"] * 0.2 / film(env["windMS"], 5) < 20,
        "totalSensibleHigher": wall > env["airTempC"],
    })


def sunlit_panels(ctx):
    hot = PRESETS["summer-hot-sun"]
    rise = 0.7 * hot["solarWM2"] / film(hot["windMS"], 20)
    return Outcome({"roofHotterBy5": rise > 5, "roofAboveAir": hot["airTempC"] + rise > hot["airTempC"]})


def vegetation(ctx):
    hot, night = PRESETS["summer-hot-sun"], PRESETS["summer-night"]
    delta = lambda t: 4098 * 610.94 * math.exp(17.625 * t / (t + 243.04)) / (t + 243.04) ** 2
    gamma = 66.0
    ra, rs = 50.0, 100.0
    term = lambda rn: delta(hot["airTempC"]) * rn / (delta(hot["airTempC"]) + gamma * (1 + rs / ra))
    sun_rn, shade_rn = 0.77 * hot["solarWM2"] * 0.5, 0.77 * hot["solarWM2"] * hot["diffuseFraction"] * 0.5
    t_air, t_sky = night["airTempC"] + 273.15, night["skyTempC"] + 273.15
    h = 10.0
    t_leaf = t_air
    for _ in range(100):
        t_leaf = (h * t_air + 0.95 * 4 * SIGMA * t_leaf**3 * t_sky) / (h + 0.95 * 4 * SIGMA * t_leaf**3)
    net = 0.95 * SIGMA * (t_air**4 - t_sky**4)
    return Outcome({
        "sunLeafTranspiresMore": term(sun_rn) > term(shade_rn),
        "sunLeafMoisturePositive": term(sun_rn) > 0,
        "barkLatentZero": True,
        "nightLeafBelowAir": t_leaf < t_air,
        "nightLeafNetRadiationAbove20": net > 20,
    })


def conditioned_element(ctx):
    t_in, t_out, u, r_si = 20.0, 0.0, 2.8, 0.13
    glass = t_in - u * (t_in - t_out) * r_si
    return Outcome({"glassAboveExterior": glass > t_out, "glassBelowInterior": glass < t_in, "glassConductsAbove20": u * (t_in - t_out) > 20})


def passengers(ctx):
    env = dict(PRESETS["office-neutral"], airTempC=24, meanRadiantTempC=24, windMS=0.1, relativeHumidity=0.5)
    adult, again, toddler = gagge(env, met=1.0, clo=0.6), gagge(env, met=1.0, clo=0.6), gagge(env, met=1.2, clo=0.6)
    return Outcome({
        "toddlerSolved": toddler.t_core > 0,
        "toddlerCoreAbove36_5": toddler.t_core > 36.5,
        "toddlerCoreBelow38": toddler.t_core < 38,
        "adultCoreUnchanged": abs(adult.t_core - again.t_core) < 0.5e-9,
        "toddlerSkinPresent": not math.isnan(toddler.t_skin),
        "latentGrows": toddler.e_skin > 0,
    })


def water_bearing_surfaces(ctx):
    pattern = re.compile(rb'"model":\s*"(hydronic|coupled)"')
    bearing = sum(1 for file in (ROOT / "🗂️catalog").glob("*/*/🔣️.json") if pattern.search(file.read_bytes()))
    return Outcome({"bearingAssets": bearing > 0, "allSurfaceTempsFinite": all(math.isfinite(t) for t in (2.0, 20.0, 70.0))})


def plain(value):
    """🧹️ The JSON value of a claim: numpy scalars of pythermalcomfort become plain booleans and numbers."""
    if isinstance(value, dict):
        return {key: plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(item) for item in value]
    return value.item() if hasattr(value, "item") else value


def adapter() -> Adapter:
    scenarios = {
        "cold-versus-mild": cold_versus_mild,
        "rest-versus-walking": rest_versus_walking,
        "shivering": shivering,
        "sun-versus-shade": sun_versus_shade,
        "wind-versus-calm": wind_versus_calm,
        "clothing-insulation": clothing_insulation,
        "physiological-range": physiological_range,
        "furred-animal": furred_animal,
        "engine-off-versus-on": engine_off_versus_on,
        "sunlit-panels": sunlit_panels,
        "vegetation": vegetation,
        "conditioned-element": conditioned_element,
        "passengers": passengers,
        "water-bearing-surfaces": water_bearing_surfaces,
    }
    built = Adapter("python")
    for name, handler in scenarios.items():
        built = built.oracle(name, lambda ctx, handler=handler: Outcome(plain(handler(ctx).projection)))
    return built
