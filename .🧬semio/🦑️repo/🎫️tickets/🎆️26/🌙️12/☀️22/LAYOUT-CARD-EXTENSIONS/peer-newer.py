#!/usr/bin/env python3
"""🧬️ Of what peer-tree.py stored, lists files where live holds a known published version and the other machine a later, unpublished one: peer-newer.py <origin> <tsv> [--apply <path part>…]. Applying keeps the replaced file under 🗑️generated/replaced."""
import hashlib, os, pickle, shutil, sys, time
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated'; origin, table = sys.argv[1:3]
parts = sys.argv[sys.argv.index('--apply') + 1:] if '--apply' in sys.argv else []
entries = pickle.load(open(f'{G}/live-tree/journal.pickle', 'rb'))['entries']; sha = lambda b: hashlib.sha256(b).hexdigest()
for line in open(table):
    row = line.rstrip('\n').split('\t')
    if len(row) != 6: continue
    state, their, our, _, _, p = row; data = open(f'{G}/peer/{origin}/{p}', 'rb').read(); live = open(p, 'rb').read() if os.path.isfile(p) else None
    known = {v for _, _, s, b in entries.get(p, ()) for v in (s, b)}
    if sha(data) in known: verdict = 'theirs is published'
    elif live is None: verdict = 'NEW'
    elif sha(live) not in known: verdict = 'ours is unknown'
    else: verdict = 'NEWER' if their > our or their >= '23 17' else 'theirs is older'
    print(verdict, their, our, p, sep='\t')
    if verdict in ('NEW', 'NEWER') and any(part in p for part in parts):
        if live is not None: os.makedirs(os.path.dirname(f'{G}/replaced/{p}'), exist_ok=True); shutil.copyfile(p, f'{G}/replaced/{p}')
        os.makedirs(os.path.dirname(p), exist_ok=True); open(p + '.incoming', 'wb').write(data); os.replace(p + '.incoming', p); print('   applied')
