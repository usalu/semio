"""Independent reference for the airflow network, refrigeration, water use and fault inputs. Writes the fixtures.

EnergyPlus Engineering Reference: AirflowNetwork Model (surface crack, large openings, wind pressure),
Refrigeration Compressor Racks and Detailed Systems, Water System Components, Fault Models.
The network is solved by Gauss-Seidel bisection with a quadrature of the opening profile, the condenser by
relaxed fixed point iteration: neither shares a method with the engine.
"""
import json
import math
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[7]
ENGINE = next(ROOT.glob("*s/*plugins/*energy/*modules/*simulation/*engine"))
SEP = "\uFE0F"
GRAVITY, R_DRY, R_VAPOUR = 9.80665, 287.055, 461.52


def fixture(*parts):
    path = ENGINE
    for part in parts:
        path = next(path.glob("*" + part))
    return path / ("\U0001F523" + SEP + ".json")


def write(parts, data):
    fixture(*parts).write_text(json.dumps(data, indent=1) + "\n", encoding="utf-8")


def air_density(t, w, p):
    vapour = w * p / (0.621945 + w)
    return (p - vapour) / (R_DRY * (t + 273.15)) + vapour / (R_VAPOUR * (t + 273.15))


def air_cp(w):
    return 1004.84 + 1858.95 * w


def kinematic_viscosity(t, rho):
    return (1.71432e-5 + 4.828e-8 * t) / rho


def wind_coefficient(table, direction):
    spacing = 360.0 / len(table)
    points = [(i * spacing, table[i % len(table)]) for i in range(len(table) + 1)]
    x = direction % 360.0
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        if x0 <= x <= x1:
            return y0 + (y1 - y0) * (x - x0) / spacing
    raise AssertionError("direction")


def root_integral(low, high):
    """Integral of sqrt(dp) over a linear profile from low to high per unit height, positive parts only."""
    if abs(high - low) < 1e-9:
        d = max(0.5 * (low + high), 0.0)
        return d / math.sqrt(1e-3) if d < 1e-3 else math.sqrt(d)
    a, b = sorted((low, high))
    if b <= 0:
        return 0.0
    u0, u1 = math.sqrt(max(a, 0.0)), math.sqrt(b)
    f = lambda u: u * 2 * u
    return (u1 - u0) / 6 * (f(u0) + 4 * f((u0 + u1) / 2) + f(u1)) / (b - a)


def flows(case, path, index, pressures):
    net = case["network"]
    ids = net["zone_ids"]
    p = case["pressure_pa"]
    here = ids.index(path["zone_id"])
    near = case["zones"][here]
    neighbour = path["neighbour"]
    if "Zone" in neighbour:
        other = ids.index(neighbour["Zone"])
        far, far_p = case["zones"][other], pressures[other]
    else:
        far = case["outdoor"]
        speed = net["wind_speed_ratio"] * case["wind_speed_m_s"]
        cp = wind_coefficient(neighbour["Outdoors"]["wind_pressure_coefficients"], case["wind_direction_deg"])
        far_p = 0.5 * air_density(far["temperature_c"], far["humidity_ratio"], p) * cp * speed**2
    near_rho = air_density(near["temperature_c"], near["humidity_ratio"], p)
    far_rho = air_density(far["temperature_c"], far["humidity_ratio"], p)
    at = lambda z: (pressures[here] - near_rho * GRAVITY * z) - (far_p - far_rho * GRAVITY * z)
    kind, c = next(iter(path["component"].items()))
    if kind == "Crack":
        dp = at(path["elevation_m"])
        n = c["flow_exponent"]
        air, rho = (near, near_rho) if dp >= 0 else (far, far_rho)
        rho0 = air_density(20.0, 0.0, 101325.0)
        correction = (rho0 / rho) ** (n - 1) * (kinematic_viscosity(20.0, rho0) / kinematic_viscosity(air["temperature_c"], rho)) ** (2 * n - 1)
        size = abs(dp)
        flow = correction * c["flow_coefficient_kg_s"] * (size * 1e-3 ** (n - 1) if size < 1e-3 else size**n)
        return (flow, 0.0) if dp >= 0 else (0.0, flow)
    bottom, top = at(path["elevation_m"] - c["height_m"] / 2), at(path["elevation_m"] + c["height_m"] / 2)
    width = c["discharge_coefficient"] * c["width_m"] * case["open_fractions"][index]
    return (
        width * math.sqrt(2 * near_rho) * c["height_m"] * root_integral(bottom, top),
        width * math.sqrt(2 * far_rho) * c["height_m"] * root_integral(-bottom, -top),
    )


def balance(case, zone, pressures):
    ids = case["network"]["zone_ids"]
    total = 0.0
    for index, path in enumerate(case["network"]["paths"]):
        out, into = flows(case, path, index, pressures)
        if ids.index(path["zone_id"]) == zone:
            total += into - out
        if path["neighbour"].get("Zone") == ids[zone]:
            total += out - into
    return total


def solve_network(case):
    pressures = [0.0] * len(case["network"]["zone_ids"])
    for _ in range(4000):
        change = 0.0
        for zone in range(len(pressures)):
            low, high = -200.0, 200.0
            for _ in range(70):
                mid = (low + high) / 2
                trial = pressures[:]
                trial[zone] = mid
                if balance(case, zone, trial) > 0:
                    low = mid
                else:
                    high = mid
            change = max(change, abs(low - pressures[zone]))
            pressures[zone] = low
        if change < 1e-11:
            break
    assert max(abs(balance(case, z, pressures)) for z in range(len(pressures))) < 1e-7, case["name"]
    ids = case["network"]["zone_ids"]
    zones = [dict(outdoor=0.0, mass=0.0, w_k=0.0, heat=0.0) for _ in ids]

    def mix(zone, mass, air):
        capacity = mass * air_cp(air["humidity_ratio"])
        zones[zone]["mass"] += mass
        zones[zone]["w_k"] += capacity
        zones[zone]["heat"] += capacity * air["temperature_c"]

    for index, path in enumerate(case["network"]["paths"]):
        out, into = flows(case, path, index, pressures)
        here = ids.index(path["zone_id"])
        if "Zone" in path["neighbour"]:
            there = ids.index(path["neighbour"]["Zone"])
            mix(here, into, case["zones"][there])
            mix(there, out, case["zones"][here])
        else:
            zones[here]["outdoor"] += into
    o = case["outdoor"]
    rho = air_density(o["temperature_c"], o["humidity_ratio"], case["pressure_pa"])
    exchange = [dict(outdoor_air_m3_s=z["outdoor"] / rho, mixing_mass_kg_s=z["mass"], mixing_w_k=z["w_k"], mixing_temperature_c=z["heat"] / z["w_k"] if z["w_k"] > 0 else 0.0) for z in zones]
    return pressures, exchange


def crack(zone, neighbour, height, coefficient=0.01, exponent=0.65):
    return dict(zone_id=zone, neighbour=neighbour, elevation_m=height, component=dict(Crack=dict(flow_coefficient_kg_s=coefficient, flow_exponent=exponent)))


def opening(zone, neighbour, height, width=0.9, tall=2.0, cd=0.6):
    return dict(zone_id=zone, neighbour=neighbour, elevation_m=height, component=dict(Opening=dict(discharge_coefficient=cd, width_m=width, height_m=tall)))


def outdoors(*cp):
    return dict(Outdoors=dict(wind_pressure_coefficients=list(cp)))


def air(t, w=0.005):
    return dict(temperature_c=t, humidity_ratio=w)


def network(name, zone_ids, paths, zones, wind=0.0, direction=0.0, outdoor=0.0, ratio=1.0, open_fractions=None):
    return dict(name=name, network=dict(zone_ids=zone_ids, paths=paths, wind_speed_ratio=ratio), outdoor=air(outdoor, 0.003), pressure_pa=101325.0, wind_speed_m_s=wind, wind_direction_deg=direction, zones=zones, open_fractions=open_fractions or [1.0] * len(paths))


def airflow():
    cases = [
        network("stack through two cracks", [1], [crack(1, outdoors(0.0), 0.5), crack(1, outdoors(0.0), 5.5)], [air(20.0)]),
        network("wind across a zone", [1], [crack(1, outdoors(0.6, -0.3, -0.5, -0.3), 1.5), crack(1, outdoors(-0.5, -0.3, 0.6, -0.3), 1.5)], [air(10.0)], wind=5.0, direction=30.0, outdoor=10.0, ratio=0.7),
        network("two zones and an open door", [1, 2], [crack(1, outdoors(0.4), 1.0), crack(2, outdoors(-0.4), 1.0, 0.02), opening(1, dict(Zone=2), 1.0)], [air(24.0), air(16.0)], wind=3.0, outdoor=5.0),
        network("window half open", [7], [opening(7, outdoors(0.3), 1.5, 1.2, 1.2), crack(7, outdoors(-0.2), 0.2)], [air(22.0)], wind=2.0, outdoor=-5.0, open_fractions=[0.5, 1.0]),
    ]
    for case in cases:
        case["pressures_pa"], case["exchange"] = solve_network(case)
    good = cases[0]["network"]

    def broken(code, **changes):
        return dict(code=code, network={**good, **changes})

    path = good["paths"][0]
    refusals = [
        broken("airflow-zones", zone_ids=[1, 1]),
        broken("airflow-zone-reference", paths=[{**path, "zone_id": 9}]),
        broken("airflow-coefficient", paths=[crack(1, outdoors(0.0), 0.0, 0.0)]),
        broken("airflow-exponent", paths=[crack(1, outdoors(0.0), 0.0, 0.01, 0.4)]),
        broken("airflow-discharge", paths=[opening(1, outdoors(0.0), 1.0, cd=1.5)]),
        broken("airflow-opening-size", paths=[opening(1, outdoors(0.0), 1.0, width=0.0)]),
        broken("airflow-wind-coefficients", paths=[crack(1, outdoors(), 0.0)]),
        broken("airflow-wind-speed-ratio", wind_speed_ratio=0.0),
        broken("airflow-isolated-zone", zone_ids=[1, 2]),
    ]
    write(["airflow_network", "multizone", "tests", "fixtures"], dict(cases=cases, refusals=refusals))
    for case in cases:
        print(case["name"], [round(p, 4) for p in case["pressures_pa"]], [round(z["outdoor_air_m3_s"], 4) for z in case["exchange"]])


def polynomial(c, s, d):
    terms = [1, s, d, s * s, s * d, d * d, s**3, d * s * s, s * d * d, d**3]
    return sum(a * b for a, b in zip(c, terms))


def refrigeration_step(plant, load_fraction, defrost_fraction, outdoor):
    load = plant["design_load_w"] * load_fraction
    defrost = plant["defrost_power_w"] * defrost_fraction
    u = plant["condenser_rated_rejection_w"] / plant["condenser_rated_temperature_difference_k"]
    s, n = plant["evaporating_temperature_c"], plant["compressor_count"]
    low, high = plant["minimum_condensing_temperature_c"], plant["maximum_condensing_temperature_c"]

    def compressors(d):
        capacity = n * polynomial(plant["capacity_coefficients"], s, d)
        power = n * polynomial(plant["power_coefficients"], s, d)
        served = min(load, capacity)
        return served, power * served / capacity

    def required(d):
        return max(low, outdoor + sum(compressors(d)) / u)

    base = dict(served_w=0.0, compressor_w=0.0, fan_w=0.0, defrost_w=defrost, rejected_w=0.0)
    if max(low, outdoor) > high or (load > 0 and required(high) > high):
        return dict(base, condensing_temperature_c=high, unmet_w=load)
    if load == 0:
        return dict(base, condensing_temperature_c=max(low, outdoor), unmet_w=0.0)
    d = max(low, outdoor)
    for _ in range(400):
        d += 0.5 * (required(d) - d)
    assert abs(required(d) - d) < 1e-9
    served, power = compressors(d)
    share = min((served + power) / (u * (d - outdoor)), 1.0)
    return dict(condensing_temperature_c=d, served_w=served, compressor_w=power, fan_w=plant["condenser_fan_power_w"] * share, defrost_w=defrost, rejected_w=served + power, unmet_w=load - served)


def refrigeration():
    base = dict(design_load_w=40000.0, evaporating_temperature_c=-10.0, compressor_count=2,
                capacity_coefficients=[42000.0, 1500.0, -300.0, 18.0, -12.0, -0.8, 0.05, -0.04, -0.02, 0.001],
                power_coefficients=[5200.0, -20.0, 130.0, -0.9, 2.1, 0.4, -0.004, 0.006, 0.008, -0.001],
                condenser_rated_rejection_w=70000.0, condenser_rated_temperature_difference_k=10.0, condenser_fan_power_w=1500.0,
                minimum_condensing_temperature_c=25.0, maximum_condensing_temperature_c=55.0, defrost_power_w=3000.0)
    inputs = [
        ("floating head on a warm day", base, 1.0, 0.0, 28.0),
        ("head pressure floor with cycling fans", base, 0.5, 0.25, 0.0),
        ("capacity short of the load", {**base, "compressor_count": 1, "design_load_w": 60000.0}, 1.0, 0.0, 30.0),
        ("no load", base, 0.0, 1.0, 10.0),
        ("condenser cannot reject", base, 1.0, 0.0, 52.0),
    ]
    cases = [dict(name=name, plant=p, load_fraction=l, defrost_fraction=d, outdoor_c=t, **refrigeration_step(p, l, d, t)) for name, p, l, d, t in inputs]
    refusals = [dict(code=code, plant={**base, **changes}, load_fraction=fraction) for code, changes, fraction in [
        ("refrigeration-load", dict(design_load_w=-1.0), 0.5),
        ("refrigeration-evaporating", dict(evaporating_temperature_c=30.0), 0.5),
        ("refrigeration-compressors", dict(compressor_count=0), 0.5),
        ("refrigeration-curve", dict(capacity_coefficients=[0.0] * 10), 0.5),
        ("refrigeration-condenser", dict(condenser_rated_rejection_w=0.0), 0.5),
        ("refrigeration-temperature-difference", dict(condenser_rated_temperature_difference_k=0.0), 0.5),
        ("refrigeration-fan", dict(condenser_fan_power_w=-1.0), 0.5),
        ("refrigeration-condensing-range", dict(maximum_condensing_temperature_c=20.0), 0.5),
        ("refrigeration-defrost", dict(defrost_power_w=-1.0), 0.5),
        ("refrigeration-fraction", dict(), 1.5),
    ]]
    write(["refrigeration", "compressor-system", "tests", "fixtures"], dict(cases=cases, refusals=refusals))
    for case in cases:
        print(case["name"], round(case["condensing_temperature_c"], 3), round(case["compressor_w"], 1), round(case["unmet_w"], 1))


def water():
    base = dict(peak_flow_l_s=0.4, pumping_head_pa=300000.0, pump_efficiency=0.6)
    cases = []
    for system, fraction in [(base, 1.0), (base, 0.25), ({**base, "pumping_head_pa": 0.0}, 0.5), (base, 0.0)]:
        volume = system["peak_flow_l_s"] * fraction * 3600.0 / 1000.0
        pump = volume * system["pumping_head_pa"] / system["pump_efficiency"] / 3600.0
        cases.append(dict(system=system, fraction=fraction, dt_s=3600.0, volume_m3=volume, pump_w=pump))
    refusals = [dict(code=code, system={**base, **changes}, fraction=fraction) for code, changes, fraction in [
        ("water-peak-flow", dict(peak_flow_l_s=-1.0), 0.5),
        ("water-pumping-head", dict(pumping_head_pa=-1.0), 0.5),
        ("water-pump-efficiency", dict(pump_efficiency=0.0), 0.5),
        ("water-fraction", dict(), 1.5),
    ]]
    write(["water", "use", "tests", "fixtures"], dict(cases=cases, refusals=refusals))


def faults():
    offset = dict(ThermostatOffset=dict(offset_k=2.0))
    boiler = dict(BoilerDegradation=dict(efficiency_factor=0.8))
    chiller = dict(ChillerFouling=dict(capacity_factor=0.9, cop_factor=0.85))

    def damper(stuck):
        return dict(DamperStuck=dict(stuck=stuck))

    def case(parameters, severity, availability, stated, changed):
        return dict(fault=dict(severity=severity, parameters=parameters), availability=availability, stated=stated, changed=changed)

    cases = [
        case(offset, 1.0, 1.0, [21.0], [21.0 - 2.0]),
        case(offset, 0.5, 0.0, [21.0], [21.0]),
        case(boiler, 0.5, 1.0, [0.9], [0.9 * 0.9]),
        case(chiller, 1.0, 0.5, [100000.0, 4.0], [95000.0, 4.0 * 0.925]),
        case(damper("Closed"), 0.5, 1.0, [0.4], [0.2]),
        case(damper("Open"), 1.0, 1.0, [0.15], [1.0]),
        case(damper(dict(Leaking=dict(leakage_fraction=0.2))), 1.0, 1.0, [0.0], [0.2]),
    ]
    refusals = [dict(code=code, fault=dict(severity=severity, parameters=parameters)) for code, severity, parameters in [
        ("fault-severity", 1.5, offset),
        ("fault-offset", 1.0, dict(ThermostatOffset=dict(offset_k=30.0))),
        ("fault-factor", 1.0, dict(BoilerDegradation=dict(efficiency_factor=0.0))),
        ("fault-leakage", 1.0, damper(dict(Leaking=dict(leakage_fraction=2.0)))),
    ]]
    write(["faults", "parameters", "tests", "fixtures"], dict(cases=cases, refusals=refusals))


for run in (airflow, refrigeration, water, faults):
    run()
