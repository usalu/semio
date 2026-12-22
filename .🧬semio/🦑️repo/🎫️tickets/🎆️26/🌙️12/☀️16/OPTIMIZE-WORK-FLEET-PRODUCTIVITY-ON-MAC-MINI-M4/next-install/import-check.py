"""🔗️ Checks that every relative import of the given TypeScript/JavaScript files resolves in a tree and that every named import is exported by its target; also takes a store window (--since-ms) to check every module published since then. Exit 1 on any gap."""
import glob, json, os, re, sys
root = os.path.realpath(os.environ.get('IMPORT_CHECK_ROOT', '/Users/ueli/Documents/semio'))
IMP = re.compile(r'(?:import|export)\s*(type\s+)?(\{[^}]*\}|\*\s+as\s+\w+|\w+(?:\s*,\s*\{[^}]*\})?)?\s*from\s*["\'](\.[^"\']+)["\']', re.S)
SIDE = re.compile(r'import\s*["\'](\.[^"\']+)["\']')
DYN = re.compile(r'import\(\s*["\'](\.[^"\']+)["\']\s*\)')
EXP = re.compile(r'export\s+(?:declare\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum|abstract\s+class)\s+([A-Za-z_$][\w$]*)')
EXPLIST = re.compile(r'export\s*(type\s+)?\{([^}]*)\}(?:\s*from\s*["\'](\.[^"\']+)["\'])?')
STAR = re.compile(r'export\s*\*\s*from\s*["\'](\.[^"\']+)["\']')
CODE = ('.ts', '.mts', '.mjs', '.js', '.tsx')
def exports(path, seen=None):
    seen = seen or set()
    if path in seen or not os.path.exists(path): return set(), False
    seen.add(path); src = open(path, errors='replace').read(); names = set(EXP.findall(src)); star = False
    for _, body, _ in EXPLIST.findall(src): names |= {p.split(' as ')[-1].strip().removeprefix('type ').strip() for p in body.split(',') if p.strip()}
    if re.search(r'export\s+default\b', src): names.add('default')
    for rel in STAR.findall(src):
        sub, s = exports(os.path.normpath(os.path.join(os.path.dirname(path), rel)), seen); names |= sub; star = star or s or not os.path.exists(os.path.normpath(os.path.join(os.path.dirname(path), rel)))
    return names, star
def check(path):
    gaps = []; src = open(path, errors='replace').read(); d = os.path.dirname(path)
    for typ, spec, rel in IMP.findall(src):
        t = os.path.normpath(os.path.join(d, rel))
        if not os.path.exists(t): gaps.append(('missing module', rel)); continue
        if not t.endswith(CODE) or not spec or not spec.strip().startswith('{') and ',' not in spec: continue
        body = spec[spec.index('{') + 1:spec.rindex('}')]
        want = [p.strip().removeprefix('type ').split(' as ')[0].strip() for p in body.split(',') if p.strip()]
        have, star = exports(t)
        for w in want:
            if w and w not in have and not star: gaps.append(('missing export ' + w, rel))
    for rel in SIDE.findall(src) + DYN.findall(src):
        if not os.path.exists(os.path.normpath(os.path.join(d, rel))): gaps.append(('missing module', rel))
    return gaps
def published_since(ms):
    out = set()
    for p in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        for l in open(p, errors='replace'):
            try: e = json.loads(l)
            except ValueError: continue
            if int(e['hlc'][:13]) >= ms and e.get('operation') == 'put' and e['path'].endswith(CODE): out.add(e['path'])
    return sorted(out)
args = sys.argv[1:]
files = published_since(int(args[1])) if args[:1] == ['--since-ms'] else args
bad = 0
for f in files:
    p = os.path.join(root, f)
    if not os.path.exists(p): continue
    g = check(p)
    if g: bad += 1; print(f); [print('   ', k, '<-', r) for k, r in g]
print('checked', len(files), 'modules; with gaps', bad); sys.exit(1 if bad else 0)
