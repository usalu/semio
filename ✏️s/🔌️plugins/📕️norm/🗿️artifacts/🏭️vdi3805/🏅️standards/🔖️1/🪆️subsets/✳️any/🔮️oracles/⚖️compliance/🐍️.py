#!/usr/bin/env python3
"""Independent VDI 3805 Part 1 + Blatt 2/3/4/6 oracle.

`pass` says that the entries meet the values of this program. Most of these values have no read source, so the report leaves such a row open either way. The least kvs per size and the limits of the heat exponent stand in the registry of normative values; `--self-check` compares the tables here with them. `fails` says that the entries are wrong whatever the printed sheet allows: they contradict each other, or no physical quantity can take the value.
"""

from __future__ import annotations

import json
import sys
from decimal import Decimal
from pathlib import Path

VALVE_DN_SERIES = [10, 15, 20, 25, 32, 40, 50, 65, 80, 100, 125, 150, 200, 250, 300]
RADIATOR_N_MIN = 1.1
RADIATOR_N_MAX = 1.5


def valve_min_kvs_m3_h(dn: int) -> float:
    table = {
        10: 0.16,
        15: 0.25,
        20: 0.40,
        25: 0.63,
        32: 1.00,
        40: 1.60,
        50: 2.50,
        65: 4.00,
        80: 6.30,
        100: 10.0,
        125: 16.0,
        150: 25.0,
        200: 40.0,
        250: 63.0,
        300: 100.0,
    }
    return table.get(dn, 0.63)


def number(value: float) -> str:
    """The decimal text of a number in a native record: shortest round-trip digits, never an exponent, no trailing `.0` (the native writer prints `8`, not `8.0`)."""
    text = format(Decimal(repr(float(value))), "f")
    return text[:-2] if text.endswith(".0") else text


def native_210(attributes: dict) -> list[str]:
    """The mandatory `210` record fields that mirror the typed sheet attributes (Part 1, the attribute and record sync)."""
    kind = attributes.get("kind")
    if kind == "valveHeating":
        return ["210", "dn", str(attributes["dn"]), "kvs", number(attributes["kvsM3S"] * 3600.0), "pressure_class", attributes["pressureClass"], "connection_type", attributes["connectionType"], "authority_min", number(attributes["authorityMin"]), "authority_max", number(attributes["authorityMax"])]
    if kind == "radiator":
        return ["210", "standard_output_w", number(attributes["standardOutputW"]), "n", number(attributes["heatExponentN"]), "length_m", number(attributes["lengthM"]), "height_m", number(attributes["heightM"]), "depth_m", number(attributes["depthM"]), "connection_type", attributes["connectionType"]]
    if kind == "pumpHeating":
        fields = ["210", "dn_suction", str(attributes["dnSuction"]), "dn_discharge", str(attributes["dnDischarge"]), "nominal_flow_m3_s", number(attributes["nominalFlowM3S"]), "nominal_head_m", number(attributes["nominalHeadM"]), "motor_power_w", number(attributes["motorPowerW"]), "hydraulic_efficiency", number(attributes["hydraulicEfficiency"])]
        return fields + (["qh_curve_ref", attributes["qhCurveRef"]] if attributes.get("qhCurveRef") else [])
    if kind == "heatGenerator":
        return ["210", "nominal_heat_output_w", number(attributes["nominalHeatOutputW"]), "fuel_type", attributes["fuelType"], "flow_temp_max_c", number(attributes["flowTempMaxC"]), "return_temp_min_c", number(attributes["returnTempMinC"])]
    return ["210"] + [text for entry in attributes.get("entries", []) for text in (entry["key"], entry["value"])]


def synced_records(product: dict, configuration: dict | None = None) -> list[dict]:
    """The records of `product` with the `210` record rewritten from `configuration` (default: its own) attributes, appended when absent; the other records stay as they are."""
    attributes = (configuration or product["configuration"])["attributes"]
    fields = native_210(attributes)
    records = [dict(record) for record in product.get("records") or []]
    for record in records:
        if record.get("family") == "210":
            record["fields"] = fields
            return records
    return records + [{"family": "210", "fields": fields, "extensions": {"fields": {}}}]


def count_records(catalog: dict) -> int:
    return sum(len(p.get("records") or []) for p in catalog.get("products") or [])


def record_kv(product: dict) -> dict[str, str]:
    kv: dict[str, str] = {}
    for record in product.get("records") or []:
        family = str(record.get("family") or "")
        fields = list(record.get("fields") or [])
        if family == "210":
            it = iter(fields[1:])
            for k, v in zip(it, it):
                try:
                    float(k)
                except ValueError:
                    kv[str(k).lower()] = str(v)
        elif family == "100" and len(fields) > 2:
            kv.setdefault("product_group", str(fields[2]))
    return kv


def oracle_checks(doc: dict) -> list[dict]:
    checks = []
    catalog = doc["catalog"]
    file_ = catalog["file"]
    actual = count_records(catalog)
    record_count = file_.get("recordCount", file_.get("record_count"))
    structure_ok = (
        bool(file_.get("manufacturer"))
        and bool(file_.get("charset"))
        and bool(catalog.get("products"))
        and record_count == actual
    )
    checks.append({"id": "structure", "pass": structure_ok, "fails": record_count != actual, "actual": actual, "declared": record_count})

    for product in catalog.get("products") or []:
        attrs = (product.get("configuration") or {}).get("attributes") or {}
        kind = attrs.get("kind")
        article = product.get("id") or product.get("identity", {}).get("articleNumber") or product.get("identity", {}).get("article_number")
        sheet = int(product.get("sheet") or 0)
        kv = record_kv(product)

        if sheet == 2 or kind == "valveHeating":
            dn = int(attrs.get("dn") or kv.get("dn") or 0)
            kvs_m3_s = float(attrs.get("kvsM3S", attrs.get("kvs_m3_s", 0.0)) or 0.0)
            if kvs_m3_s == 0.0 and "kvs" in kv:
                kvs_m3_s = float(kv["kvs"]) / 3600.0
            kvs_h = kvs_m3_s * 3600.0
            min_kvs = valve_min_kvs_m3_h(dn if dn in VALVE_DN_SERIES else 50)
            checks.append({"id": f"dn:{article}", "pass": dn in VALVE_DN_SERIES, "fails": False, "dn": dn})
            checks.append({"id": f"kvs:{article}", "pass": kvs_h + 1e-12 >= min_kvs, "fails": kvs_h < 0, "kvs_m3_h": kvs_h, "min": min_kvs})
            pc = attrs.get("pressureClass") or attrs.get("pressure_class") or kv.get("pressure_class") or ""
            checks.append({"id": f"pn:{article}", "pass": bool(pc), "fails": False, "pressureClass": pc})
            amin = float(attrs.get("authorityMin", attrs.get("authority_min", kv.get("authority_min", 0))) or 0)
            amax = float(attrs.get("authorityMax", attrs.get("authority_max", kv.get("authority_max", 0))) or 0)
            checks.append({"id": f"authority:{article}", "pass": amin < amax and 0 <= amin and amax <= 1, "fails": not (amin < amax and 0 <= amin and amax <= 1)})

        if sheet == 6 or kind == "radiator":
            phi = float(attrs.get("standardOutputW", attrs.get("standard_output_w", kv.get("standard_output_w", 0))) or 0)
            n = float(attrs.get("heatExponentN", attrs.get("heat_exponent_n", kv.get("n", 0))) or 0)
            checks.append({"id": f"phi:{article}", "pass": phi >= 1.0, "fails": phi < 0, "phi": phi})
            checks.append({"id": f"n:{article}", "pass": RADIATOR_N_MIN <= n <= RADIATOR_N_MAX, "fails": n < 0, "n": n})

        if sheet == 4 or kind == "pumpHeating":
            q = float(attrs.get("nominalFlowM3S", attrs.get("nominal_flow_m3_s", kv.get("nominal_flow_m3_s", 0))) or 0)
            eta = float(attrs.get("hydraulicEfficiency", attrs.get("hydraulic_efficiency", kv.get("hydraulic_efficiency", 0))) or 0)
            checks.append({"id": f"q:{article}", "pass": q >= 1e-6, "fails": q < 0, "q": q})
            checks.append({"id": f"eta:{article}", "pass": 0.0 < eta <= 1.0, "fails": not 0.0 < eta <= 1.0, "eta": eta})

        if sheet == 3 or kind == "heatGenerator":
            qn = float(attrs.get("nominalHeatOutputW", attrs.get("nominal_heat_output_w", kv.get("nominal_heat_output_w", 0))) or 0)
            fuel = attrs.get("fuelType") or attrs.get("fuel_type") or kv.get("fuel_type") or ""
            checks.append({"id": f"qn:{article}", "pass": qn >= 1.0, "fails": qn < 0, "qn": qn})
            checks.append({"id": f"fuel:{article}", "pass": bool(fuel), "fails": False, "fuel": fuel})

        geom = (product.get("configuration") or {}).get("geometryRef") or (product.get("configuration") or {}).get("geometry_ref")
        if geom:
            checks.append({"id": f"geom:{article}", "pass": geom in (doc.get("geometry") or {}), "fails": geom not in (doc.get("geometry") or {}), "ref": geom})
    return checks


def compare_report(oracle: list[dict], report: dict | None) -> list[dict]:
    if not report:
        return [{"id": c["id"], "oracle_fails": c["fails"], "rust_fails": None} for c in oracle]
    rust = {c["id"]: c for c in report.get("checks") or []}
    out = []
    for c in oracle:
        rid = None
        for key in (c["id"], c["id"].replace(":", ".")):
            for rk, rv in rust.items():
                if key.split(":")[0] in rk or key.replace(":", ".") in rk:
                    rid = rk
                    break
            if rid:
                break
        rust_fails = None
        if rid:
            status = rust[rid].get("status") or rust[rid].get("Status")
            rust_fails = str(status).lower() == "fail"
        out.append({"id": c["id"], "oracle_fails": c["fails"], "rust_fails": rust_fails, **{k: v for k, v in c.items() if k not in {"id", "fails"}}})
    return out


def self_check() -> None:
    """📇️ The tables of this oracle beside the registry rows the program reads."""
    registry = next(path for parent in Path(__file__).resolve().parents if (path := parent / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json").is_file())
    rows = {entry["id"]: entry for entry in json.loads(registry.read_text(encoding="utf8"))["entries"]}
    own = {f"ndp.vdi3805-2.kvs-min.dn{dn}": valve_min_kvs_m3_h(dn) for dn in VALVE_DN_SERIES} | {"ndp.vdi3805-6.heat-exponent-min": RADIATOR_N_MIN, "ndp.vdi3805-6.heat-exponent-max": RADIATOR_N_MAX}
    for name, value in own.items():
        assert rows[name]["recommended"] == rows[name]["naDe"] == value, name


def main() -> int:
    if sys.argv[1:] == ["--self-check"]:
        self_check()
        return 0
    if len(sys.argv) == 3 and sys.argv[1] == "--synced-records":
        request = json.loads(Path(sys.argv[2]).read_text())
        print(json.dumps(synced_records(request["product"], request.get("configuration")), ensure_ascii=False))
        return 0
    if len(sys.argv) < 2:
        print("usage: 🐍️.py <snapshot.json> [report.json]", file=sys.stderr)
        return 2
    doc = json.loads(Path(sys.argv[1]).read_text())
    checks = oracle_checks(doc)
    report = json.loads(Path(sys.argv[2]).read_text()) if len(sys.argv) > 2 else None
    payload = {"checks": checks, "compare": compare_report(checks, report)}
    print(json.dumps(payload, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
