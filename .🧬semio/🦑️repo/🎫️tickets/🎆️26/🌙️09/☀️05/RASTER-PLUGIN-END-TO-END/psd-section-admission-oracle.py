from pathlib import Path
import struct

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/section-admission.txt')
count = 0
for line in path.read_text().splitlines():
    name, version, raw, expected = line.split('|')
    data = bytes.fromhex(raw)
    status = 'header'
    try:
        header = struct.unpack_from('>4sH6sHIIHH', data)
        assert header[0] == b'8BPS' and header[1] == int(version)
        pos = 26
        spans = []
        for stage, fmt in [('colour', '>I'), ('resources', '>I'), ('layer', '>Q' if version == '2' else '>I')]:
            status = stage
            width = struct.calcsize(fmt)
            length = struct.unpack_from(fmt, data, pos)[0]
            pos += width
            if length > len(data) - pos: raise ValueError('truncated section')
            spans.append(data[pos:pos + length])
            pos += length
        spans.append(data[pos:])
        status = 'ok'
        assert spans == [b'ab', b'cde', b'fghi', b'xyz']
    except (struct.error, ValueError):
        pass
    assert status == expected, (name, status, expected)
    count += 1
print(f'{count} PSD/PSB section vectors matched struct oracle')
