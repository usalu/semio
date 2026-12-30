"""📏 Independently encode layer extra fields with Python struct."""
from pathlib import Path
import struct

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/layer-extra-extent.txt")
wide_keys = {"LMsk", "Lr16", "Lr32", "Layr", "Mt16", "Mt32", "Mtrn", "Alph", "FMsk", "lnk2", "FEid", "FXid", "PxSD"}
def pad(data, alignment):
    return data + bytes((-len(data)) % alignment)
def block(version, key, data):
    field = ">Q" if version == "psb" and key in wide_keys else ">I"
    return b"8BIM" + key.encode("ascii") + struct.pack(field, len(data)) + pad(data, 2)
for line in fixture.read_text().splitlines():
    version, name, mask, blend, section, blocks, body_expected, framed_expected = line.split("|")
    name = "x" * 260 if name == "repeat260" else name
    mask_data = b"" if mask == "none" else bytes(18 + (2 if int(mask) == 0 else int(mask)))
    body = struct.pack(">I", len(mask_data)) + mask_data
    body += struct.pack(">I", int(blend)) + bytes(int(blend))
    legacy = bytes(ord(character) if character.isascii() else 63 for character in name[:255])
    body += pad(bytes([len(legacy)]) + legacy, 4)
    utf16 = name.encode("utf-16-be")
    body += block(version, "luni", pad(struct.pack(">I", len(utf16) // 2) + utf16, 4))
    if section != "none":
        kind = int(section)
        data = struct.pack(">I", kind) + (b"" if kind == 3 else b"8BIMnorm")
        body += block(version, "lsct", data)
    if blocks != "-":
        for item in blocks.split(","):
            key, size = item.split(":")
            if key not in {"luni", "lsct", "lsdk"}:
                body += block(version, key, bytes([7]) * int(size))
    body = pad(body, 2)
    framed = struct.pack(">I", len(body)) + body
    assert len(body) == int(body_expected), line
    assert len(framed) == int(framed_expected), line
print("independent PSD extra-data vectors passed")
