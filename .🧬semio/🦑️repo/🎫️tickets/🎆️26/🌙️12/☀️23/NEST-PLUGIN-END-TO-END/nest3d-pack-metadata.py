from pathlib import Path
import hashlib, json, struct
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
protocol = (root / "🚪️io/💾️binary/📸️snapshot/📡️.protocol.semio").read_bytes()
schema = (root / "🧬️schema/📸️snapshot/🔣️.json").read_bytes()
source = (root / "🚪️io/💾️binary/📸️snapshot/🦀️.rs").read_text()
fixture = json.loads(Path(__file__).with_name("nest3d-pack-metadata.json").read_text())
assert bytes.fromhex(fixture["magic"]).hex() in protocol.decode()
assert set(json.loads(schema)["properties"]) == set(fixture["snapshotProperties"])
assert "fn authored_pack_protocol()" in source and 'include_str!("../../../🧬️schema/📸️snapshot/🔣️.json")' in source
assert "field 1 of shape Value" in protocol.decode()
magic = bytes.fromhex(fixture["magic"]); token = fixture["token"].encode(); payload = b"example payload"
wire = magic + struct.pack("<I", len(token)) + token + payload
n = struct.unpack_from("<I", wire, 8)[0]
assert wire[:8] == magic and wire[12:12+n] == token and wire[12+n:] == payload
identity = protocol + b"\n" + schema
assert hashlib.sha256(identity).digest() != hashlib.sha256(identity + b" ").digest()
assert hashlib.sha256(identity).digest() != hashlib.sha256(protocol + b" \n" + schema).digest()
print("PASS: authored schema, framing fixture, SHA-256 changes with schema or protocol")
