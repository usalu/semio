#!/usr/bin/env python3
"""↩️ Takes placed files back out of live-next that next-held-groups.tsv names or that were published before 22 December 14:55: python3 next-take-back.py [--check]. A replaced file gets its earlier text from stage-before, a new one goes, a deleted one returns; only where live-next still has the placed text."""
import hashlib, os, pickle, shutil, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'; check = '--check' in sys.argv
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; held = tuple(l.split('\t')[0] for l in open(T + '/next-held-groups.tsv', encoding='utf8') if l.strip()); ms = lambda h: int(h.split('-')[0]); read = lambda p: open(p, 'rb').read() if os.path.isfile(p) else None
for l in open(T + '/live-tree/stage-placed-1240.tsv', encoding='utf8'):
    state, _, _, who, theirs, ours, _, p = l.rstrip('\n').split('\t')
    if state in ('held', 'no base', 'ours has it'): continue
    when = max([ms(h) for h, op, s, _ in E[p] if (op != 'put' if state == 'deleted' else s == theirs)] or [0])
    if not p.startswith(held) and when >= 1797947700000: continue
    before, now, placed = read(f'{G}/stage-before/{p}'), read(N + p), read(f'{G}/stage/files/{p}')
    if state != 'deleted' and hashlib.sha256(now or b'').hexdigest() != theirs and now != placed: print('LEFT ALONE, changed since', p); continue
    print('back' if before is not None else 'out', state, who, p)
    if check: continue
    if before is None: os.unlink(N + p)
    else: os.makedirs(os.path.dirname(N + p), exist_ok=True); shutil.copyfile(f'{G}/stage-before/{p}', N + p)
