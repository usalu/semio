"""📏 Independently construct one physical Raw layer with Python struct."""
from pathlib import Path
import runpy
import struct

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END")
helpers = runpy.run_path(str(ticket / "psd-layer-extra-oracle.py"))
pad, block = helpers["pad"], helpers["block"]
fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/raw-layer-records.txt")
for line in fixture.read_text().splitlines():
    version, name, mask, blend, section, blocks, channels, record_size, payload_size, total_size = line.split("|")
    planes = [tuple(map(int, item.split(":"))) for item in channels.split(",")]
    mask_data = b"" if mask == "none" else struct.pack(">iiii", 0, 0, 1, 2) + bytes(2) + bytes(2 if int(mask) == 0 else int(mask))
    extra = struct.pack(">I", len(mask_data)) + mask_data + struct.pack(">I", int(blend)) + bytes(int(blend))
    legacy = bytes(ord(character) if character.isascii() else 63 for character in name[:255])
    extra += pad(bytes([len(legacy)]) + legacy, 4)
    utf16 = name.encode("utf-16-be")
    extra += block(version, "luni", pad(struct.pack(">I", len(utf16) // 2) + utf16, 4))
    if section != "none":
        kind = int(section)
        extra += block(version, "lsct", struct.pack(">I", kind) + (b"" if kind == 3 else b"8BIMnorm"))
    if blocks != "-":
        for item in blocks.split(","):
            key, size = item.split(":")
            if key not in {"luni", "lsct", "lsdk"}:
                extra += block(version, key, bytes([7]) * int(size))
    extra = pad(extra, 2)
    entry_format = ">hQ" if version == "psb" else ">hI"
    record = struct.pack(">iiiiH", 0, 0, 2, 3, len(planes))
    record += b"".join(struct.pack(entry_format, channel, size + 2) for channel, size in planes)
    record += b"8BIMnorm" + bytes([255, 0, 0, 0]) + struct.pack(">I", len(extra)) + extra
    payload = b"".join(struct.pack(">H", 0) + bytes([5]) * size for _, size in planes)
    assert len(record) == int(record_size), line
    assert len(payload) == int(payload_size), line
    assert len(record + payload) == int(total_size), line
print("independent Raw layer record vectors passed")
