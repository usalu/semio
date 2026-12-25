#!/usr/bin/env python3
"""🛟️ Keeps copies of every source file changed since this session began outside the replicated tree and names files set back to an older kept version: keep.py <store> [--once]. It never writes into the tree."""
import hashlib, json, os, shutil, sys, time
os.chdir('/Users/ueli/Documents/semio'); STORE = sys.argv[1]; SINCE = time.mktime((2026, 12, 24, 17, 40, 0, 0, 0, -1)); SKIP = {'node_modules', 'target', '🗑️generated', '🤖️generated', '.cache', '.git'}
ROOTS = ['✏️s/🔌️plugins/📏️layout', '✏️s/🧑‍💻dev', '🌎️hub/🧩️compositions/📏️layout', '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg', '🧰️framework/🔨️modules', '🧰️framework/🛍️products/💻️os']
index = f'{STORE}/index.json'; os.makedirs(f'{STORE}/blobs', exist_ok=True); kept = json.load(open(index)) if os.path.exists(index) else {}
while True:
    added, back = 0, []
    for root in ROOTS:
        for folder, dirs, files in os.walk(root):
            dirs[:] = [d for d in dirs if d not in SKIP]
            for f in files:
                p = f'{folder}/{f}'
                try: s = os.stat(p)
                except OSError: continue
                if s.st_size > 5_000_000: continue
                versions = kept.get(p, [])
                if s.st_mtime < SINCE and not versions: continue
                if versions and versions[-1][1] == s.st_mtime_ns: continue
                digest = hashlib.sha256(open(p, 'rb').read()).hexdigest(); blob = f'{STORE}/blobs/{digest}'
                if versions and versions[-1][0] == digest: versions[-1][1] = s.st_mtime_ns; continue
                if any(v[0] == digest for v in versions): back.append(p)
                if not os.path.exists(blob): shutil.copyfile(p, blob)
                kept.setdefault(p, []).append([digest, s.st_mtime_ns, time.time()]); added += 1
    json.dump(kept, open(index + '.new', 'w'), ensure_ascii=False); os.replace(index + '.new', index)
    print(time.strftime('%T'), len(kept), 'files,', added, 'new versions', flush=True)
    for p in back: print('SET BACK', p, flush=True)
    if '--once' in sys.argv: break
    time.sleep(240)
