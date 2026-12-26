#!/usr/bin/env python3
"""🔤️ Names every file of the landing must keep: python3 landing-names.py. Reads live-tree/landing-plan.tsv and the staged merges, writes live-tree/landing-names.json. For every file to merge or resolve: names ours added since the common text, names theirs added, names each side took out; for every file to write: names that live has and live-next has not, in that file and in all of live-next. A name is a declaration, a mount, an enum variant or struct field, a string in quotes of 6 characters or more, a manifest entry or a JSON key."""
import collections, hashlib, json, os, pickle, re, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; ms = lambda h: int(h.split('-')[0]); sha = lambda d: hashlib.sha256(d).hexdigest()
def read(p):
    try: return open(p, 'rb').read()
    except OSError: return None
def blob(d):
    data = read(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}') if d and d != '-' else None; return data if data is not None and sha(data) == d else None
DECL = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|mod|macro_rules!)\s+(?:mut\s+)?([A-Za-z_]\w+)'); VARIANT = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?([A-Za-z_]\w+)\s*(?:\{|\(|,|:(?!:))', re.M); TEXT = re.compile(r'"((?:[^"\\\n]|\\.){6,})"'); KEY = re.compile(r'"([^"\n]+)"\s*:'); TOML = re.compile(r'^\s*([\w-]+)\s*[.=]|^\[+([^\]]+)\]+|^\s*"([^"]+)",?\s*$', re.M)
def names(p, d):
    if d is None: return set()
    t = d.decode('utf8', 'replace')
    if p.endswith('.toml'): return {next(x for x in m if x) for m in TOML.findall(t) if any(m)}
    if p.endswith('.json'): return set(KEY.findall(t))
    if p.endswith('.rs'): return set(DECL.findall(t)) | set(VARIANT.findall(re.sub(r'//[^\n]*', '', t))) | set(TEXT.findall(t))
    if p.endswith(('.ts', '.tsx')): return set(re.findall(r'\b(?:function|const|let|class|interface|type|enum)\s+([A-Za-z_]\w+)', t)) | set(TEXT.findall(t))
    return {l.strip() for l in t.split('\n') if len(l.strip()) > 11}
stage = {r[7]: r for r in (l.rstrip('\n').split('\t') for l in open(G + '/stage-full.tsv', encoding='utf8'))}; out = {}; gone = {}
for l in open(T + '/live-tree/landing-plan.tsv', encoding='utf8'):
    a, why, live, nxt, p = l.rstrip('\n').split('\t'); ours = read(N + p); now = read(p)
    if a in ('merge', 'hand', 'group'):
        s = stage.get(p); theirs = blob(s[4]) if s else now; base = blob(s[6]) if s else None; how = 'recorded base' if base is not None else 'none'
        if base is None:
            c = subprocess.run(['git', 'show', f'HEAD:{p}'], capture_output=True)
            if c.returncode == 0: base, how = c.stdout, 'last commit'
        o, t, b = names(p, ours), names(p, theirs), names(p, base); r = read(f'{G}/stage/files/{p}') if a == 'merge' else None; m = names(p, r)
        added = [x for x in dict.fromkeys(l.strip() for l in (ours or b'').decode('utf8', 'replace').split('\n')) if len(x) > 11 and x not in {k.strip() for k in (base or b'').decode('utf8', 'replace').split('\n')} and x not in {k.strip() for k in (theirs or b'').decode('utf8', 'replace').split('\n')}]
        out[p] = dict(action=a, why=s[0] if s else why, author=s[3] if s else '-', published=max((h for h, _, d, _ in E.get(p, []) if s and d == s[4]), default='0').split('-')[0], base=how, ours_added=sorted(o - b), theirs_added=sorted(t - b), ours_removed=sorted(b - o), theirs_removed=sorted(b - t), ours_not_in_theirs=sorted(o - t), theirs_not_in_ours=sorted(t - o), lines_only_ours=added, result_lacks_ours=sorted((o - b) - m) if r is not None else None, result_lacks_theirs=sorted((t - b) - m) if r is not None else None)
    elif a == 'write' and now is not None:
        d = names(p, now) - names(p, ours)
        if d: gone[p] = dict(why=why, live_only=sorted(d), ours_only=sorted(names(p, ours) - names(p, now)))
decls = collections.Counter(); wanted = {n for v in gone.values() for n in v['live_only'] if re.fullmatch(r'[A-Za-z_]\w{3,}', n)}
for top in ('🧰️framework', '✏️s', '🌎️hub'):
    for d, ds, fs in os.walk(N + top):
        ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated')]
        for f in fs:
            if f.endswith('.rs'): decls.update(set(DECL.findall(open(f'{d}/{f}', encoding='utf8', errors='replace').read())) & wanted)
for p, v in gone.items(): v['gone_everywhere'] = [n for n in v['live_only'] if n in wanted and n in set(DECL.findall((read(p) or b'').decode('utf8', 'replace'))) and not decls[n]]
json.dump(dict(three_way=out, write_drops=gone), open(T + '/live-tree/landing-names.json', 'w', encoding='utf8'), ensure_ascii=False, indent=1)
print(len(out), 'three-way files;', collections.Counter(v['base'] for v in out.values()), '; merges that lack a name of ours', sum(bool(v['result_lacks_ours']) for v in out.values()), 'of theirs', sum(bool(v['result_lacks_theirs']) for v in out.values())); print(len(gone), 'written files drop a name that live has:', collections.Counter(v['why'] for v in gone.values()))
