#!/usr/bin/env python3
"""⛓️ Which files of our landing need a file that no author has published: python3 landing-depends.py. Judged in the rehearsal copy, read-only. A file of ours depends when it mounts, includes or names as crate an unpublished file, or uses a name that only unpublished files declare. Then the same for the published files of others: what of live is broken without us. Table live-tree/landing-depends.tsv: ours or others, path, how, what, unpublished file."""
import collections, concurrent.futures as cf, hashlib, os, pickle, re, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; V = '/Users/ueli/Documents/semio/.cache/live-tree/view/'; tsv = lambda f: [l.rstrip('\n').split('\t') for l in open(f, encoding='utf8') if l.strip()]
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; sha = lambda f: hashlib.sha256(open(f, 'rb').read()).hexdigest(); src = open(T + '/group-complete.py', encoding='utf8').read(); M = {}; exec('import os, re\n' + src[src.index('def mounts('):src.index('def text(p):')], M)
L = '/Users/ueli/Documents/semio/'; N = L + '.cache/native-mcp/live-next/'; planned = {r[4] for r in tsv(T + '/live-tree/landing-plan.tsv') if r[0] in ('write', 'hand', 'merge', 'group')}; missing, changed, bring = set(), {}, set()
for o, p in tsv(T + '/live-tree/rehearsal-extra.tsv'):
    f = f'{G}/peer-read/{o}/{p}'; h = max(E.get(p, []), default=None)
    if h and sha(f) in {x[2] for x in E[p]}: continue
    if p in planned and os.path.isfile(N + p) and sha(N + p) == sha(f): bring.add(p)
    elif h and h[1] == 'put': changed[p] = f'/Volumes/semio-store/v1/blobs/{h[2][:2]}/{h[2]}'
    elif os.path.isfile(L + p): changed[p] = L + p
    else: missing.add(p)
ours = {r[2] for r in tsv(T + '/live-tree/rehearsal.tsv') if r[0].startswith(('ours', 'by hand', 'merged'))}; unpub = missing | set(changed)
folders = {p.rsplit('/', 1)[0] for p in missing}; decl = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|mod|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w{4,})'); word = re.compile(r'[A-Za-z_]\w{4,}'); clean = lambda t: re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', ' ', t)
files = []
for top in ('✏️s', '🌎️hub', '🧰️framework'):
    for d, ds, fs in os.walk(V + top):
        ds[:] = [x for x in ds if x not in ('target', 'node_modules')]; files += [f'{d}/{f}'[len(V):] for f in fs if f.endswith(('.rs', '/Cargo.toml')) or f == 'Cargo.toml']
files.append('Cargo.toml'); read = lambda p: open(V + p, encoding='utf8', errors='replace').read()
published = lambda p: open(changed[p], encoding='utf8', errors='replace').read()
def look(p):
    t = published(p) if p in changed else read(p); d = os.path.dirname(p)
    if p.endswith('.rs'): return p, set(decl.findall(clean(t))), {q for q in M['mounts'](d or '.', os.path.basename(p)[:-3], t)}
    return p, set(), {os.path.normpath(f'{d}/{x}') + ('' if x.endswith('.rs') else '/Cargo.toml') for x in re.findall(r'path\s*=\s*"([^"]+)"', t)} | ({os.path.normpath(f'{d}/{x}/Cargo.toml') for x in re.findall(r'^\s*"([^"*]+)",?\s*$', t, re.M)} if '[workspace]' in t else set())
known, refs = set(), {}
with cf.ThreadPoolExecutor(6) as pool:
    for p, names, r in pool.map(look, [p for p in files if p not in missing]): known |= names; refs[p] = r
only = {}
for p in unpub:
    if p.endswith('.rs') and os.path.isfile(V + p):
        for n in decl.findall(clean(read(p))):
            if n not in known: only.setdefault(n, p)
HEADS = tuple(r[1] + '/' for r in tsv(T + '/live-tree/rehearsal-origins.tsv')); rows = []
for p, r in refs.items():
    who = 'ours' if p in ours else 'others'
    rows += [(who, p, 'file', q, q) for q in r if q in missing]
    if p.endswith('.rs') and (p in ours or p.startswith(HEADS) and p not in changed): rows += [(who, p, 'name', n, only[n]) for n in sorted(set(word.findall(clean(read(p)))) & set(only))]
open(T + '/live-tree/landing-depends.tsv', 'w', encoding='utf8').write(''.join('\t'.join(r) + '\n' for r in sorted(rows)))
print(len(missing), 'files missing in every publication,', len(changed), 'only in an older text,', len(bring), 'the same in our landing,', len(only), 'names only there'); group = lambda p: '/'.join(p.split('/')[:3])
for who in ('ours', 'others'):
    c = collections.defaultdict(set); [c[group(r[1])].add(r[1]) for r in rows if r[0] == who]; print(who, {k: len(v) for k, v in sorted(c.items())})
for r in sorted(rows):
    if r[0] == 'ours': print(r[2], r[1][-105:], '->', r[3][-90:])
print('our files in the folders of the unpublished groups'); heads = [r[1] for r in tsv(T + '/live-tree/rehearsal-origins.tsv')]; [print('  ', p) for p in sorted(ours) if p.startswith(tuple(h + '/' for h in heads)) and not p.endswith('Cargo.lock')]
