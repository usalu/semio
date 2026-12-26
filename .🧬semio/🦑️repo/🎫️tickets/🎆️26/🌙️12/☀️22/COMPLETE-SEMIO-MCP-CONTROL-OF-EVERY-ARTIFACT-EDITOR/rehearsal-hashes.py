#!/usr/bin/env python3
"""🔏️ Writes the hashes of .cache/live-tree/view as it stands after the lock files were made into live-tree/rehearsal.tsv, and says how much of the landing the exceptions hold back: python3 rehearsal-hashes.py."""
import collections, hashlib, os
T = os.path.dirname(os.path.realpath(__file__)); L = T + '/live-tree/'; V = '/Users/ueli/Documents/semio/.cache/live-tree/view/'; tsv = lambda f: [l.rstrip('\n').split('\t') for l in open(L + f, encoding='utf8') if l.strip()]; sha = lambda p: hashlib.sha256(open(V + p, 'rb').read()).hexdigest()
rows = {p: k for k, _, p in tsv('rehearsal.tsv')}
for w in ('', '🌎️hub/', '🧰️framework/'): rows.setdefault(w + 'Cargo.lock', 'lock made in the copy')
with open(L + 'rehearsal.tsv', 'w', encoding='utf8') as o: [o.write(f'{k}\t{sha(p)}\t{p}\n') for p, k in sorted(rows.items())]
heads = tuple(r[0] for r in tsv('rehearsal-fallback.tsv')); c = collections.Counter((r[0], 'held back by an exception' if r[4].startswith(heads) else 'in the rehearsal') for r in tsv('landing-plan.tsv') if r[0] in ('write', 'merge', 'hand', 'group'))
for k, n in sorted(c.items()): print(n, *k)
print('sum', {s: sum(n for k, n in c.items() if k[1] == s) for s in {k[1] for k in c}})
