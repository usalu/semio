#!/bin/sh
# 🦴️ Does live's hub load after our landing? sh hub-lock-test.sh <empty folder>. Copies only the manifests and locks of .cache/live-tree/view there, replaces those authors have not published yet by their published text (or takes them out), and lets Cargo resolve offline with the view's lock. Reads the tree only; run journal-index.py first.
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 1; S="$1"; [ -d "$S" ] || exit 2
python3 - "$T" "$S" <<'PY'
import hashlib, os, pickle, shutil, sys
T, S = sys.argv[1:]; G = T + '/🗑️generated/live-tree'; V = '.cache/live-tree/view'; E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; sha = lambda f: hashlib.sha256(open(f, 'rb').read()).hexdigest(); out = old = 0
for top in ('✏️s', '🌎️hub', '🧰️framework', '.cargo'):
    for d, ds, fs in os.walk(f'{V}/{top}'):
        ds[:] = [x for x in ds if x not in ('target', 'node_modules')]
        for f in fs:
            if f in ('Cargo.toml', 'Cargo.lock') or top == '.cargo': t = f'{S}/{d[len(V) + 1:]}'; os.makedirs(t, exist_ok=True); shutil.copy2(f'{d}/{f}', t)
for f in ('Cargo.toml', 'Cargo.lock'): shutil.copy2(f'{V}/{f}', S)
for l in open(T + '/live-tree/rehearsal-extra.tsv', encoding='utf8'):
    o, p = l.rstrip('\n').split('\t'); h = max(E.get(p, []), default=None)
    if os.path.basename(p) != 'Cargo.toml' or h and h[2] == sha(f'{G}/peer-read/{o}/{p}'): continue
    src = f'/Volumes/semio-store/v1/blobs/{h[2][:2]}/{h[2]}' if h and h[1] == 'put' else p if os.path.isfile(p) else None
    if src: shutil.copy2(src, f'{S}/{p}'); old += 1
    else: os.remove(f'{S}/{p}'); out += 1; print('not published', p)
print(out, 'manifests taken out,', old, 'in their published text')
PY
sh "$T/loads.sh" "$S"
