#!/usr/bin/env python3
"""🪞️ Builds .cache/live-tree/view, a link-free copy of live-next's sources with the staged files in and the deleted ones out, for static checks before anything goes into live-next: python3 stage-view.py. APFS clones, only changed files are touched after the first run."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import os, shutil, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); os.chdir('/Users/ueli/Documents/semio'); V = '.cache/live-tree/view'; S = T + '/🗑️generated/live-tree/stage/files'
subprocess.run([sys.executable, T + '/live-snapshot.py', '.cache/native-mcp/live-next', V], check=True); n = 0
for r, _, names in os.walk(S):
    for f in names: p = os.path.relpath(f'{r}/{f}', S); os.makedirs(os.path.dirname(f'{V}/{p}') or V, exist_ok=True); shutil.copyfile(f'{r}/{f}', f'{V}/{p}'); n += 1
gone = [l.rstrip('\n').split('\t')[-1] for l in open(T + '/live-tree/stage.tsv', encoding='utf8') if l.startswith('deleted\t')]
for p in gone:
    if os.path.exists(f'{V}/{p}'): os.unlink(f'{V}/{p}')
print(n, 'staged files in,', len(gone), 'deleted files out')
