import csv
import json
from pathlib import Path

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
rows = list(csv.DictReader((fixtures / 'raw-owned-turns.csv').read_text().splitlines()))
for row in rows:
    grant = dict(items=1, copy=24, capacity=96, depth=1, work=1)
    grant[row['denial']] = 0 if row['denial'] in ('items', 'depth', 'work') else grant[row['denial']] - 1
    assert not all((grant['items'] >= 1, grant['copy'] >= 24, grant['capacity'] >= 96, grant['depth'] >= 1, grant['work'] >= 1)), row
source = (fixtures / 'rgb8-raw-layers.psd').read_bytes()
projection = json.loads((fixtures / 'rgb8-raw-layers.json').read_text())
offset = 26
for _ in range(3):
    length = int.from_bytes(source[offset:offset+4], 'big')
    offset += 4 + length
assert source[offset:offset+2] == b'\0\0'
offset += 2
planes = [bytes.fromhex(value) for value in projection['composite']]
assert source[offset:] == b''.join(planes)
rgba = bytes(value for index in range(len(planes[0])) for value in (planes[0][index], planes[1][index], planes[2][index], 255))
assert len(rgba) == 96
print(f'{len(rows)} denial vectors and {len(rgba)//4} raw pixels matched independent Python framing')
