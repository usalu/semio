#!/usr/bin/env python3
"""🧭️ Says for each row of live-against-next.tsv whether live went back to an older version or got a newer one, from the journal: python3 live-verdict.py. Writes live-tree/live-verdict.tsv in the ticket: verdict, time in live, path. `older`: live's text was published before the one in live-next, or is the committed one. `newer`: published after it. `our edit overwritten`: live-next's text was never published and is younger than the published one now in live. `published after our edit`: the same, but the published one is younger, so both count. `unknown`: neither text or only one is in the journal."""
import collections, os, pickle, subprocess, hashlib
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); entries = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; rows = []
committed = {}
def blob_of(p):
    r = subprocess.run(['git', 'show', f'HEAD:{p}'], capture_output=True); return hashlib.sha256(r.stdout).hexdigest() if r.returncode == 0 else None
for l in open(G + '/live-against-next.tsv', encoding='utf8'):
    group, when, p, dl, dn, db = l.rstrip('\n').split('\t'); v = sorted(entries.get(p, [])); at = lambda d, pick: pick([h for h, op, s, b in v if s == d] or [None]) if d != '-' else None
    if group == 'ours': verdict = 'ours'
    elif group == 'gone from live': gone = [h for h, op, s, b in v if op != 'put']; have = at(dn, max); verdict = 'deleted by its author' if gone and (not have or max(gone) > have) else 'lost'
    else:
        l1, n1 = at(dl, max), at(dn if dn != '-' else db, max); bases = {b for h, op, s, b in v if s in (dn, db)}
        if n1 and l1: verdict = 'newer' if l1 > n1 else 'older'
        elif dl in bases: verdict = 'older'
        elif l1 and not n1: verdict = 'new file' if group == 'new in live' else 'our edit overwritten' if int(at(dl, min).split('-')[0]) < os.stat('.cache/live-tree/base/' + p).st_mtime * 1000 else 'published after our edit'
        elif blob_of(p) == dl: verdict = 'older'
        else: verdict = 'unknown'
    who = next((h.split('-', 2)[2] for h, op, s, b in reversed(v) if s == dl), '-'); rows.append((verdict, group, when, who, p))
os.makedirs(T + '/live-tree', exist_ok=True); open(T + '/live-tree/live-verdict.tsv', 'w', encoding='utf8').writelines('\t'.join(r) + '\n' for r in rows)
print(*sorted(collections.Counter((r[0], r[1], r[2][:5]) for r in rows).items(), key=lambda x: -x[1]), sep='\n')
