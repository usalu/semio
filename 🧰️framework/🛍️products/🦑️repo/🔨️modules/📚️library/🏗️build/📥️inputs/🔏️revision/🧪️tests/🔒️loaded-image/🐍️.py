"""🐍️ Independent model of a reader that pinned the implementation it loaded: whatever a peer does to the reader's own module or schema, every read answers the digest of the bytes it was asked about, and no step restarts anything. / Unabhängiges Modell eines Lesers, der seine geladene Implementierung festhält."""
import hashlib, json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {}
for scenario in fixture["scenarios"]:
    rows = []
    for step in scenario["steps"]:
        if "read" in step:
            data = fixture["files"][step["read"]].encode("utf-8")
            rows.append({"sha256": hashlib.sha256(data).hexdigest(), "byteLength": len(data), "text": data.decode("utf-8") if step["text"] else None})
    out[scenario["id"]] = {"restarts": 0, "reads": rows}
print(json.dumps(out))
