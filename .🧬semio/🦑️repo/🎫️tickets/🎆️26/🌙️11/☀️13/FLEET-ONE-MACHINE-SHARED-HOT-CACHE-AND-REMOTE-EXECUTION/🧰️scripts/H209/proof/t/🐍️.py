import json,sys
for case in json.load(open(sys.argv[1]))["cases"]:
    rows=sorted(case["rows"],key=lambda r:(r["accessed"],r["key"]))
    aged=[r["key"] for r in rows if case["nowMs"]-r["accessed"]>case["maximumAgeMilliseconds"]]
    rest=[r["key"] for r in rows if r["key"] not in aged]
    print(json.dumps({"name":case["name"],"aged":aged,"surplus":rest[:max(0,len(rest)-case["maximumKeys"])]},ensure_ascii=False))
