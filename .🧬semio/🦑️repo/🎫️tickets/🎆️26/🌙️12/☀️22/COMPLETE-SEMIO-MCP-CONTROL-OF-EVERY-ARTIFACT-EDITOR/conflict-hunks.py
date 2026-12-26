#!/usr/bin/env python3
"""⚔️ Prints the conflicts of staged files short: python3 conflict-hunks.py <part of a path>… [--width=n]. Per conflict the lines ours and theirs changed against the base; equal lines are left out."""
import os, sys
C = os.path.dirname(os.path.realpath(__file__)) + '/🗑️generated/live-tree/stage/conflicts'; w = next((int(a[8:]) for a in sys.argv if a.startswith('--width=')), 200); parts = [a for a in sys.argv[1:] if not a.startswith('--')]
for d, _, fs in os.walk(C):
    for f in fs:
        p = os.path.relpath(f'{d}/{f}', C)
        if not any(x in p for x in parts): continue
        side, hunk, n = None, {}, 0; print('#####', p[-100:])
        for l in open(f'{d}/{f}', encoding='utf8', errors='replace').read().split('\n'):
            if l.startswith('<<<<<<< '): side, hunk = 'o', {'o': [], 'b': [], 't': []}; n += 1
            elif l.startswith('||||||| ') and side: side = 'b'
            elif l == '=======' and side: side = 't'
            elif l.startswith('>>>>>>> ') and side:
                print(f'-- {n}: ours {len(hunk["o"])}, base {len(hunk["b"])}, theirs {len(hunk["t"])}')
                for k in 'ot':
                    for x in [x for x in hunk[k] if x not in hunk['b'] and x not in hunk['t' if k == 'o' else 'o'] and x.strip()][:9]: print('  ' + ('O' if k == 'o' else 'T'), x.strip()[:w])
                side = None
            elif side: hunk[side].append(l)
