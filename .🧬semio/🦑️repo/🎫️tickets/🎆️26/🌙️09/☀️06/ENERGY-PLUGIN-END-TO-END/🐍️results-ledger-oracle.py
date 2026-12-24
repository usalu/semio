"""Recomputes the ledger fixture's expected figures with SQLite, independently of the Rust ledger."""
import datetime
import json
import sqlite3
import sys

path = sys.argv[1]
law = json.load(open(path, encoding="utf-8"))
start = datetime.datetime(*law["start"])
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE zone(hour INT, zone INT, heating REAL, cooling REAL, air REAL, mult REAL, unmet INT)")
db.execute("CREATE TABLE meter(hour INT, month INT, carrier TEXT, use TEXT, watts REAL)")
line = lambda rule, hour: rule["base"] + rule["step"] * hour
for hour in range(law["hours"]):
    month = (start + datetime.timedelta(hours=hour)).month
    book = lambda carrier, use, watts: db.execute("INSERT INTO meter VALUES(?,?,?,?,?)", (hour, month, carrier, use, watts))
    for index, zone in enumerate(law["zones"]):
        heating, cooling, mult = line(zone["heatingW"], hour), line(zone["coolingW"], hour), zone["multiplier"]
        db.execute("INSERT INTO zone VALUES(?,?,?,?,?,?,?)", (hour, index, heating, cooling, line(zone["airC"], hour), mult, hour >= zone["unmetHeatingFrom"]))
        consumed = heating * zone["equipmentHeatShare"]
        if zone["ideal"]:
            book("idealHeating", "heating", (heating - consumed) * mult)
            book("idealCooling", "cooling", cooling * mult)
        book("electricity", "heating", consumed * mult)
        for key, use in (("lightingW", "interiorLighting"), ("equipmentW", "interiorEquipment"), ("fanW", "fans")):
            book("electricity", use, line(zone[key], hour) * mult)

one = lambda sql, *args: db.execute(sql, args).fetchone()


def peak(sql, *args):
    watts, hour = db.execute(f"SELECT w, hour FROM ({sql}) ORDER BY w DESC, hour ASC LIMIT 1", args).fetchone()
    return {"watts": watts, "hour": hour}


def months(sql, *args):
    values = [0.0] * 12
    for month, kwh in db.execute(sql, args):
        values[month - 1] = kwh
    return values


meters = [
    {"carrier": carrier, "use": use, "monthlyKwh": months("SELECT month, SUM(watts)/1000 FROM meter WHERE carrier=? AND use=? GROUP BY month", carrier, use)}
    for carrier, use in db.execute("SELECT DISTINCT carrier, use FROM meter WHERE watts<>0 ORDER BY carrier, use")
]
area = sum(z["floorAreaM2"] * z["multiplier"] for z in law["zones"])
total = lambda where: one(f"SELECT COALESCE(SUM(watts),0)/1000 FROM meter WHERE {where}")[0]
purchased, ideal = total("carrier='electricity'"), total("carrier LIKE 'ideal%'")
source = total("carrier='electricity'") * 3.0 + total("carrier='idealHeating'") * 1.2 + total("carrier='idealCooling'") * 1.1
zones = []
for index, _ in enumerate(law["zones"]):
    heat_kwh, low, high, unmet = one("SELECT SUM(heating)/1000, MIN(air), MAX(air), SUM(unmet) FROM zone WHERE zone=?", index)
    zones.append({
        "heatingKwh": heat_kwh, "minimumC": low, "maximumC": high, "unmetHeatingHours": unmet,
        "heatingPeak": peak("SELECT hour, heating w FROM zone WHERE zone=?", index),
        "dailyAirC": [row[0] for row in db.execute("SELECT AVG(air) FROM zone WHERE zone=? GROUP BY hour/24 ORDER BY hour/24", (index,))],
    })
law["expected"] = {
    "floorAreaM2": area, "consumedKwh": purchased, "idealLoadKwh": ideal, "siteKwh": purchased + ideal, "sourceKwh": source, "euiKwhM2": (purchased + ideal) / area, "meters": meters, "zones": zones,
    "heatingLoadPeak": peak("SELECT hour, SUM(heating*mult) w FROM zone GROUP BY hour"),
    "coolingLoadPeak": peak("SELECT hour, SUM(cooling*mult) w FROM zone GROUP BY hour"),
    "electricityPeak": peak("SELECT hour, SUM(watts) w FROM meter WHERE carrier='electricity' GROUP BY hour"),
}
json.dump(law, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
