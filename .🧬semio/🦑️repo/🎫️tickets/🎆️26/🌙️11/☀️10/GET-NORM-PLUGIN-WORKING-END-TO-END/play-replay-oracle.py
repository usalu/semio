import hashlib, json, sys
r=json.load(sys.stdin)
print(json.dumps({"snapshot_sha256": hashlib.sha256(r["snapshotText"].encode()).hexdigest(), "live_sha256": hashlib.sha256(r["liveText"].encode()).hexdigest(), "different": r["snapshotText"] != r["liveText"]}))
