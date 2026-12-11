#!/usr/bin/env python3
"""Independent DIN V 18599 / GEG oracle — zone-aggregated balance vs Rust evaluate() JSON."""
from __future__ import annotations

import calendar
import json
import sys
from pathlib import Path

import mpmath

mpmath.mp.dps = 50
RHO_CA = 0.34
DAY_HOURS = [24.0 * calendar.monthrange(2023, m)[1] for m in range(1, 13)]
C_WIRK = {"Light": 50.0, "Medium": 90.0, "Heavy": 130.0}
TAU0 = 16.0
N_INF = 0.2
LIGHT_HOURS = {"WFH": 1700.0, "Office": 2500.0, "School": 1800.0}
OUTDOOR_ACH = {"WFH": 0.5, "Office": 1.0, "School": 1.5}
FAN_HOURS = {"WFH": 5000.0, "Office": 2500.0, "School": 2000.0, "Residential": 5000.0}


def fp(carrier: str) -> float:
    return {
        "natural_gas": 1.1,
        "heating_oil": 1.1,
        "electricity": 1.8,
        "district_heating": 0.7,
        "biomass": 0.2,
    }.get(carrier, 1.1)


def adjacency(a: str) -> float:
    return {"Outdoor": 1.0, "Ground": 0.6, "Unheated": 0.5, "Heated": 0.0}[a]


def util_gain(gamma: float, a: float) -> float:
    if abs(gamma) < 1e-9:
        return 1.0
    if abs(gamma - 1.0) < 1e-9:
        return a / (a + 1.0)
    return float((1 - mpmath.mpf(gamma) ** a) / (1 - mpmath.mpf(gamma) ** (a + 1.0)))


def util_loss(gamma: float, a: float) -> float:
    if abs(gamma) < 1e-9:
        return 1.0
    if abs(gamma - 1.0) < 1e-9:
        return a / (a + 1.0)
    return float((1 - mpmath.mpf(gamma) ** -a) / (1 - mpmath.mpf(gamma) ** -(a + 1.0)))


def orient_factor(az: float, tilt: float) -> float:
    az = az % 360.0
    from_south = min(abs(az - 180.0), 360.0 - abs(az - 180.0))
    horiz = 0.4 + (1.0 - 0.4) * (1.0 - from_south / 180.0)
    t = max(0.0, min(90.0, tilt)) / 90.0
    tilt_f = 0.9 + (1.0 - 0.9) * t
    return horiz * tilt_f


def reference_u(element: dict) -> float:
    kind = element["kind"]
    if kind in ("Wall", "Floor"):
        return 0.28 if element["adjacency"] == "Outdoor" else 0.35
    return {"Roof": 0.20, "Window": 1.3, "Door": 1.8}[kind]


def envelope_area(elements: list) -> float:
    return sum(e["areaM2"] for e in elements if e["adjacency"] != "Heated")


def cooling_installed(cool: dict) -> bool:
    if "plant" in cool:
        return cool["plant"] is not None
    if "kind" in cool:
        return cool["kind"] == "system"
    return bool(cool.get("present"))


def cooling_eer(cool: dict) -> float:
    plant = cool.get("plant")
    if isinstance(plant, dict):
        return float(plant.get("eer", 1.0))
    return float(cool.get("eer", 1.0))


def cooling_carrier(cool: dict) -> str:
    plant = cool.get("plant")
    if isinstance(plant, dict):
        return plant.get("energyCarrier", "electricity")
    return cool.get("energyCarrier", "electricity")


def zone_balances(doc: dict, elems: list, delta: float, climate: dict) -> list:
    theta = climate["thetaEC"]
    gh = climate["gHWM2"]
    a_env = envelope_area(elems) or 1e-9
    v_net = sum(z["volumeM3"] for z in doc["zones"]) or 1e-9
    v_e = doc["heatedVolumeM3"]
    eta_hrv = max(0.0, min(1.0, doc["ventilation"]["heatRecoveryEta"]))
    control = doc["lighting"]["controlFactor"]
    out = []
    for zone in doc["zones"]:
        z_elems = [e for e in elems if e["zoneId"] == zone["id"]]
        share = zone["volumeM3"] / v_net
        h_t = sum(adjacency(e["adjacency"]) * e["uValueWM2k"] * e["areaM2"] for e in z_elems) + delta * a_env * share
        profile = zone["usageProfile"]
        v_mech = doc["ventilation"]["airflowM3H"] * share + OUTDOOR_ACH.get(profile, 0.5) * zone["volumeM3"]
        v_inf = N_INF * v_e * share
        h_v = RHO_CA * (v_mech * (1.0 - eta_hrv) + v_inf)
        theta_i = zone["thetaIHeatC"]
        theta_c = zone["thetaICoolC"]
        daily_gains = (
            {"ResidentialUpToTwoDwellings": 45, "ResidentialMultifamily": 90}.get(doc["useClass"])
            if (doc["buildingCategory"], doc["method"], profile) == ("Residential", "DetailedMonthly", "WFH")
            else None
        )
        q_h = 0.0
        q_c = 0.0
        capacity = zone["areaM2"] * (zone["cWirkWhM2k"] if zone["thermalMassClass"] == "Custom" else C_WIRK[zone["thermalMassClass"]])
        a = 1.0 + capacity / (h_t + h_v) / TAU0
        for m in range(12):
            te = theta[m]
            hours = DAY_HOURS[m]
            qt = h_t * max(theta_i - te, 0.0) * hours / 1000.0
            qv = h_v * max(theta_i - te, 0.0) * hours / 1000.0
            gain_wh_m2 = zone["internalGainsWM2"] * hours if daily_gains is None else daily_gains * (hours / 24)
            qi = gain_wh_m2 * zone["areaM2"] / 1000.0
            qs = 0.0
            for e in z_elems:
                if e["gValue"] > 0:
                    qs += gh[m] * orient_factor(e["orientationDeg"], e["tiltDeg"]) * e["areaM2"] * e["gValue"] * max(0.0, min(1.0, e["fc"])) * hours / 1000.0
            loss = qt + qv
            gain = qi + qs
            gamma = 1e9 if loss <= 1e-9 else gain / loss
            eta = util_gain(gamma, a)
            q_h += max(loss - eta * gain, 0.0)
            loss_c = (h_t + h_v) * max(theta_c - te, 0.0) * hours / 1000.0
            qt_c = h_t * max(te - theta_c, 0.0) * hours / 1000.0
            qv_c = h_v * max(te - theta_c, 0.0) * hours / 1000.0
            gamma_c = 1e9 if loss_c <= 1e-9 else (qi + qs) / loss_c
            eta_c = util_loss(gamma_c, a)
            q_c += max((qi + qs) - eta_c * loss_c, 0.0) + qt_c + qv_c
        q_l = zone["lightingPowerWM2"] * zone["areaM2"] * LIGHT_HOURS.get(profile, 1700.0) * control / 1000.0
        out.append({"hT": h_t, "hV": h_v, "qH": q_h, "qC": q_c, "qL": q_l, "vol": zone["volumeM3"]})
    return out


def balance(doc: dict, climate: dict, *, elements=None, delta_u=None, heat_eff=None, carrier=None, pv_area=None) -> dict:
    elems = elements if elements is not None else doc["elements"]
    delta = doc["deltaUWbWM2k"] if delta_u is None else delta_u
    heat = doc["heating"]
    eff = heat_eff if heat_eff is not None else (
        heat["generationEfficiency"] * heat["distributionEfficiency"] * heat["storageEfficiency"] * heat["transferEfficiency"]
    )
    carrier = heat["energyCarrier"] if carrier is None else carrier
    pv_area = doc["renewables"]["pvAreaM2"] if pv_area is None else pv_area
    zones = zone_balances(doc, elems, delta, climate)
    h_t = sum(z["hT"] for z in zones)
    h_v = sum(z["hV"] for z in zones)
    q_h = sum(z["qH"] for z in zones)
    q_c = sum(z["qC"] for z in zones)
    q_l = sum(z["qL"] for z in zones)
    auto = {"A": 0.88, "B": 0.93, "C": 0.97, "D": 1.0}[doc["automationClass"]]
    occupants = sum(z["occupants"] for z in doc["zones"])
    dhw = doc["dhw"]
    q_w = occupants * dhw["specificDemandKwhPersonA"] + dhw["storageLossKwhA"] + dhw["distributionLossKwhA"]
    q_f_heat = q_h / max(eff, 0.05) * auto
    q_f_dhw = q_w / max(eff, 0.5) * auto
    cool = doc["cooling"]
    q_f_cool = (q_c / max(cooling_eer(cool), 0.5) * auto) if cooling_installed(cool) else 0.0
    q_f_light = q_l * auto
    v_net = sum(z["volumeM3"] for z in doc["zones"]) or 1e-9
    fan_h = sum(FAN_HOURS.get(z["usageProfile"], 5000.0) * z["volumeM3"] / v_net for z in doc["zones"])
    q_f_aux = doc["ventilation"]["fanPowerW"] * fan_h / 1000.0
    ren = doc["renewables"]
    gh = climate["gHWM2"]
    annual_g = sum(gh) / 12.0 * 8760.0 / 1000.0
    q_pv = pv_area * ren["pvEfficiency"] * annual_g + ren["solarThermalKwhA"]
    q_p = (
        q_f_heat * fp(carrier)
        + q_f_dhw * fp(dhw["energyCarrier"])
        + q_f_cool * fp(cooling_carrier(cool))
        + (q_f_light + q_f_aux) * fp("electricity")
        - q_pv * fp("electricity")
    )
    a_env = envelope_area(elems) or 1e-9
    return {
        "hT": h_t,
        "hV": h_v,
        "hTPrime": h_t / a_env,
        "qH": q_h,
        "qP": q_p,
    }


def within(a: float, b: float, tol: float = 0.005) -> bool:
    if abs(b) < 1e-9:
        return abs(a - b) < 1e-6
    return abs(a - b) / abs(b) <= tol


def compare_to_report(doc: dict, climate: dict, report: dict) -> dict:
    actual = balance(doc, climate)
    ref_elems = []
    for e in doc["elements"]:
        r = dict(e)
        r["uValueWM2k"] = reference_u(e)
        if e["kind"] == "Window":
            r["gValue"] = 0.60
            r["fc"] = 1.0
        ref_elems.append(r)
    reference = balance(doc, climate, elements=ref_elems, delta_u=0.05, heat_eff=0.95 * 0.95 * 0.98 * 0.95, carrier="natural_gas", pv_area=0.0)
    q_p_ref = reference["qP"]
    q_p_limit = doc["gegQpFactor"] * q_p_ref
    checks = {c["id"]: c for c in report.get("checks", [])}
    mismatches = []
    ht_c = checks.get("din18599.geg.ht-prime")
    if ht_c and "computed" in ht_c:
        if not within(actual["hTPrime"], ht_c["computed"]["value"]):
            mismatches.append(("hTPrime", actual["hTPrime"], ht_c["computed"]["value"]))
        if not within(reference["hTPrime"], ht_c["limit"]["value"]):
            mismatches.append(("hTPrimeLimit", reference["hTPrime"], ht_c["limit"]["value"]))
    qp_c = checks.get("din18599.geg.qp")
    if qp_c and "computed" in qp_c:
        if not within(actual["qP"], qp_c["computed"]["value"]):
            mismatches.append(("qP", actual["qP"], qp_c["computed"]["value"]))
        if "limit" in qp_c and not within(q_p_limit, qp_c["limit"]["value"]):
            mismatches.append(("qPLimit", q_p_limit, qp_c["limit"]["value"]))
    return {"ok": len(mismatches) == 0, "mismatches": mismatches, "actual": actual, "qPRef": q_p_ref, "qPLimit": q_p_limit}



def monthly_photovoltaic_yield_kwh(irradiation, peak, performance):
    """☀️ Equation 64 independently evaluated with arbitrary precision."""
    values = tuple(mpmath.mpf(str(value)) for value in (irradiation, peak, performance))
    if any(not mpmath.isfinite(value) or value < 0 for value in values):
        return None
    result = values[0] * values[1] * values[2] / mpmath.mpf("1")
    return float(result) if result <= mpmath.mpf("1.7976931348623157e308") else None


def main(argv: list[str]) -> int:
    if len(argv) == 1:
        assert abs(0.34 * 120.0 - 40.8) < 1e-9
        assert reference_u({"kind": "Wall", "adjacency": "Ground"}) == 0.35
        vectors = Path(__file__).parents[2] / "🧬️schema/🧪️tests/⚖️compliance/🧫️fixtures/☀️pv-yield.tsv"
        for row in vectors.read_text().splitlines()[1:]:
            name, irradiation, peak, performance, expected = row.split("\t")
            actual = monthly_photovoltaic_yield_kwh(irradiation, peak, performance)
            assert actual == (None if expected == "invalid" else float(expected)), name
        coefficients = {("mono", False): "0.135", ("mono", True): "0.182", ("poly", False): "0.125", ("poly", True): "0.166"}
        nameplate = vectors.with_name("☀️pv-peak.tsv")
        for row in nameplate.read_text().splitlines()[1:]:
            name, area, cell, year, expected = row.split("\t")
            area_m2 = mpmath.mpf(area)
            year = int(year)
            value = None
            if mpmath.isfinite(area_m2) and area_m2 > 0 and year > 0:
                value = area_m2 * mpmath.mpf(coefficients[cell, year >= 2017]) * mpmath.mpf("0.9")
            if expected == "invalid":
                assert value is None, name
            else:
                assert value is not None and mpmath.almosteq(value, mpmath.mpf(expected)), name
        print("oracle_self_checks_ok")
        return 0
    doc = json.loads(Path(argv[1]).read_text())
    report = json.loads(Path(argv[2]).read_text())
    result = compare_to_report(doc, doc["climate"], report)
    print(json.dumps(result))
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
