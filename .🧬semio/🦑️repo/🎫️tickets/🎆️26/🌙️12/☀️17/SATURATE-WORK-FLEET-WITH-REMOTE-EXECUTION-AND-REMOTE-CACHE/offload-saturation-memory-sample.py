"""📈️ Reads each named worker's published grants, warden memory record, host record and build-agent log tail from the fleet store, one JSON line per worker and sample. Starts nothing on any machine.

Usage: python3 -I offload-saturation-memory-sample.py <out.jsonl> <seconds-between> <samples> <origin>..."""
import json
import sys
import time

STORE = "/Users/Shared/semio-store/v1/origins"
out, every, samples, origins = sys.argv[1], float(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]


def read(origin, name):
    try:
        with open(f"{STORE}/{origin}/{name}", encoding="utf-8", errors="replace") as handle:
            return json.load(handle)
    except (OSError, ValueError):
        return None


for index in range(samples):
    with open(out, "a", encoding="utf-8") as handle:
        for origin in origins:
            row = {"atMs": int(time.time() * 1000), "origin": origin}
            for name in ("grants", "memory", "host", "serving"):
                row[name] = read(origin, name + ".json")
            sidecars = read(origin, "sidecars.json") or {}
            row["agent"] = next((role.get("tail") for role in sidecars.get("roles", []) if role.get("name") == "build-agent"), None)
            handle.write(json.dumps(row, ensure_ascii=False) + "\n")
    time.sleep(every)
