"""🙌️ Lists the overlay's paths that need a merge by hand and where our own edit is: python3 by-hand.py"""
import glob, hashlib, json, os, runpy, subprocess, tempfile, collections
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); S = T + '/🗑️generated/shared/'
f = runpy.run_path(T + '/fetch-missing.py', run_name='x'); a = json.load(open(S + 'as-of.json')); o = json.load(open(S + 'overlay.json')); hand = json.load(open(T + '/overlay-by-hand/paths.json'))
kept = set(open(T + '/kept-files.txt', encoding='utf8').read().split('\n'))
lost = collections.defaultdict(list)
for d in sorted(os.listdir('.cache/f/lost')):
    try: j = json.load(open(f'.cache/f/lost/{d}/.lost.json'))
    except (OSError, ValueError): continue
    if d[:13] >= '1797947700000': lost[j['path']].append((d, j['sha256']))
paths = [p for p in kept if p in a and p in o and p not in hand and '🀄️wfc/' not in p and '🏗️fem/' not in p]
H = f['histories'](lambda p: p in paths)
for p in sorted(paths):
    then, now = a[p]['then'], a[p]['now']; over = hashlib.sha256(open(S + 'overlay/' + o[p], 'rb').read()).hexdigest()
    pub = {v[2] for v in H.get(p, [])} | {then, now}; live = hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.exists(p) else None
    print('PLAIN' if over in (then, a[p]['base']) else 'ours ', 'live-own' if live not in pub else 'live-pub', [d for d, s in lost[p] if s not in pub][-2:], p)
