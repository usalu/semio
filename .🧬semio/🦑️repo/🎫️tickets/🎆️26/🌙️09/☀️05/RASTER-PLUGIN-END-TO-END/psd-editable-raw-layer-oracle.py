import json
import struct
from pathlib import Path

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
source = (fixtures / 'rgb8-raw-layers.psd').read_bytes()
model = json.loads((fixtures / 'rgb8-raw-layers.json').read_text())
assert source[:6] == b'8BPS\x00\x01'
at = 26
for _ in range(2):
    n = int.from_bytes(source[at:at+4], 'big'); at += 4 + n
layer_len = int.from_bytes(source[at:at+4], 'big'); at += 4
info_len = int.from_bytes(source[at:at+4], 'big'); at += 4
end = at + info_len
count = abs(int.from_bytes(source[at:at+2], 'big', signed=True)); at += 2
records = []
for _ in range(count):
    rect = struct.unpack_from('>iiii', source, at); at += 16
    n = int.from_bytes(source[at:at+2], 'big'); at += 2
    channels = []
    for _ in range(n):
        channel, size = struct.unpack_from('>hI', source, at); at += 6; channels.append((channel, size))
    assert source[at:at+4] == b'8BIM'; blend = source[at+4:at+8]; opacity, clipping, flags = source[at+8:at+11]; at += 12
    size = int.from_bytes(source[at:at+4], 'big'); at += 4
    extra = source[at:at+size]; at += size
    records.append((rect, channels, blend, opacity, clipping, flags, extra))
rows = []
for index, (rect, channels, blend, opacity, clipping, flags, extra) in enumerate(records):
    planes = {}
    for channel, size in channels:
        data = source[at:at+size]; at += size
        assert len(data) == size and data[:2] == b'\0\0'
        planes[channel] = data[2:]
    expected = model['layers'][index]
    assert list(rect) == expected['rect']
    assert {str(k): v.hex() for k,v in planes.items()} == {str(p['id']): p['data'] for p in expected['planes']}
    top, left, bottom, right = rect; count = (bottom-top)*(right-left)
    rgba = bytes(value for i in range(count) for value in (planes[0][i], planes[1][i], planes[2][i], planes[-1][i] if -1 in planes else 255))
    mask_size = int.from_bytes(extra[:4], 'big'); mask = extra[4:4+mask_size]
    mask_rect = '' if not mask else ','.join(map(str, struct.unpack_from('>iiii', mask, 0)))
    rows.append('|'.join(map(str, (index, ','.join(map(str,rect)), opacity, clipping, flags, blend.hex(), rgba.hex(), mask_rect, planes.get(-2,b'').hex(), extra.hex(), mask[16] if mask else '', mask[17] if mask else ''))))
assert at <= end
(fixtures / 'editable-raw-layers.txt').write_text('\n'.join(rows)+'\n')
print(f'{len(rows)} raw layer geometries, channels, masks and original metadata matched independent struct reader')
