#!/usr/bin/env python3
"""📬️ Lists files whose newest published version of the last hours is not here although live is absent or an older published version; with --apply writes those bytes from the store: catch-up.py [--since='24 15'] [--apply]. Older heads that an earlier version repeats are left alone."""
import collections, hashlib, os, pickle, shutil, sys, time
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated'; since = next((a[8:] for a in sys.argv if a.startswith('--since=')), '24 15'); apply = '--apply' in sys.argv
entries = pickle.load(open(f'{G}/live-tree/journal.pickle', 'rb'))['entries']; sha = lambda b: hashlib.sha256(b).hexdigest(); count = collections.Counter()
for line in open(f'{G}/missed.tsv'):
    state, at, origin, p = line.rstrip('\n').split('\t')
    if state not in ('absent', 'older') or at < since or 'node_modules' in p or p.startswith('.🧬semio') or '🛍️products/🦑️repo/' in p or p.startswith('🧰️framework/🔨️modules/🏃️process/'): continue
    versions = sorted(entries[p]); hlc, _, want, base = versions[-1]; earlier = [v[2] for v in versions[:-1]]
    if want in earlier[:-1] and base != (earlier or [None])[-1]: count['repeats an older one'] += 1; continue
    try: data = open(f'/Volumes/semio-store/v1/blobs/{want[:2]}/{want}', 'rb').read()
    except OSError: count['no content'] += 1; continue
    live = open(p, 'rb').read() if os.path.isfile(p) else None
    if sha(data) != want or (live is not None and sha(live) not in {v for x in versions for v in (x[2], x[3])}): count['changed meanwhile'] += 1; continue
    count[state] += 1; print(state, at, origin, p, sep='\t')
    if apply:
        if live is not None: os.makedirs(os.path.dirname(f'{G}/replaced/{p}'), exist_ok=True); shutil.copyfile(p, f'{G}/replaced/{p}')
        os.makedirs(os.path.dirname(p) or '.', exist_ok=True); open(p + '.incoming', 'wb').write(data); os.replace(p + '.incoming', p)
print(dict(count), file=sys.stderr)
