#!/usr/bin/env python3
"""🩹️ The compile corrections of live-next, one replacement each with its reason: python3 apply.py --root <tree> [--check]; safe to run twice.
Entries of changes.json: path, old, new, why, count (how often old stands there, 1 if absent). An anchor that has moved is reported, never forced; the exit code is then 1."""
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__)); root = sys.argv[sys.argv.index('--root') + 1]; check = '--check' in sys.argv
if not check and os.path.realpath(root).endswith('/live-next'): __import__('subprocess').run([sys.executable, os.path.dirname(here) + '/next-may-write.py', '--wait', '300'], check=True)
state = {'applied': 0, 'to apply': 0, 'MOVED': 0}
for c in json.load(open(here + '/changes.json', encoding='utf8')):
    file = os.path.join(root, c['path']); text = open(file, encoding='utf8').read() if os.path.exists(file) else ''; there = text.replace(c['new'], '').count(c['old']) if c['new'] else text.count(c['old'])
    if there == c.get('count', 1):
        state['to apply'] += 1; mark = '\0'
        if not check:
            text = text.replace(c['new'], mark).replace(c['old'], c['new']).replace(mark, c['new']) if c['new'] else text.replace(c['old'], '')
            open(file + '.new', 'w', encoding='utf8').write(text); os.replace(file + '.new', file)
    elif there == 0 and (c['new'] in text if c['new'] else text): state['applied'] += 1
    else: state['MOVED'] += 1; print('MOVED', there, 'times', c['path'], repr(c['old'][:120]))
print(state); sys.exit(bool(state['MOVED']))
