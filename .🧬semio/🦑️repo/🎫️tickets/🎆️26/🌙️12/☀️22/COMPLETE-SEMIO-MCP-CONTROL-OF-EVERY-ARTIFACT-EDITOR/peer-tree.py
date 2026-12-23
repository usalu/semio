#!/usr/bin/env python3
"""🌲️ Reads folders of another machine's worktree with the read-only mesh verbs and compares them with live: python3 peer-tree.py <origin> <folder>… Stores every file whose size or content differs under 🗑️generated/live-tree/peer/<origin>/ and prints a summary; writes nothing into live."""
import base64, concurrent.futures as cf, hashlib, json, os, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'; origin, roots = sys.argv[1], sys.argv[2:]
SKIP = {'node_modules', 'target', '🤖️generated'}
def call(verb, request):
    """📞️ One mesh call, tried up to five times: a partial answer must never look like missing files."""
    for attempt in range(5):
        r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, verb, '--input=-', '--language=en'], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, timeout=120)
        try: return json.loads(r.stdout)['result']['rows']
        except (ValueError, KeyError): time.sleep(3)
    raise SystemExit(f'incomplete: {verb} failed five times, nothing is concluded')
chunks = lambda rows, n: [rows[i:i + n] for i in range(0, len(rows), n)]
files, level = {}, list(roots)
with cf.ThreadPoolExecutor(2) as pool:
    while level:
        following = []
        for rows in pool.map(lambda c: call('listing', {'dirs': c}), chunks(level, 100)):
            for row in rows:
                for name, kind, size, at in row.get('entries', []):
                    p = f"{row['dir']}/{name}"
                    if kind == 'd': following += [p] if name not in SKIP else []
                    elif kind == 'f': files[p] = (size, at)
        level = following
    text = lambda p: p.endswith(('.rs', '.toml', '.json', '.ts', '.tsx', '.wit', '.proto', '.graphql', '.tsv'))
    wanted = [p for p, (size, _) in files.items() if text(p) and size < 2_000_000 and not p.endswith('Cargo.lock') and not (os.path.isfile(p) and os.path.getsize(p) == size)]
    same_size = [p for p in files if text(p) and p not in set(wanted) and p.endswith('.rs')]
    print(len(files), 'files,', len(wanted), 'differ in size or are absent here,', len(same_size), 'same size', file=sys.stderr, flush=True)
    out = f'{G}/peer/{origin}'; count = 0
    for rows in pool.map(lambda c: call('read', {'paths': c}), chunks(wanted, 40)):
        for r in rows:
            if 'base64' not in r: continue
            data = base64.b64decode(r['base64'])
            if hashlib.sha256(data).hexdigest() != r['sha256']: print('damaged', r['path']); continue
            os.makedirs(f"{out}/{os.path.dirname(r['path'])}", exist_ok=True); open(f"{out}/{r['path']}", 'wb').write(data); count += 1
            print('absent' if not os.path.exists(r['path']) else 'differs', len(data), os.path.getsize(r['path']) if os.path.exists(r['path']) else 0, r['path'], sep='\t')
    print(count, 'stored', file=sys.stderr)
for p in os.popen(f"find {' '.join(repr(r) for r in roots)} -type f -name '*.rs'").read().split('\n'):
    if p and p not in files: print('only-live', 0, os.path.getsize(p), p, sep='\t')
