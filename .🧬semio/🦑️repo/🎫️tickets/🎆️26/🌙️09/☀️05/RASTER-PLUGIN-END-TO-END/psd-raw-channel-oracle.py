"""📏 Independently check Raw layer-channel framing with Python struct."""
from pathlib import Path
import struct

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/raw-layer-channel.txt")
for line in fixture.read_text().splitlines():
    version, depth, channel, bounds, size, entry, payload, verdict = line.split("|")
    depth, channel, size = int(depth), int(channel), int(size)
    top, left, bottom, right = map(int, bounds.split(","))
    valid = size == max(0, bottom - top) * max(0, right - left) * (depth // 8) and verdict != "missing-mask"
    try:
        record = struct.pack(">hQ" if version == "psb" else ">hI", channel, size + 2)
    except struct.error:
        valid = False
        record = b""
    if verdict in ("ok", "mask"):
        assert valid and len(record) == int(entry) and size + 2 == int(payload)
        assert struct.unpack(">hQ" if version == "psb" else ">hI", record) == (channel, size + 2)
    else:
        assert not valid, line
print("independent Raw layer-channel vectors passed")
