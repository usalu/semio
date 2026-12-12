import json, pathlib, re
here = pathlib.Path(__file__).parent
out = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json")
rows = []
for cid in ["wood", "metal", "concrete", "robotic"]:
    body = (here / "catalog-bodies" / f"{cid}.rs.txt").read_text()
    parts = re.split(r'^        machine\("(\w+)"', body, flags=re.M)
    ids = parts[1::2]
    counts = [len(re.findall(r'capability\(\s*"', chunk)) for chunk in parts[2::2]]
    rows.append({"catalogId": cid, "machineIds": ids, "capabilityCounts": counts})
out.write_text("[\n" + ",\n".join("  " + json.dumps(row, ensure_ascii=False, separators=(",", ":")) for row in rows) + "\n]\n")
for row in rows: print(row["catalogId"], len(row["machineIds"]), sum(row["capabilityCounts"]))
