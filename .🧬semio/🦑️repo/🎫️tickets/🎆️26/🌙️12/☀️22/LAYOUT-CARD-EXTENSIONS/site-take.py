#!/usr/bin/env python3
"""🫴️ Takes the files peer-files.py stored for one machine when live lacks them or holds an older published version and the stored bytes are a published one: site-take.py <origin>. Replaced files stay under 🗑️generated/replaced."""
import hashlib, os, pickle, shutil, sys
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated'; origin = sys.argv[1]
entries = pickle.load(open(f'{G}/live-tree/journal.pickle', 'rb'))['entries']; sha = lambda b: hashlib.sha256(b).hexdigest()
for p in (l.strip() for l in open(f'{G}/site-{origin}.list')):
    stored = f'{G}/peer/{origin}/{p}'
    if not p or not os.path.isfile(stored): continue
    data = open(stored, 'rb').read(); live = open(p, 'rb').read() if os.path.isfile(p) else None
    newest = max(entries.get(p, ()), default=None); known = {v for _, _, s, b in entries.get(p, ()) for v in (s, b)}
    if live == data: verdict = 'arrived'
    elif not newest or sha(data) != newest[2]: verdict = 'not the newest publication'
    elif live is not None and sha(live) not in known: verdict = 'ours is unknown'
    else:
        verdict = 'absent' if live is None else 'older'
        if live is not None: os.makedirs(os.path.dirname(f'{G}/replaced/{p}'), exist_ok=True); shutil.copyfile(p, f'{G}/replaced/{p}')
        os.makedirs(os.path.dirname(p), exist_ok=True); open(p + '.incoming', 'wb').write(data); os.replace(p + '.incoming', p)
    print(verdict, p.replace('🧰️framework/🛍️products/💻️os/🔨️modules/', 'M/'), sep='\t')
