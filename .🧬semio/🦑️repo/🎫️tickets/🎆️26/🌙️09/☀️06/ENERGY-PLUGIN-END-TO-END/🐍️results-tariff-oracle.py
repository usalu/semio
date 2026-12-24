"""Recomputes the tariff fixture's bill with SQLite, independently of `UtilityTariff::bill`."""
import json
import sqlite3
import sys

path = sys.argv[1]
law = json.load(open(path, encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE h(month INT, hour INT, kwh REAL, period INT)")
for row in law["hours"]:
    month, hour, kwh = row
    period = None
    for index, p in enumerate(law["tariff"]["periods"]):
        start, end = p["startHour"], p["endHour"]
        inside = start == end or (start <= hour < end if start < end else hour >= start or hour < end)
        if inside and (not p["months"] or month in p["months"]):
            period = index
            break
    db.execute("INSERT INTO h VALUES(?,?,?,?)", (month, hour, kwh, period))
tariff = law["tariff"]
energy = sum(db.execute("SELECT COALESCE(SUM(kwh),0) FROM h WHERE period=?", (i,)).fetchone()[0] * p["energyRatePerKwh"] for i, p in enumerate(tariff["periods"]))
months = [m for (m,) in db.execute("SELECT month FROM h GROUP BY month ORDER BY MIN(rowid)")]
demand = 0.0
for index, p in enumerate(tariff["periods"]):
    seen = 0.0
    for month in months:
        peak = db.execute("SELECT COALESCE(MAX(kwh),0) FROM h WHERE period=? AND month=?", (index, month)).fetchone()[0]
        demand += p["demandRatePerKw"] * max(peak, seen * tariff["ratchetPercent"] / 100)
        seen = max(seen, peak)
law["expected"] = {"energy": energy, "demand": demand, "fixed": tariff["fixedMonthlyCharge"] * len(months)}
json.dump(law, open(path, "w", encoding="utf-8"), indent=1)
