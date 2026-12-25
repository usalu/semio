# independent packer (Python struct) that writes the fixture: python3 oracle.py > fixture.json
import json, struct

def f32(value):
    return struct.unpack("<f", struct.pack("<f", value))[0]

def pack(case):
    positions = [f32(v) for v in case["positions"]]
    count = len(positions) // 3
    low = [min(positions[a::3], default=0.0) for a in range(3)]
    high = [max(positions[a::3], default=0.0) for a in range(3)]
    step = [f32((high[a] - low[a]) / 65535.0) for a in range(3)]
    q = [0 if step[i % 3] == 0 else min(65535, int((v - low[i % 3]) / step[i % 3] + 0.5)) for i, v in enumerate(positions)]
    flags = sum(bit for name, bit in (("colors", 1), ("normals", 2), ("indices", 4), ("confidence", 8), ("classification", 16)) if name in case)
    indices = case.get("indices", [])
    out = b"SPG1" + struct.pack("<III6f", flags, count, len(indices), *low, *step) + struct.pack("<%dH" % len(q), *q)
    out += bytes(case.get("colors", [])) + struct.pack("<%db" % len(case.get("normals", [])), *case.get("normals", []))
    out += bytes(case.get("confidence", [])) + bytes(case.get("classification", []))
    out += bytes(-len(out) % 4) + struct.pack("<%dI" % len(indices), *indices)
    return out.hex(), [f32(low[i % 3] + q[i] * step[i % 3]) for i in range(len(q))]

cases = [
    {"name": "coloured triangle with normals", "positions": [0, 0, 0, 1, 0, 0, 0, 2.5, -1], "colors": [255, 0, 0, 0, 255, 0, 0, 0, 255], "normals": [0, 0, 127, 0, -127, 5], "indices": [0, 1, 2]},
    {"name": "flat cloud with confidence and classes", "positions": [-3.25, 7.125, 0.1, 4.5, 7.125, 0.1], "confidence": [1, 200], "classification": [2, 6]},
    {"name": "empty", "positions": []},
]
for case in cases:
    case["hex"], case["decoded"] = pack(case)
print(json.dumps({"cases": cases}, indent=1))
