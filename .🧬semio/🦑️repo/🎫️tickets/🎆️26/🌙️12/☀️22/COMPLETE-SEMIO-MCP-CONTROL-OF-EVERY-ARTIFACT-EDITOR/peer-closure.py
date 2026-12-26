#!/usr/bin/env python3
"""🧲️ Reads from one machine every file that staged files of one folder mount, include or depend on and that neither the stage nor live-next has, and follows those files in turn: python3 peer-closure.py <machine> '<path prefix>'. Read-only on the mesh; copies land in peer-read/<machine>, the list in peer-closure.txt."""
import os, re, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; N = '/Users/ueli/Documents/semio/.cache/native-mcp/live-next'; M, prefix = sys.argv[1:3]
rows = [l.rstrip('\n').split('\t') for l in open(T + '/live-tree/stage.tsv', encoding='utf8')]; staged = {r[7] for r in rows if r[0] not in ('deleted', 'ours has it', 'held')}
text = lambda p: next((b for b in (f'{G}/stage/files/{p}', f'{G}/peer-read/{M}/{p}') if os.path.isfile(b)), None)
todo = [p for p in staged if p.startswith(prefix)]; got, absent, seen = [], [], set()
while todo:
    want = []
    for p in todo:
        f = text(p)
        if not f or not p.endswith(('.rs', 'Cargo.toml')): continue
        t = open(f, encoding='utf8', errors='replace').read(); d = os.path.dirname(p); refs = []
        if p.endswith('Cargo.toml'): refs = [m if m.endswith('.rs') else m + '/Cargo.toml' for m in re.findall(r'path = "([^"]+)"', t)]
        else: refs = re.findall(r'(?:#\[path = |include(?:_str|_bytes)?!\(\s*)"([^"]+)"', t)
        for q in (os.path.normpath(f'{d}/{m}') for m in refs):
            if q not in seen and q not in staged and not os.path.exists(f'{N}/{q}'): seen.add(q); want.append(q)
    for i in range(0, len(want), 25): subprocess.run([sys.executable, T + '/peer-read.py', M], input='\n'.join(want[i:i + 25]) + '\n', text=True, capture_output=True)
    have = [q for q in want if os.path.isfile(f'{G}/peer-read/{M}/{q}')]; got += have; absent += [q for q in want if q not in have]; print('round', len(want), 'wanted', len(have), 'read', flush=True); todo = have
open(G + '/peer-closure.txt', 'w', encoding='utf8').write('\n'.join(got) + '\n'); print(len(got), 'read'); [print('NOWHERE', q) for q in absent]
