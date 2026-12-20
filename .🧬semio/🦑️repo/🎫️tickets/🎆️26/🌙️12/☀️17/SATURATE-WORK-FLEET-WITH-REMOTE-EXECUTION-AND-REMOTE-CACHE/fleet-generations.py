#!/usr/bin/env python3
"""🔎️ Prints the native `repo` generation each worker reports in its readiness record (`<store>/v1/origins/<origin>/ready.json`, field `generation`) next to the green receipts the fleet publishes (`<store>/v1/fleet/green/darwin-arm64`): a worker converges when its generation is the newest receipt or one that carries the `cargo build` route (c63366f6b977 and later)."""
import glob, json, os, time
store = "/Users/Shared/semio-store/v1"
receipts = [json.load(open(path)) for path in sorted(glob.glob(f"{store}/fleet/green/darwin-arm64/*.json"))]
order = [row["generation"][:12] for row in receipts]
route = order.index("c63366f6b977")
print("newest receipt", order[-1], time.strftime("%m-%d %H:%M", time.localtime(receipts[-1]["publishedAtMs"] / 1000)))
for path in sorted(glob.glob(f"{store}/origins/g1-m*/ready.json")):
    origin = path.split("/")[-2]
    try: record = json.load(open(path))
    except Exception: continue
    generation = (record.get("generation") or "")[:12]
    rank = order.index(generation) if generation in order else None
    verdict = "current" if generation == order[-1] else "has the build route" if rank is not None and rank >= route else "unknown (built on the machine or older than the kept receipts)" if rank is None else "old"
    print(f"{origin:8} {generation or '-':12} {record.get('state'):8} stage {record.get('stage')} {verdict}")
