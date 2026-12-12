import json
import struct
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reference = generated / "acceptance-1796803866284-2d4b3063" / "Family-House.glb"
other = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf/🏠️house/🏠️house.glb")
shifted = generated / "house-content-preview" / "shifted-house.glb"
raw = reference.read_bytes()
size, chunk_type = struct.unpack_from("<I4s", raw, 12)
assert chunk_type == b"JSON"
document = json.loads(raw[20:20 + size])
site, = (node for node in document["nodes"] if node.get("extras", {}).get("kind") == "site")
site["translation"][1] += 10
encoded = json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
encoded += b" " * (-len(encoded) % 4)
rest = raw[20 + size:]
shifted.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, 20 + len(encoded) + len(rest), len(encoded), b"JSON") + encoded + rest)

def measure(path):
    return subprocess.run([sys.argv[1], "tools", "exec", "--light", "bun", "--",
                           str(ticket / "bim-world-format-oracle.ts"), str(path)],
                          capture_output=True, text=True, timeout=30)

correct = measure(reference)
assert correct.returncode == 0, correct.stderr
for sample, proof in ((other, "authored House storeys"), (shifted, "House world bounds")):
    invalid = measure(sample)
    assert invalid.returncode != 0, f"House GLB gate accepted {sample.name}"
    assert proof in invalid.stderr, invalid.stderr
print("Retained House passed; unrelated and displaced valid GLB exports were rejected.")
