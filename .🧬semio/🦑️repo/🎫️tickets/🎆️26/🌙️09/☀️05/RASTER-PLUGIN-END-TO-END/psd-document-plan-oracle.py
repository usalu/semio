import json
import struct
from pathlib import Path

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
model = json.loads((fixtures / 'rgb8-raw-layers.json').read_text())
for filename, vector, wide in [('rgb8-raw-layers.psd', 'editable-document-plan.txt', False), ('rgb8-raw-layers-synthetic.psb', 'editable-document-plan-psb.txt', True)]:
    source = (fixtures / filename).read_bytes()
    expected = (fixtures / vector).read_text().splitlines()
    at = 26
    for _ in range(2):
        length, = struct.unpack_from('>I', source, at)
        at += 4 + length
    field = '>Q' if wide else '>I'
    width = 8 if wide else 4
    outer, = struct.unpack_from(field, source, at)
    at += width
    info, = struct.unpack_from(field, source, at)
    at += width
    end = at + info
    count, = struct.unpack_from('>h', source, at)
    at += 2
    records = []
    for index in range(abs(count)):
        rect = struct.unpack_from('>iiii', source, at)
        at += 16
        total, = struct.unpack_from('>H', source, at)
        at += 2
        channels = []
        for _ in range(total):
            channel, = struct.unpack_from('>h', source, at)
            size, = struct.unpack_from(field, source, at + 2)
            at += 2 + width
            channels.append((channel, size))
        assert source[at:at+4] == b'8BIM'
        at += 12
        extra_size, = struct.unpack_from('>I', source, at)
        at += 4
        extra = (at, at + extra_size)
        at += extra_size
        assert list(rect) == model['layers'][index]['rect']
        records.append((rect, extra, channels))
    start = at
    rows = []
    for index, (rect, extra, channels) in enumerate(records):
        spans = []
        for channel, size in channels:
            spans.append(f'{channel}:{at}:{at+size}')
            at += size
        rows.append(f'{index}|{",".join(map(str,rect))}|{extra[0]},{extra[1]}|{",".join(spans)}')
    assert at == end
    assert expected == [f'{filename}|{abs(count)}|{start}|{end}', *rows]
    print(f'{filename}: {count} records and {sum(len(row[2]) for row in records)} source channel spans matched')
