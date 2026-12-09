"""🐍️ Independent oracle of the event log frame codec: re-encodes every vector with zlib's CRC-32 and the schema layout.

Usage: python3 -I 🐍️.py [--write] — verifies (or rewrites) the `frames` and `crc` sections of 🔣️vectors.json.
"""
import json
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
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
    text = json.dumps(vectors, indent=2, ensure_ascii=False) + "\n"
    if "--write" in sys.argv:
        path.write_text(text)
    elif text != path.read_text():
        sys.exit("vectors differ from the zlib oracle")


main()
