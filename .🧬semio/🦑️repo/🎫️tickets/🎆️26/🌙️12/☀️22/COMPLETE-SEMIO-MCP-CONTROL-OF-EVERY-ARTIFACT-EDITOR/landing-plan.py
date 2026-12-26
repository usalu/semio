#!/usr/bin/env python3
"""🛬️ Dry run of the landing, writes only its own table: python3 landing-plan.py. Before it: journal-index.py, next-stage.py with an empty next-held-groups.tsv, live-against-next.py > 🗑️generated/live-tree/live-against-next.tsv.
Table live-tree/landing-plan.tsv: action, reason, hash of live now, hash of live-next, path. `write`: live-next's text goes into live. `keep`: live's text stays. `merge`: both changed since the common text, merged without conflict in stage/files. `hand`: a person decides. `group`: one decision for a whole group of files."""
import collections, hashlib, os, pickle, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; ms = lambda h: int(h.split('-')[0]); origin = lambda h: h.split('-', 2)[2]
placed = collections.defaultdict(set)
for x in os.listdir(T + '/live-tree'):
    if x.startswith('stage-placed-'):
        for l in open(f'{T}/live-tree/{x}', encoding='utf8'): r = l.rstrip('\n').split('\t'); placed[r[7]].add(r[4])
def lineage(p, d):
    """🧬️ Every text the publication `d` was built on."""
    out, todo = set(), [d]
    while todo: x = todo.pop(); todo += [b for _, _, s, b in E.get(p, []) if s == x and b and b not in out and b != d]; out.add(x)
    return out - {d}
def others(p, nxt):
    """🫱️ What the newest publication of another machine means for a file live-next would write: None, or action and reason."""
    v = sorted(x for x in E.get(p, []) if not (origin(x[0]) == 'g1-m14' and ms(x[0]) >= 1798102800000))
    if not v or v[-1][2] == nxt or v[-1][1] != 'put': return None
    h, _, d, _ = v[-1]; b = BASE + p; before = hashlib.sha256(open(b, 'rb').read()).hexdigest() if os.path.isfile(b) else None
    if nxt in lineage(p, d): return ('write', 'restores the text before the rollback of 17 December') if '/📕️norm/' in p and ms(h) < 1797600000000 else None if '/🌉️mcp/' in p else ('keep', 'newer text of others, taken out of live-next')
    if d in placed[p] and nxt == before: return 'keep', 'newer text of others, taken out of live-next'
    if origin(h) != 'g1-m14' and before and ms(h) > os.stat(b).st_mtime * 1000 and d not in placed[p]: return 'hand', 'younger publication, corrected here'
    return None
BASE = '.cache/live-tree/base/'; OURS = dict(l.rstrip('\n').split('\t') for l in open(T + '/live-tree/landing-ours.tsv', encoding='utf8') if l.strip())
THEIRS = dict(l.rstrip('\n').split('\t') for l in open(T + '/live-tree/landing-theirs.tsv', encoding='utf8') if l.strip())
stage = {r[7]: r for r in (l.rstrip('\n').split('\t') for l in open(T + '/live-tree/stage.tsv', encoding='utf8'))}; rows = []
for l in open(G + '/live-against-next.tsv', encoding='utf8'):
    group, when, p, live, nxt, base = l.rstrip('\n').split('\t'); v = sorted(E.get(p, [])); known = {s for _, _, s, _ in v} | {b for _, _, _, b in v if b}; s = stage.get(p); newest = v[-1] if v else None
    if p.endswith('Cargo.lock'): a = 'lock', 'made again from the manifests after the landing'
    elif s and s[0] in ('merged', 'theirs holds ours', 'CONFLICT', 'theirs', 'no base', 'ours has it') and nxt != '-' and nxt != s[4] and any(origin(h) == 'g1-m21' and 1798118400000 <= ms(h) <= 1798120320000 and not b for h, _, d, b in v if d == s[4]): a = 'group', 'g1-m21, 14:24 to 14:52, published without a base'
    elif s and s[0] in ('theirs', 'new'): a = ('keep', 'newer text of others') if live == s[4] else ('keep', 'newer text of others, not in live yet')
    elif s and s[0] == 'deleted': a = 'keep', 'deleted by its author'
    elif s and s[3] == 'g1-m21' and s[0] in ('merged', 'theirs holds ours', 'CONFLICT') and any(1798118400000 <= ms(h) <= 1798120320000 for h, _, d, _ in v if d == s[4]): a = 'group', 'g1-m21, 14:24 to 14:52, published without a base'
    elif s and s[0] == 'theirs holds ours': a = 'keep', 'newer text of others, holds ours'
    elif s and s[0] == 'merged' and nxt in {d for _, o, d, _ in v if o == 'put'}: a = 'keep', 'newer text of others, ours is an older publication'
    elif s and s[0] in ('merged', 'solved by hand'): a = 'merge', 'both changed'
    elif s and s[0] == 'ours has it': a = 'write', 'ours, holds theirs'
    elif s: a = 'hand', s[0]
    elif nxt == '-': a = ('keep', 'only in live, published by others') if live in known else ('hand', 'only in live, in no publication')
    elif live == '-': a = ('hand', 'gone from live, deleted by ' + origin(newest[0])) if newest and newest[1] != 'put' and ms(newest[0]) > 1798094000000 else ('write', 'new in live')
    elif live == base: a = 'write', 'ours, live unchanged since the clone'
    elif live in known: a = 'write', 'live holds an older publication'
    elif '24 10:07' <= when <= '24 10:11': a = 'write', 'live holds a text of the 10:07 backlog'
    else: a = 'hand', 'live holds a text no publication has'
    if a[0] == 'write' and live != '-': a = others(p, nxt) or a
    if p in THEIRS and s: a = 'keep', 'newer text of others by decision: ' + THEIRS[p]
    if p in OURS: a = 'write', 'ours against a newer text: ' + OURS[p]
    rows.append((*a, live, nxt, p))
open(T + '/live-tree/landing-plan.tsv', 'w', encoding='utf8').writelines('\t'.join(r) + '\n' for r in rows)
for k, n in sorted(collections.Counter((r[0], r[1]) for r in rows).items()): print(n, *k, sep='\t')
