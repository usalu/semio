from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
live = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b") / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base" / "📋️native"
stage = root / "🗑️generated" / "ingress-payload-close"
stage.mkdir(parents=True, exist_ok=True)
original = (live / "close_producer.rs").read_bytes()
text = original.decode()
for before, after in [
    ("    action_packet::ActionPacket,", "    action_packet::ActionPacket,\n    action_source::OwnedArgumentSource,"),
    ("    Native(&'a mut ActionPacket),", "    Native(&'a mut ActionPacket),\n    Arguments(&'a mut OwnedArgumentSource),"),
    ("    Native(usize),", "    Native(usize),\n    Arguments(usize),"),
    ("            Self::Native(owner) => Owner::Native(std::ptr::from_ref(&**owner) as usize),",
     "            Self::Native(owner) => Owner::Native(std::ptr::from_ref(&**owner) as usize),\n            Self::Arguments(owner) => Owner::Arguments(std::ptr::from_ref(&**owner) as usize),"),
    ("            Self::Native(owner) => owner.terminal_is_empty(),",
     "            Self::Native(owner) => owner.terminal_is_empty(),\n            Self::Arguments(owner) => owner.terminal_is_empty(),"),
    ("            Self::Native(owner) => owner.retirement_issuer(),",
     "            Self::Native(owner) => owner.retirement_issuer(),\n            Self::Arguments(owner) => owner.retirement_issuer(),"),
    ("            Self::Native(owner) => owner.close_into(body, effect, reply, recover),",
     """            Self::Native(owner) => owner.close_into(body, effect, reply, recover),
            Self::Arguments(owner) if recover => owner.recover_close_into(body, effect, reply),
            Self::Arguments(owner) => owner.close_into(body, effect, reply),"""),
]:
    assert text.count(before) == 1
    text = text.replace(before, after)
candidate = text.encode()
(stage / "close_producer.rs").write_bytes(candidate)
manifest = {"path": "📋️native/close_producer.rs", "preimage": hashlib.sha256(original).hexdigest(),
            "candidate": hashlib.sha256(candidate).hexdigest()}
(stage / "producer.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
print(manifest)
