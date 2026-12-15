import json, re, sys
path = sys.argv[1]
rows = json.load(open(path))["grantNeed"]
bad = 0
for row in rows:
    name = re.split(r"[\\/]", row["command"][0])[-1]
    got = "grant" if name in ("repo", "repo.exe") and not row["environment"].get("SEMIO_HOST_CAPACITY_GRANT") else "none"
    if got != row["expect"]:
        bad += 1
        print("MISMATCH", row["name"], got)
print("rows", len(rows), "mismatches", bad)
sys.exit(1 if bad else 0)
