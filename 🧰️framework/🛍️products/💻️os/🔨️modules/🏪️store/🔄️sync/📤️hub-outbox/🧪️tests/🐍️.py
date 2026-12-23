"""🐍️ Independent oracle of the hub outbox bytes: replays the fixture steps and encodes each frame with zlib's CRC-32 and the schema layouts.

Usage: python3 -I 🐍️.py — verifies the derived fields of 🧫️fixtures/🔣️.json; `SEMIO_FIXTURES_UPDATE=1` rewrites them.
"""
import hashlib
import importlib.util
import json
import struct
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
HELPER = importlib.util.spec_from_file_location("fixture_update", ROOT / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py")
fixture_update = importlib.util.module_from_spec(HELPER)
HELPER.loader.exec_module(fixture_update)
LOG = json.loads((ROOT / "🧰️framework/🔨️modules/📁️filesystem/📜️event-log/🧬️schema/🔣️.json").read_text(encoding="utf-8"))["definitions"]["Layout"]["const"]
OUTBOX = json.loads((HERE.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Layout"]["const"]
SET, REMOVE = LOG["operations"]["set"], LOG["operations"]["remove"]
SCOPE, PENDING = OUTBOX["tables"]["scope"], OUTBOX["tables"]["pending"]


def varint(value):
    out = bytearray()
    while value >= 0x80:
        out.append(value & 0x7F | 0x80)
        value >>= 7
    out.append(value)
    return bytes(out)


def blob(value):
    return varint(len(value)) + value


def text(value):
    return blob(value.encode())


def texts(values):
    return varint(len(values)) + b"".join(map(text, values))


def record(row):
    observed, transaction, verb, line = (row.get(name) for name in ("observed", "transaction", "verb", "line"))
    out = text(row["mutationId"]) + text(row["documentId"]) + text(row["actor"]) + texts(row.get("dependencies", []))
    out += varint(0) if observed is None else varint(1) + text(observed)
    out += texts(row.get("target", []))
    out += text(row["schema"]) + blob(bytes.fromhex(row["diffHex"])) + text(row["schema"]) + blob(bytes.fromhex(row["inverseHex"]))
    out += b"".join(map(varint, row["timestamp"]))
    out += varint((transaction is not None) | (verb is not None) << 1 | (line is not None) << 2)
    if transaction is not None:
        out += text(transaction["id"]) + text(transaction["tool"])
    out += b"".join(text(value) for value in (verb, line) if value is not None)
    return varint(1) + out


def event(op, table, key, value=b"", aux=0):
    return struct.pack("<BBBHQI", op, table, 0, len(key), aux, len(value)) + key + value


def frame(events):
    body = struct.pack("<I", len(events)) + b"".join(events)
    return struct.pack("<II", len(body), zlib.crc32(body)) + body


def header():
    first = LOG["magic"].encode() + struct.pack("<IQI", LOG["version"], 1, 0)
    return (first + struct.pack("<I", zlib.crc32(first))).ljust(LOG["headerBytes"], b"\0")


def main():
    path = HERE / "🧫️fixtures" / "🔣️.json"
    fixture = json.loads(path.read_text(encoding="utf-8"))
    scope = fixture["scope"]["spaceId"].encode() + b"\0" + fixture["scope"]["documentId"].encode()
    fixture["fileName"] = hashlib.sha256(scope).hexdigest()[: OUTBOX["fileName"]["hexDigits"]] + OUTBOX["fileName"]["extension"]
    fixture["headerHex"] = header().hex()
    fixture["openFrameHex"] = frame([event(SET, SCOPE, OUTBOX["scopeKey"].encode(), scope)]).hex()
    held = {}
    for step in fixture["steps"]:
        events = []
        if "hold" in step:
            for name in step["hold"]:
                row = fixture["envelopes"][name]
                key = row["mutationId"]
                if key not in held:
                    sequence = max(held.values(), default=-1) + 1
                    held[key] = sequence
                    events.append(event(SET, PENDING, key.encode(), record(row), sequence))
        else:
            names = step["release"] if "release" in step else sorted(held, key=held.get)
            for key in dict.fromkeys(names):
                if held.pop(key, None) is not None:
                    events.append(event(REMOVE, PENDING, key.encode()))
        step["frameHex"] = frame(events).hex() if events else ""
        step["pending"] = sorted(held, key=held.get)
    fixture_update.expect_fixture(path, json.dumps(fixture, indent=2, ensure_ascii=False) + "\n")


main()
