"""📏 Independently assemble and check complete Raw PSD/PSB offsets."""
from pathlib import Path
import runpy
import struct

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END")
helpers = runpy.run_path(str(ticket / "psd-layer-mask-extent-oracle.py"))
pad, block, layer_info = helpers["pad"], helpers["block"], helpers["layer_info"]
fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/raw-document-layout.txt")
for line in fixture.read_text().splitlines():
    version, depth, kind, resources, mask, blocks, res_at, mask_at, composite_at, total = line.split("|")
    depth, mask = int(depth), int(mask)
    header = struct.pack(">4sH6sHIIHH", b"8BPS", 2 if version == "psb" else 1, bytes(6), 3, 2, 3, depth, 3)
    color = struct.pack(">I", 0)
    res = b""
    for item in [] if resources == "-" else resources.split(","):
        name, size = item.split(":")
        name = b"abc" if name == "abc" else bytes([0xc3, 0xa9]) if name == "utf8" else b"A" * 260
        name = name[:255]
        data = bytes([7]) * int(size)
        res += b"8BIM" + struct.pack(">H", 1000) + pad(bytes([len(name)]) + name, 2) + struct.pack(">I", len(data)) + pad(data, 2)
    res = pad(res, 2)
    res = struct.pack(">I", len(res)) + res
    info = layer_info(version, depth, kind)
    field = ">Q" if version == "psb" else ">I"
    empty = struct.pack(field, 0)
    outer = (empty if depth == 16 or kind == "empty" else info) + struct.pack(">I", mask) + bytes(mask)
    if depth == 16 and kind != "empty": outer += b"8BIMLr16" + info
    if blocks != "-":
        for item in blocks.split(","):
            key, size = item.split(":")
            if not (depth == 16 and key in {"Lr16", "Layr"}): outer += block(version, key, bytes([7]) * int(size), 4)
    outer = pad(outer, 2)
    outer = struct.pack(field, len(outer)) + outer
    composite = struct.pack(">H", 0) + bytes(3 * 2 * 3 * (depth // 8))
    data = header + color + res + outer + composite
    assert (len(header + color), len(header + color + res), len(header + color + res + outer), len(data)) == tuple(map(int, (res_at, mask_at, composite_at, total))), line
print("independent Raw document offsets passed")
