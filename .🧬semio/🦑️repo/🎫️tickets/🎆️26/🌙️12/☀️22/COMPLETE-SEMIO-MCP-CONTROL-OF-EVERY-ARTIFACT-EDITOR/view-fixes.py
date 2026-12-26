#!/usr/bin/env python3
"""🩺️ Corrections that only the merged view needs, where both sides are right alone: python3 view-fixes.py [--check]. Reads live-tree/view-fixes.json (path, old, new, why). An entry whose old text stands once is applied; one already applied is left alone; anything else is reported and ends with 1. Writes the view and rehearsal.tsv."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import json, os, sys
T = os.path.dirname(os.path.realpath(__file__)); V = '/Users/ueli/Documents/semio/.cache/live-tree/view/'; f = T + '/live-tree/rehearsal.tsv'; rows = {l.rstrip('\n').split('\t')[2]: l.rstrip('\n') for l in open(f, encoding='utf8')}; bad = 0
for c in json.load(open(T + '/live-tree/view-fixes.json', encoding='utf8')):
    t = open(V + c['path'], encoding='utf8').read(); n = t.count(c['old']); done = not n and (not c['new'] or c['new'] in t)
    print('done already' if done else 'applied' if n == 1 else f'DOES NOT FIT ({n})', c['path'][-90:]); bad += not done and n != 1
    if n == 1 and '--check' not in sys.argv: open(V + c['path'] + '.new', 'w', encoding='utf8').write(t.replace(c['old'], c['new'])); os.replace(V + c['path'] + '.new', V + c['path']); rows[c['path']] = 'merged\t-\t' + c['path']
if '--check' not in sys.argv: open(f, 'w', encoding='utf8').write(''.join(rows[p] + '\n' for p in sorted(rows)))
sys.exit(bool(bad))
