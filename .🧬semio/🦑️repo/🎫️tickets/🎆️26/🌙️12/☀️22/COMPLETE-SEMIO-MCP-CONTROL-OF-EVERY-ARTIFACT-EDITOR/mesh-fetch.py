#!/usr/bin/env python3
"""📡️ Looks for files that live references but no journal has on the other machines, with the read-only mesh verb `read`: python3 mesh-fetch.py [--origins=g1-m10,…]. Stores what it finds under 🗑️generated/live-tree/mesh/<origin>/ and prints who has which content; writes nothing into live."""
import base64, collections, concurrent.futures as cf, glob, hashlib, json, os, re, subprocess, sys
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'
own = json.load(open('.cache/f/machine.json'))['originId']
origins = next((a[10:].split(',') for a in sys.argv if a.startswith('--origins=')), [f'g1-m{n:02}' for n in range(1, 23)] + ['g1-server'])
decode = lambda t: re.sub(r'\\u\{([0-9a-fA-F]+)\}', lambda m: chr(int(m[1], 16)), t)
wanted = collections.defaultdict(list)
for f in glob.glob(f'{G}/missing-*.tsv'):
    for l in open(f, encoding='utf8'):
        state, target, source = l.rstrip('\n').split('\t'); target = decode(target)
        if state != 'missing' or not source.endswith('.rs') or any(x in source for x in ('🦑️repo', '🏃️process')) or '…' in target or target.endswith('literal') or '\\' in target or os.path.exists(target): continue
        wanted[target].append(source)
paths = sorted(wanted); found = collections.defaultdict(lambda: collections.defaultdict(list)); request = json.dumps({'paths': paths}, ensure_ascii=False)
def ask(origin):
    try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'read', '--input=-', '--language=en'], input=request, capture_output=True, text=True, timeout=50)
    except subprocess.TimeoutExpired: return origin, 'timeout', []
    try: return origin, 'ok', json.loads(r.stdout)['result']['rows']
    except (ValueError, KeyError): return origin, (r.stderr or r.stdout).strip().splitlines()[:1], []
with cf.ThreadPoolExecutor(2) as pool:
    for origin, state, rows in pool.map(ask, [o for o in origins if o != own]):
        have = [r for r in rows if 'base64' in r]; print(origin, state if state != 'ok' else f'{len(have)} of {len(paths)}', flush=True)
        for r in have:
            data = base64.b64decode(r['base64'])
            if hashlib.sha256(data).hexdigest() != r['sha256']: continue
            out = f"{G}/mesh/{r['sha256'][:12]}"; os.makedirs(f'{G}/mesh', exist_ok=True); open(out, 'wb').write(data); found[r['path']][r['sha256'][:12]].append((origin, r['mtimeMs']))
json.dump({p: {s: o for s, o in v.items()} for p, v in found.items()}, open(f'{G}/mesh/found.json', 'w'), ensure_ascii=False, indent=1)
for p in paths: print({s: [o for o, _ in v] for s, v in found[p].items()} or 'nowhere', len(wanted[p]), p[-130:])
