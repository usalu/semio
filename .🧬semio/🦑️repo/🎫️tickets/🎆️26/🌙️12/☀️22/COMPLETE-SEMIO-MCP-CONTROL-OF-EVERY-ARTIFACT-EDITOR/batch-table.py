#!/usr/bin/env python3
"""🗂️ Summarises the staged newer files per plugin or framework part: states, conflicts, origins, age of the youngest publication, and which other staged files a group mounts, names or depends on outside itself: python3 batch-table.py <stage table>."""
import collections, os, pickle, re, sys, time
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; N = '/Users/ueli/Documents/semio/.cache/native-mcp/live-next/'; entries = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; now = time.time()
def group(p): q = p.split('/'); return '/'.join(q[:3]) if q[0] == '✏️s' else 'F ' + '/'.join(q[1:5]) if q[0] == '🧰️framework' else q[0]
groups = collections.defaultdict(list)
for l in open(sys.argv[1], encoding='utf8'):
    r = l.rstrip('\n').split('\t')
    if r[0] not in ('ours has it', 'held', 'equal meanwhile'): groups[group(r[7])].append(r)
for g, rows in sorted(groups.items(), key=lambda i: -len(i[1])):
    ages = [(now - int(max(entries[r[7]])[0].split('-')[0]) / 1000) / 60 for r in rows]; kinds = collections.Counter(r[0] for r in rows); lock = sum(r[7].endswith('Cargo.lock') for r in rows)
    print(f'{len(rows):4} {g:60} youngest {min(ages):5.0f} min, under 30: {sum(a < 30 for a in ages):3} | {dict(kinds)} | {dict(collections.Counter(r[3] for r in rows))} | locks {lock}')
