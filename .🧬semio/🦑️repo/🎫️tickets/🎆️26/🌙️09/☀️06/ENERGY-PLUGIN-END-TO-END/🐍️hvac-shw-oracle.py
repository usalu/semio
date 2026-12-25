"""Independent reference for the mixed hot water tank: RK4 in one second substeps with bisected setpoint events.

EnergyPlus Engineering Reference, mixed water tank (WaterHeater:Mixed, Modulate control). Writes the fixtures.
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[7]
FIXTURE = next(ROOT.glob("*s/*plugins/*energy/*modules/*simulation/*engine/*shw/*mixed-storage/*tests/*fixtures")) / "\U0001F523\uFE0F.json"


def density(t):
    return 999.8395 + 0.06737 * t - 0.01052 * t * t


def specific_heat(t):
    return 4217.0 - 1.2 * t + 0.003 * t * t


def step(tank, start, fraction, dt):
    setpoint, mains, ambient = tank["setpoint_c"], tank["mains_temperature_c"], tank["ambient_temperature_c"]
    ua, capacity = tank["ua_w_per_k"], tank["heater_capacity_w"]
    rho, cp = density(setpoint), specific_heat(setpoint)
    c = rho * tank["storage_volume_m3"] * cp
    mcp = tank["peak_draw_l_s"] * 1e-3 * fraction * rho * cp
    holding = ua * (setpoint - ambient) + mcp * (setpoint - mains)

    def heater(t):
        if t < setpoint:
            return capacity
        if t > setpoint:
            return 0.0
        return min(max(holding, 0.0), capacity)

    def advance(t, q, h):
        def rate(x):
            return (q + ua * (ambient - x) + mcp * (mains - x)) / c

        k1 = rate(t)
        k2 = rate(t + h / 2 * k1)
        k3 = rate(t + h / 2 * k2)
        k4 = rate(t + h * k3)
        end = t + h / 6 * (k1 + 2 * k2 + 2 * k3 + k4)
        middle = t + h / 24 * (5 * k1 + 4 * k2 + 4 * k3 - k4)
        return end, h / 6 * (t + 4 * middle + end)

    t, left, heat, area, deficit = start, dt, 0.0, 0.0, 0.0
    while left > 1e-9:
        h = min(1.0, left)
        q = heater(t)
        if t == setpoint and q == holding:
            end, part = setpoint, setpoint * h
        else:
            end, part = advance(t, q, h)
            if t != setpoint and (t - setpoint) * (end - setpoint) <= 0:
                low, high = 0.0, h
                for _ in range(60):
                    mid = (low + high) / 2
                    if (advance(t, q, mid)[0] - setpoint) * (t - setpoint) > 0:
                        low = mid
                    else:
                        high = mid
                h = high
                part = advance(t, q, h)[1]
                end = setpoint
        heat += q * h
        area += part
        if min(t, end) < setpoint:
            deficit += setpoint * h - part
        t = end
        left -= h
    mean = area / dt
    return {
        "draw_fraction": fraction,
        "temperature_c": t,
        "mean_temperature_c": mean,
        "heat_w": heat / dt,
        "purchased_w": heat / dt / tank["efficiency"],
        "draw_w": mcp * (mean - mains),
        "loss_w": ua * (mean - ambient),
        "stored_w": c * (t - start) / dt,
        "unmet_w": mcp * deficit / dt,
        "carrier": "NaturalGas" if tank["source"] == "NaturalGas" else "Electricity",
    }


def tank(**changes):
    base = dict(storage_volume_m3=0.3, ua_w_per_k=2.5, source="Electricity", efficiency=0.98, heater_capacity_w=4500.0, setpoint_c=60.0, mains_temperature_c=10.0, ambient_temperature_c=18.0, peak_draw_l_s=0.1)
    base.update(changes)
    return base


CASES = [
    ("electric holds the setpoint through a draw", tank(heater_capacity_w=30000.0), 60.0, [0.5]),
    ("gas recovers from cold and then holds", tank(source="NaturalGas", efficiency=0.8, heater_capacity_w=12000.0), 40.0, [0.0, 0.0]),
    ("capacity short of the draw, then recovery", tank(), 60.0, [1.0, 0.3, 0.0, 0.0]),
    ("heat pump standby", tank(source="HeatPump", efficiency=3.2, heater_capacity_w=2000.0), 60.0, [0.0, 0.0]),
    ("starts above the setpoint and cools onto it", tank(), 60.5, [0.1]),
    ("surroundings warmer than the tank", tank(setpoint_c=30.0, ambient_temperature_c=45.0, ua_w_per_k=8.0), 30.0, [0.0]),
    ("lossless tank without draw", tank(ua_w_per_k=0.0), 50.0, [0.0]),
]

REFUSALS = [
    ("shw-volume", dict(storage_volume_m3=0.0), 0.5),
    ("shw-loss-coefficient", dict(ua_w_per_k=-1.0), 0.5),
    ("shw-efficiency", dict(efficiency=1.2), 0.5),
    ("shw-cop", dict(source="HeatPump", efficiency=0.9), 0.5),
    ("shw-capacity", dict(heater_capacity_w=0.0), 0.5),
    ("shw-setpoint", dict(setpoint_c=100.0), 0.5),
    ("shw-mains-temperature", dict(mains_temperature_c=60.0), 0.5),
    ("shw-peak-draw", dict(peak_draw_l_s=-0.1), 0.5),
    ("shw-draw-fraction", dict(), 1.5),
]


def main():
    cases = []
    for name, values, start, fractions in CASES:
        temperature, steps = start, []
        for fraction in fractions:
            steps.append(step(values, temperature, fraction, 3600.0))
            temperature = steps[-1]["temperature_c"]
            last = steps[-1]
            assert abs(last["heat_w"] - last["draw_w"] - last["loss_w"] - last["stored_w"]) < 1e-6 * max(abs(last["heat_w"]), 1.0), name
        cases.append({"name": name, "tank": values, "start_temperature_c": start, "dt_s": 3600.0, "steps": steps})
    refusals = [{"code": code, "tank": tank(**changes), "draw_fraction": fraction} for code, changes, fraction in REFUSALS]
    FIXTURE.write_text(json.dumps({"cases": cases, "refusals": refusals}, indent=1) + "\n", encoding="utf-8")
    for case in cases:
        print(case["name"], [(round(s["temperature_c"], 3), round(s["heat_w"], 1), round(s["unmet_w"], 1)) for s in case["steps"]])


main()
