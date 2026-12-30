from pathlib import Path
import zlib

fixture = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/zlib-turns.txt')
cases = 0
for line in fixture.read_text().splitlines():
    name, stream, plain, outcome = line.split('|')
    raw = bytes.fromhex(stream)
    try:
        decoded = zlib.decompress(raw)
        assert outcome == 'ok' and decoded.hex() == plain, name
    except zlib.error:
        assert outcome == 'checksum', name
    cases += 1
print(f'{cases} zlib fixtures matched system zlib')
