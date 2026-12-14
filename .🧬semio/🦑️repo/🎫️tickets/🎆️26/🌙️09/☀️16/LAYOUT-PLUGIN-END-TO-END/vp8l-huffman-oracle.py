import json, sys, zlib
from collections import Counter
fixture = json.load(open(sys.argv[1]))
def canonical(lengths):
    seen = Counter(n for n in lengths if n)
    if len(seen) == 1 and sum(seen.values()) == 1:
        return ["" if n else None for n in lengths]
    code = 0
    next_code = {}
    for bits in range(1, 16):
        code = (code + seen[bits - 1]) << 1
        next_code[bits] = code
    result = []
    for bits in lengths:
        if not bits: result.append(None); continue
        result.append(format(next_code[bits], f"0{bits}b"))
        next_code[bits] += 1
    return result
for case in fixture["valid"]:
    assert canonical(case["lengths"]) == case["codes"]
lengths = [8] * 144 + [9] * 112 + [7] * 24 + [8] * 8
codes = canonical(lengths)
bits = "110" + codes[65] + codes[256]
raw = bytes(sum((int(bit) << i) for i, bit in enumerate(bits[k:k+8])) for k in range(0, len(bits), 8))
assert zlib.decompress(raw, -15) == b"A"
print("canonical vectors and independent zlib DEFLATE decoder passed")
