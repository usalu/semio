"""🔮️ Independent stdlib oracle for the sizing and setpoint-hour fixtures. Run: python3 -I <this file>."""
import json
import math
import sqlite3
import struct
from pathlib import Path

ENGINE = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine"
LEDGER = ENGINE / "🧾️results/📒️ledger"
CP_DRY_AIR_SOURCE = ENGINE / "⚖️units/🦀️.rs"


def save(module, value):
    (module / "🧪️tests/🧫️fixtures/🔣️.json").write_text(json.dumps(value, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


def condition(day):
    name = day["name"].encode()
    (kind, value), = day["humidity"].items()
    return (struct.pack("<H", len(name)) + name + struct.pack("<BBddBddB", day["month"], day["day"], day["dryBulbMaxC"], day["dailyRangeK"],
            ["Wetbulb", "Dewpoint", "Relative"].index(kind), value, day["windSpeedMS"], day["solarModel"]))


def encode(basis):
    if basis is None:
        return "00"
    return (b"\x01" + condition(basis["heating"]) + condition(basis["cooling"]) + struct.pack("<ddB", basis["sizingFactor"], basis["safetyFactor"], basis["defaultConditions"])).hex()


def day(name, month, date, dry, daily, humidity, wind, solar):
    return {"name": name, "month": month, "day": date, "dryBulbMaxC": dry, "dailyRangeK": daily, "humidity": humidity, "windSpeedMS": wind, "solarModel": solar}


default = {"heating": day("Winter Design", 1, 21, -10.0, 6.0, {"Relative": 0.8}, 3.0, False), "cooling": day("Summer Design", 7, 21, 35.0, 10.0, {"Wetbulb": 24.0}, 2.0, True),
           "sizingFactor": 1.0, "safetyFactor": 1.15, "defaultConditions": True}
authored = {"heating": day("Zürich Winter " * 6, 2, 1, -12.5, 0.0, {"Dewpoint": -15.0}, 4.5, False), "cooling": default["cooling"], "sizingFactor": 1.25, "safetyFactor": 1.0, "defaultConditions": False}
zones = [[1234.5, 0.02, 987.25, 0.04], [0.0, 0.0, 0.0, 0.0]]
save(LEDGER / "📐️sizing-basis", {"bases": [{"basis": basis, "hex": encode(basis)} for basis in (default, authored, None)], "zones": [{"values": values, "hex": struct.pack("<4d", *values).hex()} for values in zones]})


def counted(case):
    database = sqlite3.connect(":memory:")
    database.execute("create table hour(air real)")
    database.executemany("insert into hour values(?)", [(case["airC"]["base"] + case["airC"]["step"] * h,) for h in range(case["hours"])])
    below, above = database.execute("select coalesce(sum(air < ? - 0.2), 0), coalesce(sum(air > ? + 0.2), 0) from hour", (case["heatingSetpointC"], case["coolingSetpointC"])).fetchone()
    return {**case, "belowHeatingSetpointHours": below, "aboveCoolingSetpointHours": above}


def series(name, base, step, heating, cooling):
    return {"name": name, "hours": 48, "airC": {"base": base, "step": step}, "heatingSetpointC": heating, "coolingSetpointC": cooling}


ledger_zones = json.loads((LEDGER / "🧪️tests/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))["zones"]
cases = [series(zone["name"], zone["airC"]["base"], zone["airC"]["step"], 20, 26) for zone in ledger_zones]
cases += [series("no thermostat", 0, 1, None, None), series("heating only", 15, 0.5, 20, None), series("inside the tolerance below", 19.9, 0, 20, 26), series("inside the tolerance above", 26.1, 0, 20, 26)]
save(LEDGER / "🎯️setpoint-band", {"series": [counted(case) for case in cases]})


def area(face):
    total = [0.0, 0.0, 0.0]
    for index in range(1, len(face) - 1):
        u = [face[index][k] - face[0][k] for k in range(3)]
        v = [face[index + 1][k] - face[0][k] for k in range(3)]
        for k in range(3):
            total[k] += u[(k + 1) % 3] * v[(k + 2) % 3] - u[(k + 2) % 3] * v[(k + 1) % 3]
    return 0.5 * math.sqrt(sum(part * part for part in total))


cp_line = next(line for line in CP_DRY_AIR_SOURCE.read_text(encoding="utf-8").splitlines() if "const CP_DRY_AIR:" in line)
cp = float(cp_line.split("=")[1].strip().rstrip(";").replace("_", ""))
factor = default["sizingFactor"] * default["safetyFactor"]
heating_delta = 20.0 - default["heating"]["dryBulbMaxC"]
cooling_delta = default["cooling"]["dryBulbMaxC"] - 24.0


def estimate(volume, surfaces):
    floor = max(sum(area(face) for face in surfaces), 1.0)
    return {"volumeM3": volume, "surfaces": surfaces,
            "heating": {"loadW": 0.3 * floor * heating_delta * factor, "flowM3S": volume * 0.01 / 3600.0},
            "cooling": {"loadW": 0.3 * floor * cooling_delta * factor + volume * 0.5 * cp * 1.2 * cooling_delta / 3600.0, "flowM3S": volume * 0.02 / 3600.0}}


wall = [[0, 0, 0], [10, 0, 0], [10, 0, 3], [0, 0, 3]]
slope = [[0, 0, 3], [10, 0, 3], [10, 4, 6], [0, 4, 6]]
save(ENGINE / "📏️sizing/🪧️basis", {"basis": {"heatingDryBulbMaxC": -10.0, "coolingDryBulbMaxC": 35.0, "safetyFactor": 1.15},
     "zones": [estimate(106.0, [wall]), estimate(240.0, [wall, slope]), estimate(30.0, [])]})
print([(c["name"], c["belowHeatingSetpointHours"], c["aboveCoolingSetpointHours"]) for c in map(counted, cases)], cp)
