import csv
from pathlib import Path

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/document-plan-pages.csv')
with path.open(newline='') as stream:
    rows = list(csv.DictReader(stream))
for row in rows:
    items, size, expected = (int(row[key]) for key in ('items', 'page_size', 'pages'))
    quotient, remainder = divmod(items, size)
    assert quotient + bool(remainder) == expected
print(f'{len(rows)} bounded page counts matched')

import struct
source = (path.parent / 'rgb8-raw-layers.psd').read_bytes()
count = 129
info = 2 + count * (158 - 44) + count * (500 - 396)
synthetic = source[:34] + struct.pack('>IIh', info + 8, info, count) + source[44:158] * count + source[396:500] * count + bytes(4) + source[598:]
assert struct.unpack_from('>I', synthetic, 34)[0] == info + 8
assert struct.unpack_from('>I', synthetic, 38)[0] == info
assert struct.unpack_from('>h', synthetic, 42)[0] == count
at = 44
for _ in range(count):
    assert struct.unpack_from('>iiiiH', synthetic, at) == (0, 0, 4, 6, 4)
    at += 16 + 2
    assert [struct.unpack_from('>hI', synthetic, at + 6 * i) for i in range(4)] == [(-1, 26), (0, 26), (1, 26), (2, 26)]
    at += 24 + 12
    extra, = struct.unpack_from('>I', synthetic, at)
    at += 4 + extra
assert at == 44 + count * 114
assert at + count * 104 == 42 + info
assert synthetic[at:at + count * 104] == source[396:500] * count
print(f'{count} synthetic records and {count * 4} channel extents matched')
