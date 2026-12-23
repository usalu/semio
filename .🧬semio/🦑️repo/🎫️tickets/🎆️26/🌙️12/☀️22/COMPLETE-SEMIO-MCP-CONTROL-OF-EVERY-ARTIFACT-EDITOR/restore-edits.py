#!/usr/bin/env python3
"""🧩️ Finds edits of this machine that a newer version of another machine replaced and merges them back by lines or words: python3 restore-edits.py <since epoch> [--fix]
Only the last replaced version of each path counts; whatever does not fit is listed with the lost words."""
import json, os, re, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); source = open(f'{here}/keep-edits.py', encoding='utf8').read()
since = float(sys.argv[1]); fix = '--fix' in sys.argv; sys.argv = sys.argv[:1]
guard = {}; exec(compile(source[:source.index('while True:')], 'keep-edits', 'exec'), guard); LOST, BASE = guard['LOST'], guard['BASE']
last = {}
for d in os.listdir(LOST):
    m = f'{LOST}/{d}/.lost.json'
    if not os.path.exists(m) or os.path.getmtime(m) < since: continue
    j = json.load(open(m, encoding='utf8')); p = j['path']
    if '🎫️tickets' in p or p.endswith('Cargo.lock') or not os.path.exists(p): continue
    if p not in last or last[p][0] < j['hlc']: last[p] = (j['hlc'], j['origin'], f"{LOST}/{d}/{j['name']}", j['sha256'])
words = lambda b: set(re.findall(rb'\w+', b))
for p, (hlc, origin, copy, sha) in sorted(last.items()):
    ours = open(copy, 'rb').read(); now = open(p, 'rb').read(); base = (guard['bases'](p, hlc, sha) or [b''])[0]
    if ours == now or ours == base: continue
    both = guard['merged'](p, now, ours, hlc, sha)
    if both == now: continue
    lost = sorted(w.decode() for w in words(ours) - words(base) - words(now))
    print('MERGED ' if both else 'BY HAND', origin, p, '' if both else copy, lost[:14], flush=True)
    if both and fix: open(p, 'wb').write(both)
