"""Asks once, read only: did any of the paths that g1-server published without a base on 22 Dec 05:45 have an earlier row of any origin?
Usage: python3 -I dec22-0545-query.py <store root> [max MiB, default 2000] [max seconds, default 1800]
Prints counts and path, hlc, operation only; reads no blobs. Run it when the machines are off, by somebody who may read the store. Exit 3: a limit was reached or a file was unreadable, so "none" proves nothing."""
import json, os, sys, time
root, mib, seconds = sys.argv[1], int((sys.argv[2:3] or ['2000'])[0]), int((sys.argv[3:4] or ['1800'])[0])
WHO, FROM, TO = 'g1-server', 1797914702000, 1797914715000
origins, started, read, unread, bad = os.path.join(root, 'v1', 'origins'), time.time(), 0, [], 0
def rows(origin, names):
    global read, bad
    folder = os.path.join(origins, origin, 'segments')
    for name in names:
        if read > mib << 20 or time.time() - started > seconds: unread.append(f'{origin}/{name}'); continue
        try: data = open(os.path.join(folder, name), 'rb').read()
        except OSError: unread.append(f'{origin}/{name}'); continue
        read += len(data)
        for line in data.splitlines():
            try: row = json.loads(line); int(row['hlc'].split('-')[0]); row['path']
            except Exception: bad += 1; continue
            yield row
def names(origin):
    try: return sorted(n for n in os.listdir(os.path.join(origins, origin, 'segments')) if n.endswith('.jsonl'))
    except OSError: unread.append(origin); return []
at = lambda row: int(row['hlc'].split('-')[0])
asked = {row['path'] for row in rows(WHO, ['000000001492.jsonl', '000000001493.jsonl']) if FROM <= at(row) < TO and row.get('operation') == 'put' and row.get('base') is None}
print('paths without a base in the round:', len(asked), '(98 expected)')
found = {}
for origin in sorted(os.listdir(origins)):
    for row in rows(origin, names(origin)):
        if row['path'] in asked and at(row) < FROM and (row['path'] not in found or row['hlc'] > found[row['path']][0]): found[row['path']] = (row['hlc'], row.get('operation'))
for path, (hlc, operation) in sorted(found.items()): print(operation, hlc, path)
print(f'with an earlier row: {len(found)}; read {read >> 20} MiB in {time.time() - started:.0f} s; unread files {len(unread)}; lines not readable {bad}')
for name in unread[:20]: print('unread:', name)
print('Rows removed by compaction are not seen: compare with a snapshot older than the round before calling it refuted.')
sys.exit(3 if unread or bad or len(asked) != 98 else 0)
