"""♻️ Python oracle for phase receipt keys: recomputes every fixture digest independently of the TypeScript owner.
Run `python3 🐍️.py` to verify, `python3 🐍️.py --write` to regenerate the fixture."""
import hashlib, json, os, sys

def canon(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)

def sha(data):
    return hashlib.sha256(data if isinstance(data, bytes) else data.encode()).hexdigest()

def key_sha(key):
    return sha(canon({**key, "features": sorted(key["features"])}))

def receipt(key, output):
    body = {"schema": "semio.hub.phase-receipt/v1", "key": key, "keySha256": key_sha(key), "witness": {"sha256": sha(output), "byteLength": len(output)}}
    return {**body, "receiptId": sha(canon(body))}

H = [sha(str(i)) for i in range(6)]
BASE = {"generationId": "gen-1", "phase": "component:gis", "inputHashes": [H[0], H[1]], "recipe": "release", "lockfileSha256": H[2], "toolchain": "rustc 1.99.0", "target": "wasm32-wasip2", "features": ["b", "a"], "prerequisiteReceiptIds": [H[3]]}
CASES = [
    {"name": "base", "key": BASE, "output": "component-bytes"},
    {"name": "features-order-insensitive", "key": {**BASE, "features": ["a", "b"]}, "output": "component-bytes"},
    {"name": "input-order-sensitive", "key": {**BASE, "inputHashes": [H[1], H[0]]}, "output": "component-bytes"},
    {"name": "other-generation", "key": {**BASE, "generationId": "gen-2"}, "output": "component-bytes"},
    {"name": "other-target", "key": {**BASE, "target": "wasm32-unknown-unknown"}, "output": "component-bytes"},
    {"name": "empty-output", "key": {**BASE, "phase": "bundle"}, "output": ""},
]

def build():
    return [{**c, "keySha256": key_sha(c["key"]), "receipt": receipt(c["key"], c["output"].encode())} for c in CASES]

if __name__ == "__main__":
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧫️fixtures", "🔣️.json")
    rows = build()
    if "--write" in sys.argv:
        open(path, "w", encoding="utf-8").write(json.dumps(rows, indent=1, ensure_ascii=False) + "\n")
    elif json.load(open(path, encoding="utf-8")) != rows:
        sys.exit("phase receipt fixture differs from the oracle")
    assert rows[0]["keySha256"] == rows[1]["keySha256"] and len({r["keySha256"] for r in rows}) == len(rows) - 1
    print(f"phase-receipt oracle: {len(rows)} cases ok")
