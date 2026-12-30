from pathlib import Path
import struct

path = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rle-row-extents.txt')
cases = 0
for line in path.read_text().splitlines():
    name, version, raw, rows, row_bytes, available, scope, expected = line.split('|')
    rows, row_bytes, available = int(rows), int(row_bytes), int(available)
    counts = struct.unpack('>' + str(rows) + ('H' if version == '1' else 'I'), bytes.fromhex(raw))
    length = sum(counts)
    bad = any(count * 64 < row_bytes for count in counts)
    result = ('extent' if scope == 'composite' and length > available else
              'row' if bad else 'extent' if length > available else str(length))
    assert result == expected, (name, result, expected)
    cases += 1
print(f'{cases} PSD/PSB row extent vectors matched struct oracle')
