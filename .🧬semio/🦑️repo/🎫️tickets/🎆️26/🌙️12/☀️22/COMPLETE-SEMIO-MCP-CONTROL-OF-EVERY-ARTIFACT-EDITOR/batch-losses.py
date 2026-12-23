#!/usr/bin/env python3
"""🌊️ Files of one publication that an older version replaced afterwards: python3 batch-losses.py <origin> <from ms> <to ms> [part of path] [--fix]
A path counts when the live content equals a version older than the publication (or the last commit) and nobody wrote new content since."""
import hashlib, os, runpy, subprocess, sys
T = os.path.dirname(os.path.abspath(__file__)); os.chdir('/Users/ueli/Documents/semio'); fetch = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch'); sha = lambda b: hashlib.sha256(b).hexdigest()
origin, a, b = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); part = next((x for x in sys.argv[4:] if x != '--fix'), ''); at = lambda v: int(v[0].split('-')[0])
for path, versions in sorted(fetch['histories'](lambda p: part in p).items()):
    mine = [i for i, v in enumerate(versions) if v[0].endswith('-' + origin) and a <= at(v) <= b and v[1] == 'put']
    if not mine: continue
    i = mine[-1]; good = versions[i][2]; live = fetch['read'](path); now = sha(live) if live is not None else None
    if now == good: continue
    r = subprocess.run(['git', 'show', f'f7277870b18d:{path}'], capture_output=True); old = {v[2] for v in versions[:i]} | {versions[i][3]}; later = [v for v in versions[i + 1:] if v[2] not in old and v[2] != good]
    seen = {v[2] for v in versions[i + 1:]}; first = versions[i + 1][2] if len(versions) > i + 1 else None
    kind = 'ABSENT' if now is None else 'REVERTED' if now in old or (first == now and len(set(v[2] for v in versions[i + 1:]) - {good}) == 1) else 'CHANGED LATER'
    print(kind, len(live or b''), '->', len(fetch['blob'](good) or b''), path[-170:], [(v[0][:13], v[0].split('-', 2)[2], (v[2] or '')[:6]) for v in versions[i + 1:]][:3])
    if '--fix' in sys.argv and kind != 'CHANGED LATER':
        os.makedirs(os.path.dirname(path), exist_ok=True); open(path, 'wb').write(fetch['blob'](good)); open(f'{T}/kept-files.txt', 'a', encoding='utf8').write(path + '\n')
