#!/usr/bin/env python3
"""🧷️ Which held-back groups of rehearsal-fallback.tsv are completely published: python3 group-complete.py [path prefix…]. The tree judged is live with every file replaced by its newest publication (journal head) and, where neither has a file, live-next. Lists every mount, include, path dependency, workspace member and `workspace = true` crate of a group that this tree does not have. Read-only."""
import os, pickle, re, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next'; S = '/Volumes/semio-store/v1/blobs'
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; head = {p: max(v) for p, v in E.items()}; nowhere = set()
def source(p):
    """🔎️ File that holds the newest text of a path, or None."""
    h = head.get(p)
    if h and h[1] != 'put': return None
    if h and os.path.isfile(b := f'{S}/{h[2][:2]}/{h[2]}'): return b
    if h: nowhere.add(p)
    return p if os.path.isfile(p) else None
def mounts(folder, stem, t):
    """🪆️ Files a source mounts or includes; a #[path] on an inline module moves the base of everything inside it."""
    out, stack, depth, path = set(), [], 0, None
    for l in t.split('\n'):
        if re.match(r'\s*//', l): continue
        base = stack[-1][1] if stack else folder
        out |= {os.path.normpath(f'{folder}/{m}') for m in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', l)}
        if h := re.search(r'#\[path\s*=\s*"([^"]+)"\]', l): path = h.group(1)
        code = re.sub(r'"(?:\\.|[^"\\])*"|//.*', '', l)
        if h := re.search(r'\bmod\s+(\w+)\s*([;{])', code):
            if h.group(2) == ';' and path: out.add(os.path.normpath(f'{base}/{path}'))
            if h.group(2) == '{': stack.append((depth, os.path.normpath(f'{base}/{path}') if path else f'{base}/{h.group(1)}' if stack else f'{folder}/{stem}/{h.group(1)}'))
            path = None
        depth += code.count('{') - code.count('}')
        while stack and depth <= stack[-1][0] and '}' in code: stack.pop()
    return out
def text(p):
    f = source(p); return open(f, encoding='utf8', errors='replace').read() if f else None
def toml(p):
    """📜️ The few parts of a manifest needed here: dependency tables, members, workspace pointer and target paths."""
    m = {'deps': {}, 'shared': {}, 'members': [], 'paths': [], 'pointer': None, 'root': False}; at = ''; t = re.sub(r'(?m)^\s*#.*$', '', text(p) or '')
    t = re.sub(r'\[[^\[\]\n]*\n[^\[\]=]*\]', lambda x: x.group(0).replace('\n', ' '), t)
    for l in t.split('\n'):
        l = l.strip()
        if h := re.match(r'\[+\s*([^\]]+?)\s*\]+\s*(?:#.*)?$', l):
            at = h.group(1); m['root'] |= at.split('.')[0] == 'workspace'; continue
        if not (h := re.match(r'"?([\w.-]+)"?\s*=\s*(.*)$', l)): continue
        k, v = h.groups(); path = re.search(r'\bpath\s*=\s*"([^"]+)"', v); one = re.match(r'"([^"]+)"', v); deps = re.match(r'(?:target\..*\.|(workspace)\.)?(?:dev-|build-)?dependencies(?:\.(.+))?$', at)
        if deps:
            into = m['shared'] if deps.group(1) else m['deps']
            if deps.group(2): name, d = deps.group(2).strip('"'), {k: one.group(1) if one else v}
            else: name = k[:-10] if k.endswith('.workspace') else k; d = {'path': path.group(1)} if path else {'workspace': v} if k.endswith('.workspace') or re.search(r'\bworkspace\s*=\s*true', v) else {}
            into.setdefault(name, {}).update(d)
        elif at == 'workspace' and k == 'members': m['members'] = re.findall(r'"([^"]+)"', v)
        elif at == 'package' and k == 'workspace' and one: m['pointer'] = one.group(1)
        elif at in ('lib', 'bin', 'test', 'example', 'bench') and k == 'path' and one: m['paths'].append(one.group(1))
    return m
def workspace(p, m):
    if m['root']: return p, m
    if m['pointer']: q = os.path.normpath(f'{os.path.dirname(p)}/{m["pointer"]}/Cargo.toml'); return q, toml(q)
    d = os.path.dirname(p) or '.'
    while d:
        d = os.path.dirname(d); q = f'{d}/Cargo.toml'.lstrip('/')
        if source(q) and (t := toml(q))['root']: return q, t
    return None, {'shared': {}}
rows = [l.rstrip('\n').split('\t') for l in open(T + '/live-tree/rehearsal-fallback.tsv', encoding='utf8') if l.strip()] if len(sys.argv) < 2 else [(a, '') for a in sys.argv[1:]]
for prefix, why in rows:
    files = {p for p in head if p.startswith(prefix) and head[p][1] == 'put'}
    for r, ds, fs in os.walk(prefix) if os.path.isdir(prefix) else []:
        ds[:] = [d for d in ds if d not in ('target', 'node_modules', '🗑️generated')]; files |= {f'{r}/{f}'.replace('//', '/') for f in fs if head.get(f'{r}/{f}'.replace('//', '/'), (0, 'put'))[1] == 'put'}
    if os.path.isfile(prefix): files.add(prefix)
    miss, edges = [], []
    for p in sorted(files):
        d = os.path.dirname(p) or '.'
        if p.endswith('.rs') and (t := text(p)):
            for q in sorted(mounts(d, os.path.basename(p)[:-3], t)):
                if not source(q): miss.append(('mount', p, q))
        elif p.endswith('/Cargo.toml') or p == 'Cargo.toml':
            m = toml(p); w, wm = workspace(p, m); norm = lambda x: os.path.normpath(f'{d}/{x}')
            miss += [('member', p, norm(k)) for k in m['members'] if '*' not in k and not source(norm(k) + '/Cargo.toml')]
            miss += [('crate', p, norm(v['path'])) for v in [*m['deps'].values(), *m['shared'].values()] if 'path' in v and not source(norm(v['path']) + '/Cargo.toml')]
            miss += [('undeclared', p, f'{k} in {w}') for k, v in m['deps'].items() if 'workspace' in v and k not in wm['shared']]
            miss += [('target', p, norm(x)) for x in m['paths'] if not source(norm(x))]
    old = [m for m in miss if m[0] != 'undeclared' and os.path.exists(f'{N}/{m[2]}') or m[0] in ('crate', 'member') and os.path.exists(f'{N}/{m[2]}/Cargo.toml')]
    print(f'\n## {prefix}\n   {len(files)} files, {len(miss)} missing, {len(old)} of them live-next has')
    for k, p, q in miss: print('  ', k, q, '<-', p[len(prefix):] or p, '(live-next has it)' if (k, p, q) in old else '')
print('\nheads without a blob:', len(nowhere)); [print('  ', p) for p in sorted(nowhere)[:20]]
