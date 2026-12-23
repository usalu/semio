#!/usr/bin/env python3
"""🚚️ Overlays the published files the replica here still queues: python3 apply-waiting.py snapshot|live [--hours=30] [--dry-run]. Only files whose text here is an older published version or absent, and whose newest version is younger than --hours, so texts restored on purpose stay. `snapshot` writes .cache/live-tree/src, `live` the shared tree (use it only for a set that compiled in the snapshot; it takes exactly the files listed in waiting.json then). Hash checked; files with content of our own are listed, never replaced."""
import collections, concurrent.futures as cf, hashlib, json, os, pickle, sys, time
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'; where = sys.argv[1]; OUT = {'snapshot': '.cache/live-tree/src/', 'live': ''}[where]
hours = float(next((a[8:] for a in sys.argv if a.startswith('--hours=')), 30)); dry = '--dry-run' in sys.argv; young = (time.time() - hours * 3600) * 1000
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
def put(p, digest, target):
    data = open(f'/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}', 'rb').read(); assert hashlib.sha256(data).hexdigest() == digest, p
    os.makedirs(os.path.dirname(target) or '.', exist_ok=True); open(target + '.incoming', 'wb').write(data); os.replace(target + '.incoming', target)
if where == 'live':
    done, go = 0, []
    for p, digest, before in json.load(open(f'{G}/waiting.json')):
        now = sha(p)
        if now == digest: continue
        if now != before: print('changed meanwhile, left alone', p); continue
        go.append((p, digest)); done += 1
    if not dry:
        with cf.ThreadPoolExecutor(12) as pool: list(pool.map(lambda t: put(t[0], t[1], t[0]), go))
    print(done, 'files', 'would be placed' if dry else 'placed'); sys.exit()
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']; taken, own, count = [], [], collections.Counter()
for p, versions in entries.items():
    if not p.startswith(('✏️s/', '🌎️hub/', '🧰️framework/', '.cargo/')) and p not in ('Cargo.toml', 'Cargo.lock'): continue
    h, operation, digest, _ = max(versions)
    if operation != 'put' or int(h.split('-')[0]) < young: continue
    here = sha(p)
    if here == digest: continue
    if p != 'Cargo.lock' and here is not None and here not in {v for _, _, s, b in versions for v in (s, b)}: own.append((h.split('-', 2)[2], p)); continue
    taken.append((p, digest, here)); count['/'.join(p.split('/')[:5])] += 1
if not dry:
    with cf.ThreadPoolExecutor(12) as pool: list(pool.map(lambda t: put(t[0], t[1], OUT + t[0]), taken))
if not dry: json.dump(taken, open(f'{G}/waiting.json', 'w'), ensure_ascii=False); open(f'{G}/waiting-own.txt', 'w').writelines(f'{o}\t{p}\n' for o, p in own)
print(len(taken), 'files', 'would be taken' if dry else 'taken', '| own content against a newer version:', len(own)); print(count.most_common(6))
