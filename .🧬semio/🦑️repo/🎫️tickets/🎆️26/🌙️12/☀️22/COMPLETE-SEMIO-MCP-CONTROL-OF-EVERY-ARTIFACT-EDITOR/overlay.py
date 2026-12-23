#!/usr/bin/env python3
"""🧅️ Builds the overlay of the frozen sources from as-of.json: every file other machines changed after that moment gets its version of that moment with our edits merged in.
python3 overlay.py → 🗑️generated/shared/overlay/<sha1 of the path>, overlay.json (path → content file, or null for a file that did not exist then), and a list of the paths to merge by hand."""
import collections, concurrent.futures, glob, hashlib, json, os, runpy, sys
ROOT = '/Users/ueli/Documents/semio'; os.chdir(ROOT); T = os.path.dirname(os.path.abspath(__file__)); S = f'{T}/🗑️generated/shared'; OUT = f'{S}/overlay'; os.makedirs(OUT, exist_ok=True)
fetch = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch'); import threading; local = threading.local(); blob, read = fetch['blob'], fetch['read']; sha = lambda b: hashlib.sha256(b).hexdigest()
late = json.load(open(f'{S}/as-of.json', encoding='utf8')); start = int(sys.argv[1]) if len(sys.argv) > 1 else 1797947700000
FORCE = ('🎨️styling/🔤️tokens/🦀️.rs',)
lost = collections.defaultdict(list)
for folder in sorted(os.listdir('.cache/f/lost')):
    if not folder[:13].isdigit() or int(folder[:13]) < start: continue
    j = json.loads(read(f'.cache/f/lost/{folder}/.lost.json') or b'{}')
    if j.get('path') in late: lost[j['path']].append(f"{'.cache/f/lost'}/{folder}/{j['name']}")
published = {p: {v[2] for v in rows} | {late[p]['then'], late[p]['now'], late[p]['base']} for p, rows in fetch['histories'](lambda p: p in lost).items()}
def distance(a, b):
    a, b = collections.Counter(a.splitlines()), collections.Counter(b.splitlines()); return sum(((a - b) + (b - a)).values())
def merge(*all):
    if not hasattr(local, 'merge'): local.merge = fetch['merger']()
    return local.merge(*all)
def build(path):
    e = late[path]; then = blob(e['then'])
    if then is None and e['base']: then = blob(e['base'])
    if then is None:
        import subprocess
        r = subprocess.run(['git', 'show', f'f7277870b18d:{path}'], capture_output=True); then = r.stdout if r.returncode == 0 else None
        if then is None: return path, 'NO VERSION' if e['known'] else 'new then', read(path) if e['known'] else None
    live, now = read(path), blob(e['now']) if e['now'] else None
    if path.endswith(FORCE) or path.endswith('.lock'): return path, 'version of then', then
    if live is not None and now is not None and live != now and sha(live) != e['then']:
        both = merge(path, then, live, now)
        if both is not None: return path, 'ours merged' if both != then else 'version of then', both
    for copy in lost.get(path, [])[:1]:
        data = read(copy)
        if data is not None and sha(data) not in published.get(path, set()):
            base = min((b for b in [then, *map(blob, sorted(published.get(path, set()) - {None, e['then']}))] if b), key=lambda b: distance(b, data))
            if base == then: return path, 'our copy of then', data
            both = merge(path, then, data, base)
            return path, 'our copy carried back' if both is not None else 'BY HAND', then if both is None else both
    return path, 'version of then' if live is None or live == now or sha(live) == e['then'] else 'BY HAND', then
index, count = {}, collections.Counter()
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    for path, how, data in pool.map(build, sorted(late)):
        count[how] += 1; key = hashlib.sha1(path.encode()).hexdigest(); index[path] = key if data is not None else None
        if data is not None: open(f'{OUT}/{key}', 'wb').write(data)
        if how in ('BY HAND', 'NO VERSION'): print(how, late[path]['origin'], path)
index = {p: k for p, k in index.items() if k and '🀄️wfc/' not in p and '🏗️fem/' not in p}
for path, key in json.load(open(f'{T}/overlay-by-hand/paths.json', encoding='utf8')).items():
    index[path] = key
    if key: open(f'{OUT}/{key}', 'wb').write(read(f'{T}/overlay-by-hand/{key}'))
json.dump(index, open(f'{S}/overlay.json', 'w', encoding='utf8'), ensure_ascii=False); print(dict(count))
