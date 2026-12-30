import json
import sqlite3

TICK = 262144
OUTPUT = 1064960
ONE_ITEM = 1048576
CELLS = 262144
PART = 65536

def ceildiv(a, b): return (a + b - 1) // b
def compact(value): return json.dumps(value, ensure_ascii=False, separators=(',', ':')).encode()

max_pending = (0, 0, 0)
for width in range(1, 15):
    most = PART * 6 // width
    for total in range(1, CELLS + 1):
        run = ceildiv(total, ceildiv(total, most))
        count = ceildiv(total, run)
        if count > 1:
            pending = (count - 1) * ceildiv(run * width, 6)
            max_pending = max(max_pending, (pending, total, width))
assert max_pending[0] == 550521, max_pending
header = dict(sourceRevision=[7] * 32, tiles=['t' + str(i) for i in range(4096)], first=0, count=14043, cells='A' * ceildiv(14043 * 14, 6), contradiction=False, done=True, decided=1, wave=[], undone=[], revision=1, run=1, part=0, parts=0)
lo, hi = 0, TICK
while lo < hi:
    mid = (lo + hi + 1) // 2
    header['tiles'][0] = 'x' + '\"' * mid
    if len(compact(header)) <= TICK - 1024: lo = mid
    else: hi = mid - 1
header['tiles'][0] = 'x' + '\"' * lo
tick_payload = compact(header)
header.update(first=0, count=26215, cells='', part=0, parts=10)
pending = compact(dict(header=header, fragments=[[i, 'A' * ceildiv(26215 * 14, 6)] for i in range(9)]))
header.update(first=0, count=CELLS, cells='A' * ceildiv(CELLS * 14, 6), part=0, parts=0)
result = compact(header)
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE sizes(name TEXT, data BLOB)')
db.executemany('INSERT INTO sizes VALUES (?, ?)', [('tick_payload', tick_payload), ('pending', pending), ('result', result)])
sizes = dict(db.execute('SELECT name, length(data) FROM sizes'))
assert sizes['tick_payload'] <= TICK - 1024
assert sizes['pending'] < ONE_ITEM and sizes['result'] < ONE_ITEM
assert sizes['pending'] < OUTPUT and sizes['result'] < OUTPUT
print('SQLite JSON bound sample:', sizes, 'max pending cell characters:', max_pending)
