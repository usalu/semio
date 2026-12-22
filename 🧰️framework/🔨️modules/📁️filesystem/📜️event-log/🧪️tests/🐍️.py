"""🐍️ Independent oracle of the event log frame codec: re-encodes every vector with zlib's CRC-32 and the schema layout.

Usage: python3 -I 🐍️.py [--write] — verifies (or rewrites) the `frames` and `crc` sections of 🔣️vectors.json.
"""
import importlib.util
import json
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
LAYOUT = json.loads((HERE.parent / "🧬️schema" / "🔣️.json").read_text())["definitions"]["Layout"]["const"]
OPS = LAYOUT["operations"]


def event_bytes(event):
    key = bytes.fromhex(event.get("keyHex", ""))
    value = bytes.fromhex(event.get("valueHex", ""))
    head = struct.pack("<BBBHQI", OPS[event["op"]], event.get("table", 0), event.get("flags", 0), len(key), event.get("aux", 0), len(value))
    return head + key + value


def frame(events):
    body = struct.pack("<I", len(events)) + b"".join(event_bytes(event) for event in events)
    return struct.pack("<II", len(body), zlib.crc32(body)) + body


def header(generation):
    first = LAYOUT["magic"].encode() + struct.pack("<IQI", LAYOUT["version"], generation, 0)
    return (first + struct.pack("<I", zlib.crc32(first))).ljust(LAYOUT["headerBytes"], b"\0")


def main():
    path = HERE / "🔣️vectors.json"
    vectors = json.loads(path.read_text())
    for row in vectors["crc"]:
        row["crc32"] = zlib.crc32(row["input"].encode())
    for row in vectors["frames"]:
        row["frameHex"] = frame(row["events"]).hex()
    for row in vectors["headers"]:
        row["headerHex"] = header(row["generation"]).hex()
    fixture_update.expect_fixture(path, json.dumps(vectors, indent=2, ensure_ascii=False) + "\n")


main()
