#!/usr/bin/env python3
"""🧷️ Brings the external versions of one workspace's Cargo.lock to those of another lock of the same tree: python3 align-lock.py <tree> <workspace> <lock to follow> --package=<name> [--keep=name,…] [--drop=unused local package,…] [--without=package:dependency,…] [--write]. Only versions a requirement may still take (same leading non-zero number); entries are copied whole with checksum and dependencies, never invented; a package whose features this workspace alone switches on belongs into --keep, since the followed lock does not list what they need; the other way round --without takes out what only the followed workspace switches on.
Then lists the external packages that <package> needs with its own test dependencies but without those of other crates, and which of them the followed lock does not hold in that version. Cargo must accept the result: cargo update --workspace --offline --locked."""
import collections, os, re, sys
T = os.path.dirname(os.path.realpath(__file__)); tree, W, follow = sys.argv[1:4]; target = next(a[10:] for a in sys.argv if a.startswith('--package=')); os.environ['CHECK_TREE'] = tree
def load(p):
    head, *blocks = open(p, encoding='utf8').read().split('[[package]]\n'); P = collections.OrderedDict()
    for b in blocks:
        f = lambda k: (re.search(rf'^{k} = "(.+)"$', b, re.M) or [None, None])[1]; m = re.search(r'^dependencies = \[\n(.*?)^\]', b, re.S | re.M)
        P[f('name'), f('version')] = dict(source=f('source'), checksum=f('checksum'), deps=[x.strip().strip('",') for x in m[1].split('\n') if x.strip()] if m else [])
    return head, P
def full(P):
    by = collections.defaultdict(list)
    for n, v in P: by[n].append(v)
    for e in P.values(): e['deps'] = [(q[0], q[1] if len(q) > 1 else by[q[0]][0]) for q in (d.split(' ') for d in e['deps'])]
def line(v): p = v.split('+')[0].split('.'); return tuple(p[:next((i for i, x in enumerate(p) if x != '0'), 2) + 1])
head, note = load(f'{tree}/{W}/Cargo.lock'); _, hub = load(f'{tree}/{follow}'); full(note); full(hub); moved = {}; keep = next((a[7:].split(',') for a in sys.argv if a.startswith('--keep=')), [])
for n, v in note:
    if n not in keep and note[n, v]['source'] and (n, v) not in hub:
        same = [x for m, x in hub if m == n and line(x) == line(v) and hub[m, x]['source'] == note[n, v]['source']]
        if len(same) == 1: moved[n, v] = (n, same[0])
to = lambda k: moved.get(k, k); new = collections.OrderedDict()
for k, e in note.items(): new[to(k)] = dict(hub[moved[k]]) if k in moved else dict(e, deps=[to(d) for d in e['deps']])
for pair in next((a[10:].split(',') for a in sys.argv if a.startswith('--without=')), []):
    who, what = pair.split(':')
    for k in moved.values():
        if k[0] == who: new[k]['deps'] = [d for d in new[k]['deps'] if d[0] != what]
todo = [d for e in new.values() for d in e['deps']]
while todo:
    d = todo.pop()
    if d not in new: new[d] = dict(hub[d]); todo += hub[d]['deps']
dev = {}
for r, ds, fs in os.walk(tree):
    ds[:] = [x for x in ds if x not in ('node_modules', 'target', '.git', '.cache', '🧪️fixtures')]
    if 'Cargo.toml' in fs:
        s = open(f'{r}/Cargo.toml', encoding='utf8').read(); m = re.search(r'(?ms)^\[package\].*?^name\s*=\s*"([^"]+)"', s)
        if not m or (m[1], '0.1.0') not in new and not any(k[0] == m[1] for k in new): continue
        def names(t):
            out = set()
            for sec in re.finditer(r'(?ms)^\[([^\]\n]*)\]\n(.*?)(?=^\[|\Z)', s):
                h = sec[1]; one = re.match(r'(.*dependencies)\.([\w-]+)$', h); kind = one[1] if one else h
                if h.startswith('workspace') or not kind.endswith('dependencies') or kind.endswith('dev-dependencies') != t: continue
                if one: out.add((re.search(r'(?m)^package\s*=\s*"([^"]+)"', sec[2]) or [0, one[2]])[1]); continue
                for l in sec[2].split('\n'):
                    q = re.match(r'"?([\w-]+)"?(?:\.workspace)?\s*=\s*(.*)', l)
                    if q: out.add((re.search(r'package\s*=\s*"([^"]+)"', q[2]) or [0, q[1]])[1])
            return out
        dev[m[1]] = names(True) - names(False)
start = next(k for k in new if k[0] == target); seen, todo = {start}, [start]
while todo:
    k = todo.pop()
    for d in new[k]['deps']:
        if k != start and not new[k]['source'] and d[0] in dev.get(k[0], ()): continue
        if d not in seen: seen.add(d); todo.append(d)
out_of_use = next((a[7:].split(',') for a in sys.argv if a.startswith('--drop=')), []); drop = []
while True:
    used = {d for e in new.values() for d in e['deps']}; unused = [k for k in new if k not in used and (new[k]['source'] or k[0] in out_of_use)]
    if not unused: break
    drop += unused
    for k in unused: del new[k]
ext = sorted(k for k in seen if new[k]['source']); print(len(moved), 'versions follow,', len(drop), 'no longer used;', target, 'needs', len(ext), 'external packages; not in', follow, ':', [f'{n} {v}' for n, v in ext if (n, v) not in hub])
if '--write' in sys.argv:
    count = collections.Counter(n for n, _ in new); srcs = collections.Counter((n, v) for n, v in new); out = [head.rstrip('\n') + '\n']
    order = lambda k: (k[0], [int(x) for x in re.split(r'[-+]', k[1])[0].split('.')], k[1])
    for (n, v), e in sorted(new.items(), key=lambda i: order(i[0])):
        b = f'[[package]]\nname = "{n}"\nversion = "{v}"\n' + (f'source = "{e["source"]}"\n' if e['source'] else '') + (f'checksum = "{e["checksum"]}"\n' if e['checksum'] else '')
        if e['deps']: b += 'dependencies = [\n' + ''.join(f' "{x}",\n' for x in [m if count[m] == 1 else f'{m} {w}' for m, w in sorted(set(e['deps']), key=order)]) + ']\n'
        out.append(b)
    p = f'{tree}/{W}/Cargo.lock'; open(p + '.aligned', 'w', encoding='utf8').write('\n'.join(out)); print('written', p[-60:] + '.aligned')
