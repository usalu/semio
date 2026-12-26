#!/usr/bin/env python3
"""🌗️ Changes of others of which the rehearsal copy holds only one half: python3 half-changes.py. Names a Rust file of .cache/live-tree/view uses, no file there declares, and a newer publication declares. Run journal-index.py first; reads only. Likewise `Type::NAME` where only the newer text of the file that declares the type has the name. Users nobody mounts do not count. Prints name, the file that brings it with the time of its publication, and the users."""
import collections, concurrent.futures as cf, hashlib, os, pickle, re, time
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; V = '/Users/ueli/Documents/semio/.cache/live-tree/view/'; E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; B = '/Volumes/semio-store/v1/blobs'
decl = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|mod|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w{4,})|(?m:^\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_]\w{4,})\s*:)|(?m:^\s*([A-Z]\w{4,})\s*(?:[,({]|$))'); word = re.compile(r'[A-Za-z_]\w{4,}'); clean = lambda t: re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', ' ', t); names = lambda t: {x for m in decl.findall(clean(t)) for x in m if x}
sha = lambda f: hashlib.sha256(open(f, 'rb').read()).hexdigest(); files = []
for top in ('✏️s', '🌎️hub', '🧰️framework'):
    for d, ds, fs in os.walk(V + top): ds[:] = [x for x in ds if x not in ('target', 'node_modules')]; files += [f'{d}/{f}' for f in fs if f.endswith('.rs')]
read = lambda f: open(f, encoding='utf8', errors='replace').read()
src = open(T + '/group-complete.py', encoding='utf8').read(); M = {}; exec('import os, re\n' + src[src.index('def mounts('):src.index('def text(p):')], M); pair = re.compile(r'\b([A-Z]\w+)::([A-Za-z_]\w{2,})'); kind = re.compile(r'\b(?:struct|enum|trait|type|union)\s+([A-Z]\w+)'); mounted, pairs = set(), {}
def look(f):
    raw = read(f); t = clean(raw); p = f[len(V):]; return p, names(t), set(word.findall(t)), M['mounts'](os.path.dirname(p), os.path.basename(p)[:-3], raw), set(pair.findall(t))
declared, used = set(), {}
with cf.ThreadPoolExecutor(6) as pool:
    for p, n, w, m, q in pool.map(look, files): declared |= n; used[p] = w; mounted |= m; pairs[p] = q
used = {p: w for p, w in used.items() if p in mounted or '📦️packages/🦀️rust/' in p}; joint = collections.defaultdict(list)
fresh = {}; newer = 0
for p, v in E.items():
    h = max(v)
    if not p.endswith('.rs') or h[1] != 'put' or int(h[0].split('-')[0]) / 1000 < time.time() - 86400 * 2: continue
    b = f'{B}/{h[2][:2]}/{h[2]}'
    if not os.path.isfile(b) or os.path.isfile(V + p) and sha(V + p) == h[2]: continue
    newer += 1; old = names(read(V + p)) if os.path.isfile(V + p) else set()
    new = read(b); more = names(new) - old | {n for n in re.findall(r'\b(?:const|fn)\s+([A-Za-z_]\w{2,})', clean(new)) if os.path.isfile(V + p) and not re.search(r'\b%s\b' % n, read(V + p))}
    for t in () if not os.path.isfile(V + p) else set(kind.findall(clean(new))) | set(re.findall(r'\bimpl(?:<[^>]*>)?\s+([A-Z]\w+)', clean(new))):
        for n in more: joint[(t, n)].append((h[0], p))
    for n in names(new) - old - declared: fresh.setdefault(n, []).append((h[0], p))
by = collections.defaultdict(list)
for p, w in used.items():
    for n in w & set(fresh): by[n].append(p)
print(newer, 'newer publications,', len(fresh), 'names only they declare,', len(by), 'of them used in the copy')
for n, ps in sorted(by.items(), key=lambda x: fresh[x[0]][0][1]):
    h, p = max(fresh[n]); print(f"{n}\t{time.strftime('%d %H:%M', time.localtime(int(h.split('-')[0]) / 1000))} {h.split('-', 2)[2]}\t{p}\t<- {len(ps)}: {ps[0]}")
found = collections.defaultdict(list)
for p in used:
    for q in pairs[p] & set(joint): found[q].append(p)
print(len(found), 'names of a type only the newer text has')
for q, ps in sorted(found.items()): h, p = max(joint[q]); print(f"{'::'.join(q)}\t{time.strftime('%d %H:%M', time.localtime(int(h.split('-')[0]) / 1000))} {h.split('-', 2)[2]}\t{p}\t<- {len(ps)}: {ps[0]}")
