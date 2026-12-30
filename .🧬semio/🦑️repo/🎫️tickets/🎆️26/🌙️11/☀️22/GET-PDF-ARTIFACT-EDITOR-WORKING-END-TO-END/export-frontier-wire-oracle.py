"""🧪 Independently decode proposed export-status bytes and check owner binding."""
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("export-frontier-wire-vectors.json").read_text())

def decode(values):
    data = bytes(values)
    position = 0
    def byte():
        nonlocal position
        if position >= len(data):
            raise ValueError("truncated")
        value = data[position]
        position += 1
        return value
    def number():
        value = 0
        for offset in range(10):
            part = byte()
            if offset == 9 and part > 1:
                raise ValueError("overflow")
            value |= (part & 127) << (7 * offset)
            if not part & 128:
                if offset and part == 0:
                    raise ValueError("noncanonical")
                return value
        raise ValueError("overflow")
    def blob():
        nonlocal position
        length = number()
        if length > len(data) - position:
            raise ValueError("truncated bytes")
        value = data[position:position + length]
        position += length
        return value
    if byte() != 29:
        raise ValueError("tag")
    reply, instance, document, operation, revision, generation = number(), number(), blob().decode("utf-8"), number(), number(), number()
    state = byte()
    if state > 3:
        raise ValueError("state")
    applied, preparation, checkpoint = number(), number(), byte()
    if checkpoint > 1:
        raise ValueError("boolean")
    mime, total, detail, descriptor = blob().decode("utf-8"), number(), blob().decode("utf-8"), blob()
    if position != len(data):
        raise ValueError("trailing bytes")
    return {"reply": reply, "instance": instance, "document": document, "operation": operation, "revision": revision, "generation": generation, "state": state, "applied": applied, "preparation": preparation, "checkpoint": checkpoint, "mime": mime, "total": total, "detail": detail, "descriptor": list(descriptor)}

for case in fixture["cases"]:
    try:
        decoded = decode(case["bytes"])
    except (ValueError, UnicodeError):
        if case["valid"]:
            raise
    else:
        assert case["valid"], case["id"]
        assert decoded == {"reply": 9, "instance": 42, "document": "doc", "operation": 11, "revision": 12, "generation": int(case["generation"]), "state": 0, "applied": 0, "preparation": int(case["preparation"]), "checkpoint": 0, "mime": "", "total": 0, "detail": "", "descriptor": []}
        owner = (42, "doc", 11, 12, 9007199254740995)
        actual = tuple(decoded[key] for key in ("instance", "document", "operation", "revision", "generation"))
        assert actual == owner and actual != (*owner[:-1], owner[-1] - 1)
        for end in range(len(case["bytes"])):
            try:
                decode(case["bytes"][:end])
            except (ValueError, UnicodeError):
                continue
            raise AssertionError(f"{case['id']}: prefix {end} accepted")
    print(f"{case['id']}: ok")
