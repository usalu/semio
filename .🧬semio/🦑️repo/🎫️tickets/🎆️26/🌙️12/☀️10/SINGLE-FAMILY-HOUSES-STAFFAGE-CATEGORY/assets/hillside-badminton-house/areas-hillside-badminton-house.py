"""📐️ Writes `areas.json` next to this file from the product's measurement of the thermal regions: `bun measure-hillside-badminton-house.ts 50 thermal-coverage | python3 areas-hillside-badminton-house.py` keeps every region of the file and sets it to the measured outer area, rounded to 0.1 m²; run the author script afterwards."""
import json, os, sys

FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "areas.json")
measured = {}
for line in sys.stdin:
    if not line.startswith("{"): continue
    m = json.loads(line)
    if m["name"].startswith("info:outerAreaM2:"): measured[m["name"].split(":")[2]] = round(m["value"], 1)
areas = {region: measured[region] for region in json.load(open(FILE))}
json.dump(areas, open(FILE, "w"), separators=(",", ":"))
print(json.dumps(areas))
