#!/usr/bin/env python3
"""🔦️ Faults the compiler would find by name: python3 view-undefined.py [tree]. Looks through the mounted Rust files of .cache/live-tree/view (or tree) and prints what is not so in live-next as well, which compiles: 1. names nobody declares and live-next never uses, 2. `Type::NAME` where no file that declares or implements Type mentions NAME, 3. `.field` where every declaration of the field is private and stands in another module. Reads only. A heuristic: read the hits."""
import collections, concurrent.futures as cf, os, re, sys
T = os.path.dirname(os.path.realpath(__file__)); R = '/Users/ueli/Documents/semio/.cache/'; V = (sys.argv[1].rstrip('/') if len(sys.argv) > 1 else R + 'live-tree/view') + '/'; N = R + 'native-mcp/live-next/'
src = open(T + '/group-complete.py', encoding='utf8').read(); M = {}; exec('import os, re\n' + src[src.index('def mounts('):src.index('def text(p):')], M)
word = re.compile(r'(?<![\w\'])[A-Za-z_]\w+'); pair = re.compile(r'\b([A-Z]\w+)::([A-Za-z_]\w+)'); owner = re.compile(r'\b(?:struct|enum|trait|type|union)\s+([A-Z]\w+)|\bimpl\b[^{;]*?\b([A-Z]\w+)\b(?:<[^{;]*?>)?\s*(?:where[^{]*)?\{')
decl = re.compile(r'\b(?:fn|struct|enum|trait|type|const|static|union|mod|let|mut|ref|for|macro_rules!|as|in)\s+(?:mut\s+)?\(?([A-Za-z_]\w{3,})|([A-Za-z_]\w{3,})\s*(?::(?!:)|@|=>|,|\)|\||\{|=)'); field = re.compile(r'(?m)^\s*(pub(?:\([^)]*\))?\s+)?([a-z_]\w{2,})\s*:\s*[^=\n]*?,?\s*$'); access = re.compile(r'\.([a-z_]\w{2,})\b(?!\s*(?:\(|::))'); strings = re.compile(r'//[^\n]*|/\*.*?\*/|b?r#+".*?"#+|"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)\'', re.S)
STD = set('Duration Instant Arc Rc Box Vec String Option Result Cell RefCell Mutex Ordering Path PathBuf Cow Command Error Range Value Map Number Rect Point Color'.split())
def look(a):
    root, p = a; raw = open(root + p, encoding='utf8', errors='replace').read(); t = strings.sub(lambda m: '""' if '"' in m.group(0) else ' ', raw); structs = [t[m.end():b] for m in re.finditer(r'\bstruct\s+\w+(?:<[^{;]*>)?[^{;(]*\{', t) for b in [t.find('\n}', m.end())]]
    return p, set(word.findall(t)), {x for m in decl.findall(t) for x in m if x}, set(pair.findall(t)), {x for m in owner.findall(t) for x in m if x}, [(bool(v), n) for s in structs for v, n in field.findall(s)], set(access.findall(t)), M['mounts'](os.path.dirname(p), os.path.basename(p)[:-3], raw), re.findall(r'\b(?:struct|enum|trait|type|union)\s+([A-Z]\w+)', t), set(re.findall(r'\bas\s+([A-Z]\w+)', t))
def tree(root):
    todo = []
    for top in ('✏️s', '🌎️hub', '🧰️framework'):
        for d, ds, fs in os.walk(root + top): ds[:] = [x for x in ds if x not in ('target', 'node_modules')]; todo += [(root, f'{d}/{f}'[len(root):]) for f in fs if f.endswith('.rs')]
    with cf.ProcessPoolExecutor(5) as pool: rows = list(pool.map(look, todo, chunksize=200))
    mounted = set().union(*(r[7] for r in rows)); return [r for r in rows if r[0] in mounted or '📦️packages/🦀️rust/' in r[0]], {r[0] for r in rows}
if __name__ == '__main__':
    view, _ = tree(V); base, _ = tree(N); known = set().union(*(r[1] for r in base)); declared = collections.Counter(x for r in view for x in r[2]); per = collections.Counter(x for r in view for x in r[1])
    def owners(rows):
        out = collections.defaultdict(set)
        for r in rows:
            for o in r[4]: out[o] |= r[1]
        return out
    def loose(rows):
        o = owners(rows); made = collections.Counter(x for r in rows for x in r[8]); aka = {x for r in rows for x in r[9]}
        return {(r[0], q) for r in rows for q in r[3] if made[q[0]] == 1 and q[0] not in aka and q[1] not in o[q[0]] and q[0] not in STD and q[1] not in made}
    def closed(rows):
        where = collections.defaultdict(list)
        for r in rows:
            for public, n in r[5]: where[n].append((public, r[0]))
        shut = {n: [os.path.dirname(p) for _, p in w] for n, w in where.items() if not any(public for public, _ in w)}; pub = collections.Counter(n for r in rows for n in r[2]); return {(r[0], n) for r in rows for n in r[6] if n in shut and not any((r[0] + '/').startswith(d + '/') for d in shut[n])}
    crates = set()
    for top in ('✏️s', '🌎️hub', '🧰️framework'):
        for d, ds, fs in os.walk(V + top):
            ds[:] = [x for x in ds if x not in ('target', 'node_modules')]
            if 'Cargo.toml' in fs: crates |= {x.replace('-', '_') for x in re.findall(r'(?m)^(?:name = )?"?([\w-]+)"?', open(f'{d}/Cargo.toml', encoding='utf8').read())} | {x.replace('-', '_') for x in re.findall(r'name = "([\w-]+)"', open(f'{d}/Cargo.toml', encoding='utf8').read())}
    users = collections.defaultdict(list)
    for r in view:
        for x in r[1] - known:
            if len(x) > 3 and x not in declared and x not in crates: users[x].append(r[0])
    print('1. used, declared nowhere:', len(users)); [print('  ', x, '<-', len(p), p[0]) for x, p in sorted(users.items(), key=lambda x: x[1][0])]
    old = {q for _, q in loose(base)}; new = sorted((p, q) for p, q in loose(view) if q not in old); print('2. Type::NAME without NAME at the type:', len(new)); [print('  ', '::'.join(q), '<-', p) for p, q in new]
    old = closed(base); new = sorted(closed(view) - old); print('3. private field from another module:', len(new)); [print('  .' + n, '<-', p) for p, n in new]
