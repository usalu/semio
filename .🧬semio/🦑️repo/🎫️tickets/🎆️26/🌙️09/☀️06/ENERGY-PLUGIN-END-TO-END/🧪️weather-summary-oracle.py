import csv, json, sys
src = sys.argv[1]
rows = list(csv.reader(open(src, encoding="utf-8", errors="strict")))
loc = rows[0]
data = [r for r in rows[8:] if r]
t = [float(r[6]) for r in data]
months = [[float(r[6]) for r in data if int(r[1]) == m] for m in range(1, 13)]
out = {
    "source": "denver-tmy",
    "location": loc[1], "latitudeDeg": float(loc[6]), "longitudeDeg": float(loc[7]), "timeZoneHours": float(loc[8]), "elevationM": float(loc[9]),
    "hours": len(data),
    "firstMonthDay": [int(data[0][1]), int(data[0][2])], "lastMonthDay": [int(data[-1][1]), int(data[-1][2])],
    "meanDryBulbC": sum(t) / len(t), "minimumDryBulbC": min(t), "maximumDryBulbC": max(t),
    "monthlyMeanDryBulbC": [sum(m) / len(m) for m in months],
    "directNormalKwhM2": sum(float(r[14]) for r in data) / 1000, "diffuseHorizontalKwhM2": sum(float(r[15]) for r in data) / 1000,
}
print(json.dumps(out, indent=2))
