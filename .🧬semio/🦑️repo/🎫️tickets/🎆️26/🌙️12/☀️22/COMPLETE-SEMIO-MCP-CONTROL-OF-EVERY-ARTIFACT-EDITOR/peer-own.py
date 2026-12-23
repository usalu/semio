#!/usr/bin/env python3
"""🧬️ Separates another machine's own unpublished work from its merely older files: python3 peer-own.py <origin>. Own means: neither a published version (journal of 260 h) nor the content of commit f7277870b18d. Writes 🗑️generated/live-tree/peer-<origin>-own.tsv: kind, bytes there, bytes here, whether live equals the commit, path."""
import hashlib, os, pickle, subprocess, sys
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'; origin = sys.argv[1]; root = f'{G}/peer/{origin}'
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']; blob = lambda d: hashlib.sha1(b'blob %d\0' % len(d) + d).hexdigest()
tree = {}
for line in subprocess.run(['git', '-c', 'core.quotepath=off', 'ls-tree', '-r', '-z', 'f7277870b18d', '--', '✏️s/🔌️plugins/🏗️fem', '✏️s/🔨️modules/🏗️fem', '🧰️framework/🔨️modules/🖱️ui', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'], capture_output=True).stdout.decode().split('\0'):
    if line: meta, path = line.split('\t', 1); tree[path] = meta.split()[2]
rows, older = [], 0
for folder, _, files in os.walk(root):
    for f in files:
        full = f'{folder}/{f}'; p = full[len(root) + 1:]; data = open(full, 'rb').read(); digest = hashlib.sha256(data).hexdigest()
        if tree.get(p) == blob(data) or any(digest in (s, b) for _, _, s, b in entries.get(p, ())): older += 1; continue
        live = open(p, 'rb').read() if os.path.isfile(p) else None
        if live == data: continue
        rows.append(('new' if live is None else 'changed', len(data), len(live or b''), 'live=commit' if live is not None and tree.get(p) == blob(live) else 'live-newer' if live is not None else '-', p))
open(f'{G}/peer-{origin}-own.tsv', 'w').writelines('\t'.join(map(str, r)) + '\n' for r in sorted(rows, key=lambda r: r[4])); print(older, 'merely older,', len(rows), 'own')
