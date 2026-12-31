import csv
import json
from pathlib import Path

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
for case in csv.DictReader((fixtures / 'rle-owned-cases.csv').read_text().splitlines()):
    source = (fixtures / case['file']).read_bytes()
    model = json.loads((fixtures / case['projection']).read_text())
    version = int.from_bytes(source[4:6], 'big')
    width = int.from_bytes(source[18:22], 'big')
    height = int.from_bytes(source[14:18], 'big')
    channels = int.from_bytes(source[12:14], 'big')
    assert channels == int(case['channels'])
    at = 26
    for n in (4, 4, 8 if version == 2 else 4):
        length = int.from_bytes(source[at:at+n], 'big')
        at += n + length
    assert source[at:at+2] == b'\0\1'
    at += 2
    count_width = 4 if version == 2 else 2
    counts = [int.from_bytes(source[at+i*count_width:at+(i+1)*count_width], 'big') for i in range(height*channels)]
    at += count_width * len(counts)
    planes = [bytearray() for _ in range(channels)]
    for row, count in enumerate(counts):
        packed = source[at:at+count]
        assert len(packed) == count
        at += count
        out = bytearray()
        index = 0
        while index < len(packed):
            control = packed[index]
            index += 1
            if control <= 127:
                count = control + 1
                assert index + count <= len(packed)
                out.extend(packed[index:index+count])
                index += count
            elif control != 128:
                assert index < len(packed)
                out.extend([packed[index]] * (257-control))
                index += 1
            assert len(out) <= width
        assert len(out) == width
        planes[row // height].extend(out)
    assert [bytes(plane).hex() for plane in planes] == model['composite'], case['case']
    print(f"{case['case']}: {channels} planes and {width*height} pixels matched")
