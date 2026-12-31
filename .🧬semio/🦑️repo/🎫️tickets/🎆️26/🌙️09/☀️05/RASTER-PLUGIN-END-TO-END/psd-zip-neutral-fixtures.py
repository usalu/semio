import zlib
from pathlib import Path

rows = []
width, height = 3, 2
for name, version, method, channels in [('psd-zip-rgb', 1, 2, 3), ('psb-predict-rgba', 2, 3, 4), ('psd-predict-rgb', 1, 3, 3), ('psb-zip-rgba', 2, 2, 4)]:
    planes = [bytes((channel*47 + index*29 + 7) % 256 for index in range(width*height)) for channel in range(channels)]
    raw = b''.join(planes)
    if method == 3:
        predicted = bytearray(raw)
        for channel in range(channels):
            for row in range(height):
                start = (channel*height + row)*width
                for x in range(width-1, 0, -1):
                    predicted[start+x] = (predicted[start+x] - predicted[start+x-1]) % 256
        raw = bytes(predicted)
    encoded = zlib.compress(raw)
    rgba = bytes(value for index in range(width*height) for value in (planes[0][index], planes[1][index], planes[2][index], planes[3][index] if channels == 4 else 255))
    assert zlib.decompress(encoded) == raw
    rows.append('|'.join(map(str, (name, version, method, width, height, channels, encoded.hex(), rgba.hex()))))
path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/zip-owned-cases.txt')
path.write_text('\n'.join(rows)+'\n')
print(f'{len(rows)} PSD/PSB RGB8 ZIP vectors independently encoded and decoded with zlib')
