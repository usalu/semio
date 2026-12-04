"""🔏 Verify MCP SHA-256 boundary vectors and authored event JSONL with hashlib."""
from pathlib import Path
import hashlib
import json

root = next(path for path in Path(__file__).resolve().parents if (path / "Cargo.toml").is_file())
fixtures = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures"
digest = json.loads((fixtures / "sha256.json").read_text())
scale, offset = digest["pattern"]
pattern = bytes((index * scale + offset) % 256 for index in range(256))
for row in digest["vectors"]:
    size = row["length"]
    data = (pattern * ((size + 255) // 256))[:size]
    assert hashlib.sha256(data).hexdigest() == row["sha256"]

chain = json.loads((fixtures / "🔗️event-chain.json").read_text())
escapes = str.maketrans({">": "\\u003e", "<": "\\u003c", "&": "\\u0026", "\u2028": "\\u2028", "\u2029": "\\u2029"})

def canonical(event):
    return json.dumps(event, ensure_ascii=False, separators=(",", ":")).translate(escapes)

previous = ""
rows = []
hashes = []
for sequence, source in enumerate(chain["inputs"], 1):
    event = {"schema": "semio.mcp.event/1", "sequence": sequence, "kind": source["kind"],
             "peer": source["peer"], "generation": source["generation"]}
    if "requestId" in source:
        event["requestId"] = source["requestId"]
    event["payload"] = json.loads(source["payload"])
    if previous:
        event["previous"] = previous
    event["hash"] = ""
    previous = hashlib.sha256(canonical(event).encode("utf-8")).hexdigest()
    event["hash"] = previous
    hashes.append(previous)
    rows.append(canonical(event) + "\n")

assert hashes == chain["hashes"]
assert "".join(rows).encode("utf-8") == chain["jsonl"].encode("utf-8")
print(f"{len(digest['vectors'])} digest vectors and {len(rows)} exact event lines match hashlib")
