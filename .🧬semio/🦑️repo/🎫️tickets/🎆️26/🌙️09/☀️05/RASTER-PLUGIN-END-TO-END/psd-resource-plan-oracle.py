from pathlib import Path
import struct

source = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/resource-records.txt')
for line in source.read_text().splitlines():
    name, version, raw, maximum, status, expected = line.split('|')
    data = bytes.fromhex(raw)
    position = 0
    rows = []
    def take(n):
        global position
        if position + n > len(data):
            raise EOFError()
        chunk = data[position:position + n]
        position += n
        return chunk
    try:
        while position < len(data):
            if len(rows) >= int(maximum):
                raise OverflowError()
            take(4)
            ident = struct.unpack('>H', take(2))[0]
            length = take(1)[0]
            label = take(length)
            take((length + 1) & 1)
            size = struct.unpack('>I', take(4))[0]
            body = take(size)
            take(min(size & 1, len(data) - position))
            rows.append((ident, label.hex(), body.hex()))
        actual = 'ok'
    except EOFError:
        actual = 'truncated'
    except OverflowError:
        actual = 'limit'
    encoded = ','.join(f'{ident}:{label}:{body}' for ident, label, body in rows) or '-'
    assert (actual, encoded) == (status, expected), name
    if actual == 'ok':
        plan = dict(count=len(rows), nameBytes=sum(len(row[1]) // 2 for row in rows), dataBytes=sum(len(row[2]) // 2 for row in rows))
        assert all(isinstance(value, int) and value >= 0 for value in plan.values())
print('independent struct oracle: 16 resource cases passed')
