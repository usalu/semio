"""📏 Independently construct Raw PSD/PSB layer-and-mask sections."""
from pathlib import Path
import struct

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/layer-mask-extent.txt")
wide_keys = {"LMsk", "Lr16", "Lr32", "Layr", "Mt16", "Mt32", "Mtrn", "Alph", "FMsk", "lnk2", "FEid", "FXid", "PxSD"}
def pad(data, alignment): return data + bytes((-len(data)) % alignment)
def block(version, key, data, alignment):
    field = ">Q" if version == "psb" and key in wide_keys else ">I"
    return b"8BIM" + key.encode("ascii") + struct.pack(field, len(data)) + pad(data, alignment)
def layer_info(version, depth, kind):
    layers = [] if kind == "empty" else [("A", (0, 0, 2, 3), [(0, 6 * (depth // 8))], None)]
    if kind == "group":
        empty = [(-1, 0), (0, 0), (1, 0), (2, 0)]
        layers = [("</Layer group>", (0, 0, 0, 0), empty, 3)] + layers + [("G", (0, 0, 0, 0), empty, 1)]
    records, payloads = [], []
    for name, rect, planes, section in layers:
        legacy = name.encode("ascii")
        utf16 = name.encode("utf-16-be")
        extra = bytes(8) + pad(bytes([len(legacy)]) + legacy, 4)
        extra += block(version, "luni", pad(struct.pack(">I", len(utf16) // 2) + utf16, 4), 2)
        if section is not None:
            extra += block(version, "lsct", struct.pack(">I", section) + (b"" if section == 3 else b"8BIMnorm"), 2)
        extra = pad(extra, 2)
        record = struct.pack(">iiiiH", *rect, len(planes))
        record += b"".join(struct.pack(">hQ" if version == "psb" else ">hI", channel, size + 2) for channel, size in planes)
        records.append(record + b"8BIMnorm" + bytes([255, 0, 0, 0]) + struct.pack(">I", len(extra)) + extra)
        payloads.extend(struct.pack(">H", 0) + bytes([5]) * size for _, size in planes)
    body = b"" if not layers else struct.pack(">h", len(layers)) + b"".join(records) + b"".join(payloads)
    body = pad(body, 4)
    return struct.pack(">Q" if version == "psb" else ">I", len(body)) + body
for line in fixture.read_text().splitlines():
    version, depth, kind, mask, blocks, body_expected, padded_expected, framed_expected = line.split("|")
    depth, mask = int(depth), int(mask)
    info = layer_info(version, depth, kind)
    empty = struct.pack(">Q" if version == "psb" else ">I", 0)
    body = (empty if depth == 16 or kind == "empty" else info) + struct.pack(">I", mask) + bytes(mask)
    if depth == 16 and kind != "empty": body += b"8BIMLr16" + info
    if blocks != "-":
        for item in blocks.split(","):
            key, size = item.split(":")
            if not (depth == 16 and key in {"Lr16", "Layr"}): body += block(version, key, bytes([7]) * int(size), 4)
    padded = pad(body, 2)
    framed = struct.pack(">Q" if version == "psb" else ">I", len(padded)) + padded
    assert (len(body), len(padded), len(framed)) == (int(body_expected), int(padded_expected), int(framed_expected)), line
print("independent Raw layer-and-mask vectors passed")
