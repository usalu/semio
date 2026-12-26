#!/usr/bin/env python3
"""📥️ Puts the staged files into live-next and takes the deleted ones out: python3 next-place.py [--check]. Every file must still have the text it was staged against; one that has changed is left alone and named (stage again). What was replaced is kept in 🗑️generated/live-tree/stage-before. Never touches live."""
import hashlib, os, shutil, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'; check = '--check' in sys.argv
if not check: subprocess.run([sys.executable, T + '/next-may-write.py', '--wait', '300'], check=True)
digest = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else '-'; placed, gone, left = 0, 0, []
for l in open(T + '/live-tree/stage.tsv', encoding='utf8'):
    state, _, _, _, theirs, ours, _, p = l.rstrip('\n').split('\t'); staged = f'{G}/stage/files/{p}'
    if state != 'deleted' and not os.path.isfile(staged): continue
    if digest(N + p) != ours: left.append((state, p)); continue
    placed += state != 'deleted'; gone += state == 'deleted'
    if check: continue
    if ours != '-': os.makedirs(os.path.dirname(f'{G}/stage-before/{p}'), exist_ok=True); shutil.copyfile(N + p, f'{G}/stage-before/{p}')
    if state == 'deleted': os.unlink(N + p); continue
    os.makedirs(os.path.dirname(N + p), exist_ok=True); shutil.copyfile(staged, N + p + '.incoming'); os.replace(N + p + '.incoming', N + p)
print(placed, 'to place,' if check else 'placed,', gone, 'to take out,' if check else 'taken out,', len(left), 'left alone because they changed since'); print(*left, sep='\n'); sys.exit(bool(left))
