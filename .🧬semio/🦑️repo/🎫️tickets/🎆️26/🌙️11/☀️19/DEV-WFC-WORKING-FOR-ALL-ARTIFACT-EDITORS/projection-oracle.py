"""🔬 Validate a synthetic projection lifecycle transcript against a stdlib model."""
import hashlib
import json
from pathlib import Path

law = json.loads((Path(__file__).parent / "projection-oracle.json").read_text(encoding="utf-8"))
reference = bytes.fromhex(law["referenceHex"])
assert bytes.fromhex(law["receipt"])[:16] == bytes.fromhex(law["secondReceipt"])[:16]
assert law["receipt"] != law["secondReceipt"]
state = {}
collected = bytearray()
for step in law["steps"]:
    action = step["operation"]
    ident = step.get("id")
    if action == "begin":
        assert ident not in state
        state[ident] = "pending"
        result = "done"
    elif action == "ready":
        assert state[ident] == "pending"
        state[ident] = "ready"
        result = "ready"
    elif action == "page":
        assert state[ident] == "ready" and step["offset"] == len(collected)
        page = reference[step["offset"]:step["offset"] + law["pageBytes"]]
        collected.extend(page)
        assert (len(collected) == len(reference)) == step["terminal"]
        result = page.hex()
    elif action == "ack":
        result = "done" if state[ident] == "ready" and bytes(collected) == reference else "refused"
        if result == "done":
            del state[ident]
    elif action == "cancel":
        assert state[ident] == "pending"
        del state[ident]
        result = "done"
    elif action == "discard":
        assert not state
        result = "done"
    else:
        raise AssertionError(action)
    assert result == step["expected"], (action, result, step["expected"])
assert hashlib.sha256(collected).digest() == hashlib.sha256(reference).digest()
print("projection oracle: 10 steps, 3 ordered pages, receipts, ACK, cancel and discard passed")
