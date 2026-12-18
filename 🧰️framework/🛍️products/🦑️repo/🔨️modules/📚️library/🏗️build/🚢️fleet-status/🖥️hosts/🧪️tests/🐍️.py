#!/usr/bin/env python3
"""🐍️ Independent oracle of the fleet hosts view. It shares no code with `../🟦️.ts`: it reads only the schema (policy, watt model, texts) and the cases, re-derives the power estimate, the thermal state, the probe parsers, the free or busy decision and the totals with the standard library, and validates records and reports with the third-party `jsonschema` package.

usage: 🐍️.py            run the oracle against the cases
"""
import json
import math
import re
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
cases = json.loads((here / "🧫️cases.json").read_text(encoding="utf-8"))
policy = schema["definitions"]["Policy"]["const"]
models = schema["definitions"]["PowerModels"]["const"]


def validator(name):
    return Draft7Validator({"$ref": "#/definitions/" + name, "definitions": schema["definitions"]})


def rounded(value, digits):
    factor = 10 ** digits
    return math.floor(value * factor + 0.5) / factor


def estimate(platform, chip, cpu, gpu):
    if cpu is None:
        return {"watts": None, "kind": "unavailable", "basis": "none"}
    if platform == "darwin":
        row = next((m for m in models["chips"] if chip is not None and chip.startswith(m["chip"])), models["default"])
    else:
        row = models["generic"][platform]
    share = lambda v: min(100, max(0, v or 0)) / 100
    return {"watts": rounded(row["idleWatts"] + row["cpuWatts"] * share(cpu) + row["gpuWatts"] * share(gpu), 1), "kind": "estimated", "basis": "model", "model": row["id"]}


def thermal(celsius, limit):
    levels = []
    if celsius is not None:
        c = policy["thermal"]["celsius"]
        levels.append(3 if celsius >= c["critical"] else 2 if celsius >= c["serious"] else 1 if celsius >= c["fair"] else 0)
    if limit is not None:
        s = policy["thermal"]["speedLimitPercent"]
        levels.append(3 if limit < s["critical"] else 2 if limit < s["serious"] else 1 if limit < s["fair"] else 0)
    return "unknown" if not levels else ["nominal", "fair", "serious", "critical"][max(levels)]


def parse(kind, text):
    if kind == "darwinModel":
        lines = [line.strip() for line in text.split("\n")]
        get = lambda i: lines[i] if i < len(lines) and lines[i] else None
        cores = get(2)
        return {"id": get(0), "chip": get(1), "physicalCores": int(cores) if cores and cores.isdigit() else None}
    if kind == "pmsetThermal":
        found = re.search(r"CPU_Speed_Limit\s*=\s*(\d+)", text)
        return int(found.group(1)) if found else None
    if kind == "ioregTelemetry":
        for name in ("SystemPowerIn", "SystemLoad"):
            found = re.search('"%s"=(\\d+)' % name, text)
            if found and int(found.group(1)) > 0:
                return rounded(int(found.group(1)) / 1000, 1)
        return None
    if kind == "ioregGpu":
        values = [int(v) for v in re.findall(r'"Device Utilization %"=(\d+)', text)]
        return min(100, max(values)) if values else None
    if kind == "typeperf":
        for line in text.splitlines():
            line = line.strip()
            if re.match(r'^"[^"]*","', line) and not line.startswith('"(PDH-CSV'):
                out = []
                for cell in line.split('","')[1:]:
                    try:
                        out.append(float(cell.replace('"', "")))
                    except ValueError:
                        pass
                return [int(v) if v == int(v) else v for v in out]
        return []
    raise ValueError(kind)


def busy(previous, current):
    if previous is None or current is None or current["total"] <= previous["total"]:
        return None
    return rounded(min(1, max(0, (current["busy"] - previous["busy"]) / (current["total"] - previous["total"]))) * 100, 1)


def rapl(previous, current, rng):
    if previous is None or current["atMs"] <= previous["atMs"]:
        return None
    delta = current["microjoules"] - previous["microjoules"] if current["microjoules"] >= previous["microjoules"] else current["microjoules"] + rng - previous["microjoules"]
    return rounded(delta / 1e6 / ((current["atMs"] - previous["atMs"]) / 1000), 1)


def worker(origin, facts):
    record = facts["records"].get(origin)
    mirror = facts["mirrors"].get(origin)
    machine = facts["machines"].get(origin)
    rows = facts["workers"].get(origin, [])
    free = policy["free"]
    if machine is None and not rows:
        execution = None
    else:
        execution = {
            "state": machine["state"] if machine else ("busy" if any(r["running"] > 0 for r in rows) else "idle"),
            "running": sum(r["running"] for r in rows),
            "concurrency": sum(r["concurrency"] for r in rows) if rows else None,
            "queued": machine["queued"] if machine else 0,
            "headroom": any(r["headroom"] and not r["draining"] for r in rows) if rows else (machine["headroom"] if machine else False),
        }
    at = record["atMs"] if record else (mirror["atMs"] if mirror else None)
    age = None if at is None else max(0, (facts["atMs"] - at) // 1000)
    cores = record["cpu"]["cores"] if record else (machine["cores"] if machine else None)
    if record and record["cpu"]["load"] is not None:
        load = record["cpu"]["load"][0]
    else:
        load = machine["load"] if machine else None
    cpu = record["cpu"]["busyPercent"] if record else None
    if record:
        memory = {"totalMegabytes": record["memory"]["totalMegabytes"], "availableMegabytes": record["memory"]["availableMegabytes"], "pressure": record["memory"]["pressure"]}
    else:
        memory = {
            "totalMegabytes": mirror["totalMegabytes"] if mirror else None,
            "availableMegabytes": mirror["availableMegabytes"] if mirror else (machine["availableMegabytes"] if machine else None),
            "pressure": mirror["pressure"] if mirror else (machine["pressure"] if machine else None),
        }
    state_of_heat = record["thermal"]["state"] if record else "unknown"
    disk = record["disk"]["freeBytes"] if record and record["disk"] else None
    reasons = []
    if cpu is not None and cpu >= free["cpuBusyBelowPercent"]:
        reasons.append("cpu")
    if load is not None and cores is not None and load / cores >= free["loadPerCoreBelow"]:
        reasons.append("load")
    if memory["availableMegabytes"] is not None and memory["availableMegabytes"] < free["availableMegabytesAtLeast"]:
        reasons.append("memory")
    if memory["pressure"] is not None and memory["pressure"] not in free["pressures"]:
        reasons.append("pressure")
    if state_of_heat not in free["thermals"]:
        reasons.append("thermal")
    if disk is not None and disk < free["diskFreeBytesAtLeast"]:
        reasons.append("disk")
    if execution and execution["concurrency"] is not None:
        if execution["running"] >= execution["concurrency"]:
            reasons.append("remote-execution")
        elif not execution["headroom"]:
            reasons.append("headroom")
    if age is None:
        state = "unknown"
    elif age > policy["freshness"]["offlineSeconds"]:
        state = "offline"
    elif age > policy["freshness"]["liveSeconds"]:
        state = "stale"
    else:
        state = "free" if not reasons else "busy"
    return {
        "origin": origin,
        "state": state,
        "reasons": reasons if state in ("free", "busy") else [],
        "source": "host" if record else ("fallback" if at is not None else "none"),
        "ageSeconds": age,
        "cores": cores,
        "cpuBusyPercent": cpu,
        "load": None if load is None else rounded(load, 2),
        "memory": memory,
        "diskFreeBytes": disk,
        "power": record["power"] if record else {"watts": None, "kind": "unavailable", "basis": "none"},
        "execution": execution,
    }


def natural(origin):
    head, digits = re.match(r"^(.*?)(\d*)$", origin).groups()
    return (head, int(digits) if digits else -1)


def report(facts):
    rows = [worker(o, facts) for o in sorted(set(facts["origins"]), key=natural)]
    live = [r for r in rows if r["state"] in ("free", "busy")]
    used = sum(0 if r["cores"] is None else (r["cores"] * r["cpuBusyPercent"] / 100 if r["cpuBusyPercent"] is not None else min(r["cores"], r["load"] or 0)) for r in live)
    cores = sum(r["cores"] or 0 for r in live)
    total = sum(r["memory"]["totalMegabytes"] or 0 for r in live)
    available = sum(r["memory"]["availableMegabytes"] or 0 for r in live)
    watts = lambda kind: rounded(sum(r["power"]["watts"] or 0 for r in live if r["power"]["kind"] == kind), 1)
    executing = [r for r in rows if r["execution"] and r["execution"]["concurrency"] is not None]
    count = lambda s: sum(1 for r in rows if r["state"] == s)
    return {
        "workers": rows,
        "totals": {
            "workers": {"total": len(rows), "free": count("free"), "busy": count("busy"), "stale": count("stale"), "offline": count("offline"), "unknown": count("unknown")},
            "cores": {"total": cores, "used": rounded(used, 1), "free": rounded(cores - used, 1), "reporting": len(live)},
            "memory": {"totalMegabytes": total, "availableMegabytes": available, "usedMegabytes": max(0, total - available)},
            "power": {"measuredWatts": watts("measured"), "estimatedWatts": watts("estimated"), "totalWatts": rounded(watts("measured") + watts("estimated"), 1), "unavailable": sum(1 for r in live if r["power"]["kind"] == "unavailable"), "outletWatts": facts["outletWatts"]},
            "execution": {"workers": len(executing), "running": sum(r["execution"]["running"] for r in executing), "concurrency": sum(r["execution"]["concurrency"] for r in executing), "queued": sum(r["execution"]["queued"] for r in executing)},
        },
    }


def subset(expected, actual):
    if isinstance(expected, dict):
        return all(k in actual and subset(v, actual[k]) for k, v in expected.items())
    if isinstance(expected, list):
        return len(expected) == len(actual) and all(subset(a, b) for a, b in zip(expected, actual))
    return expected == actual


class HostsOracleTest(unittest.TestCase):
    def test_schema(self):
        Draft7Validator.check_schema({"definitions": schema["definitions"]})

    def test_power(self):
        for c in cases["power"]:
            with self.subTest(c["name"]):
                self.assertEqual(estimate(c["platform"], c["chip"], c["cpu"], c["gpu"]), c["expected"])

    def test_thermal(self):
        for c in cases["thermal"]:
            with self.subTest(c["name"]):
                self.assertEqual(thermal(c["celsius"], c["limit"]), c["expected"])

    def test_parsers(self):
        for c in cases["parse"]:
            with self.subTest(c["name"]):
                self.assertEqual(parse(c["kind"], c["text"]), c["expected"])

    def test_counters(self):
        for c in cases["counters"]:
            with self.subTest(c["name"]):
                got = busy(c["previous"], c["current"]) if c["kind"] == "busy" else rapl(c["previous"], c["current"], c["range"])
                self.assertEqual(got, c["expected"])

    def test_report(self):
        valid = validator("Record")
        for origin, record in cases["report"]["facts"]["records"].items():
            if record is not None:
                self.assertEqual([e.message for e in valid.iter_errors(record)], [], origin)
        got = report(cases["report"]["facts"])
        self.assertTrue(subset(cases["report"]["expected"], got), json.dumps(got, indent=1, ensure_ascii=False))

    def test_report_schema(self):
        full = dict(cases["report"]["document"])
        self.assertEqual([e.message for e in validator("Report").iter_errors(full)], [])

    def test_invalid_records(self):
        valid = validator("Record")
        base = cases["report"]["facts"]["records"]["g1-m01"]
        for c in cases["invalid"]:
            with self.subTest(c["name"]):
                record = json.loads(json.dumps(base))
                target = record
                for key in c["path"][:-1]:
                    target = target[key]
                if c.get("delete"):
                    del target[c["path"][-1]]
                else:
                    target[c["path"][-1]] = c["value"]
                self.assertNotEqual([e.message for e in valid.iter_errors(record)], [])

    def test_texts(self):
        for key, row in schema["definitions"]["Messages"]["const"].items():
            with self.subTest(key):
                self.assertEqual(sorted(row), ["de", "en"])
                self.assertEqual(sorted(re.findall(r"\{([A-Za-z]+)\}", row["en"])), sorted(re.findall(r"\{([A-Za-z]+)\}", row["de"])))


if __name__ == "__main__":
    unittest.main()
