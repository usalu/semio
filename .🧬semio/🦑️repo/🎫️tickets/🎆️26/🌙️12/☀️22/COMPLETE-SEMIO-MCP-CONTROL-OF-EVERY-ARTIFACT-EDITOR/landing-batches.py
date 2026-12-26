#!/usr/bin/env python3
"""🧱️ Orders the landing in batches and tests the order by names, read only: python3 landing-batches.py. Reads live-tree/landing-plan.tsv, writes live-tree/landing-batches.tsv (batch, action, path). After every batch it asks of live plus the batches so far: which declared names are gone and still used, which names do landed files use that only a later batch declares. It sees names, not signatures, fields or variants."""
import collections, os, re, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'; OS = '🧰️framework/🛍️products/💻️os/🔨️modules/'
rows = [l.rstrip('\n').split('\t') for l in open(T + '/live-tree/landing-plan.tsv', encoding='utf8')]; DECL = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|mod|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w{4,})'); WORD = re.compile(r'[A-Za-z_]\w{4,}'); clean = lambda t: re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', ' ', t)
def batch(live, p):
    q = p.split('/')
    if p.startswith('🧰️framework/🛍️products/🦑️repo/'): return '9 repo, its owner decides'
    if live == '-' and not p.endswith('Cargo.toml'): return '0 new files nobody mounts yet'
    if p.startswith(OS + '🏪️store/') or p.startswith(OS + '📡️spr/'): return '2 store'
    if p.startswith(OS + '🌉️mcp/'): return '4 gateway'
    if p.startswith(OS): return '3 plugin framework and other os modules'
    if p.startswith('🧰️framework/') or '/' not in p: return '1 framework modules'
    if p.startswith('🌎️hub/'): return '5 hub'
    return '6 ' + (q[2] if q[0] == '✏️s' and len(q) > 2 else 's rest')
def text(a, p):
    for f in ([f'{G}/stage/files/{p}'] if a == 'merge' else []) + [N + p]:
        if os.path.isfile(f): return open(f, encoding='utf8', errors='replace').read()
    return ''
read = lambda p: open(p, encoding='utf8', errors='replace').read() if os.path.isfile(p) else ''
land = {p: (batch(live, p), a) for a, _, live, _, p in rows if a in ('write', 'merge', 'hand', 'group')}; order = sorted({b for b, _ in land.values()})
open(T + '/live-tree/landing-batches.tsv', 'w', encoding='utf8').writelines(f'{b}\t{a}\t{p}\n' for p, (b, a) in sorted(land.items(), key=lambda i: (i[1][0], i[0])))
old, new = {}, {}
for p, (b, a) in land.items():
    if p.endswith('.rs'): old[p], new[p] = clean(read(p)), clean(text(a, p))
cand = set()
for p in new: cand |= set(DECL.findall(old[p])) ^ set(DECL.findall(new[p]))
look = lambda t: (set(DECL.findall(t)) & cand, set(WORD.findall(t)) & cand); decl, used = collections.Counter(), collections.defaultdict(set); mine = {}
for top in ('🧰️framework', '✏️s', '🌎️hub'):
    for d, ds, fs in os.walk(top):
        ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated', '🦑️repo')]
        for f in fs:
            p = f'{d}/{f}'
            if not f.endswith('.rs') or p in new: continue
            a, u = look(clean(read(p))); decl.update(a); [used[n].add(p) for n in u - a]
state = {p: look(old[p]) for p in new}
def broken():
    have = collections.Counter(decl); [have.update(a) for a, _ in state.values()]; out = collections.defaultdict(set)
    for n in cand:
        if have[n]: continue
        for p in used[n]: out[n].add(p)
        for p, (a, u) in state.items():
            if n in u: out[n].add(p)
    return out
later = {p: look(new[p]) for p in new}; start = broken(); test = lambda p: '🧪️' in p; print('live now:', len(start), 'names used and declared nowhere (known gaps or false alarms)')
for b in order:
    here = [p for p in new if land[p][0] == b]
    for p in here: state[p] = later[p]
    now = broken(); fresh = {n: ps for n, ps in now.items() if n not in start}; hard = {n: ps for n, ps in fresh.items() if any(not test(p) for p in ps)}; n = collections.Counter(a for x, a in land.values() if x == b)
    print(f'\n{b}: {dict(n)} | names missing after it {len(fresh)}, outside tests {len(hard)}, healed {len([x for x in start if x not in now])}')
    for x, ps in sorted(hard.items(), key=lambda i: -len(i[1]))[:7]: q = [p for p in ps if not test(p)]; print('   ', x, len(q), land.get(q[0], ('untouched',))[0][:22], q[0].replace(OS, 'os/')[-95:])
