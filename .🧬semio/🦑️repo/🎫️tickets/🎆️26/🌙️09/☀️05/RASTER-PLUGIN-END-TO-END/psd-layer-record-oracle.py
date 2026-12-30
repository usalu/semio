from pathlib import Path
import struct

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/layer-record-preimage.txt')
cases = 0
for line in path.read_text().splitlines():
    name, version, raw, expected, channel_text = line.split('|')
    data = bytes.fromhex(raw); channels = []; status = 'ok'
    try:
        _, _, _, _, count = struct.unpack_from('>iiiiH', data); pos = 18
        if count > 59: status = 'count'
        else:
            for _ in range(count):
                fmt = '>hI' if version == '1' else '>hQ'
                ident, length = struct.unpack_from(fmt, data, pos); pos += struct.calcsize(fmt)
                if any(old == ident for old, _ in channels): status = 'duplicate'; break
                channels.append((ident, length))
            if status == 'ok':
                signature, blend, opacity, clipping, flags, filler, size = struct.unpack_from('>4s4sBBBBI', data, pos); pos += 16
                if signature != b'8BIM': status = 'signature'
                elif size > len(data) - pos: status = 'truncated'
                else: assert data[pos:pos + size] == b'abc'
    except struct.error:
        status = 'truncated'
    assert status == expected, (name, status, expected)
    if status == 'ok': assert (','.join(f'{i}:{n}' for i, n in channels) or '-') == channel_text, name
    cases += 1
print(f'{cases} PSD/PSB layer record vectors matched struct oracle')
