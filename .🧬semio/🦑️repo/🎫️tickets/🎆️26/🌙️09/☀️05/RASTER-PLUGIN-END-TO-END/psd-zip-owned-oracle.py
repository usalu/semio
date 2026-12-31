import zlib
from pathlib import Path

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/zip-owned-cases.txt')
for line in path.read_text().splitlines():
    name, version, method, width, height, channels, packed, expected = line.split('|')
    width, height, channels, method = int(width), int(height), int(channels), int(method)
    payload = bytes.fromhex(packed)
    inflater = zlib.decompressobj()
    raw = bytearray(inflater.decompress(payload) + inflater.flush())
    assert inflater.eof and not inflater.unused_data and not inflater.unconsumed_tail
    assert len(raw) == width * height * channels
    if method == 3:
        for channel in range(channels):
            for row in range(height):
                start = (channel * height + row) * width
                for x in range(1, width):
                    raw[start+x] = (raw[start+x] + raw[start+x-1]) % 256
    size = width * height
    rgba = bytes(value for index in range(size) for value in (raw[index], raw[size+index], raw[2*size+index], raw[3*size+index] if channels == 4 else 255))
    assert rgba.hex() == expected, name
    damaged = bytearray(payload); damaged[-1] ^= 1
    try: zlib.decompress(damaged)
    except zlib.error: pass
    else: raise AssertionError(f'{name}: damaged checksum accepted')
    truncated = zlib.decompressobj(); truncated.decompress(payload[:-1]); assert not truncated.eof
    extra = zlib.decompressobj(); extra.decompress(payload + b'\0'); assert extra.eof and extra.unused_data == b'\0'
    print(f'{name}: {size} pixels and checksum/trailing boundaries matched zlib')
