from pathlib import Path
import struct

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/resource-records.txt')
cases = 0
for line in path.read_text().splitlines():
    name, version, raw, maximum, expected, records = line.split('|')
    data = bytes.fromhex(raw); pos = 0; found = []; status = 'ok'
    try:
        while pos < len(data):
            if len(found) >= int(maximum): status = 'limit'; break
            signature, ident, size = struct.unpack_from('>4sHB', data, pos); pos += 7
            if size > len(data) - pos: raise ValueError()
            title = data[pos:pos + size]; pos += size
            pad = (size + 1) & 1
            if pad > len(data) - pos: raise ValueError()
            pos += pad
            length = struct.unpack_from('>I', data, pos)[0]; pos += 4
            if length > len(data) - pos: raise ValueError()
            payload = data[pos:pos + length]; pos += length
            pos += min(length & 1, len(data) - pos)
            assert signature == b'8BIM'
            found.append(f'{ident}:{title.hex()}:{payload.hex()}')
    except (struct.error, ValueError):
        status = 'truncated'
    assert status == expected, (name, status, expected)
    assert (','.join(found) or '-') == records, name
    assert version in ('1', '2')
    cases += 1
print(f'{cases} PSD/PSB resource cases matched struct oracle')
