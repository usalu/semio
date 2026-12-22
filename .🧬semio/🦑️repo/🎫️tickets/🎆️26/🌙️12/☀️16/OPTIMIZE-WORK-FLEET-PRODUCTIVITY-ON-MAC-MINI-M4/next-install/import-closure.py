"""🧲️ Collects the import closure of given paths from a worker through the gate: every relative import that is missing in the live tree is read from the worker (sha-checked), recursively, and written to a staging folder with a land manifest (base null, new sha); a module the worker lacks too is reported as unresolvable."""
import base64, hashlib, json, os, re, subprocess, sys
o, out, paths = sys.argv[1], sys.argv[2], sys.argv[3:]
W, S = '/Users/ueli/Documents/semio/', '/private/tmp/claude-501/s/987926394926/scratchpad/'
REL = re.compile(r'(?:from|import)\s*\(?\s*["\'](\.[^"\']+)["\']')
def read(ps):
    r = subprocess.run([S + 'mc.sh', o, 'read', json.dumps({'paths': ps}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
    return json.loads(r.stdout)['answer']['result']['rows']
os.makedirs(out, exist_ok=True); man, todo, seen, missing = [], list(paths), set(), []
def src_of(p):
    for m in man:
        if m['path'] == p: return open(m['source'], errors='replace').read()
    return open(W + p, errors='replace').read() if os.path.exists(W + p) else ''
while todo:
    p = todo.pop(); 
    if p in seen: continue
    seen.add(p)
    for rel in REL.findall(src_of(p)):
        t = os.path.normpath(os.path.join(os.path.dirname(p), rel))
        if os.path.exists(W + t) or any(m['path'] == t for m in man) or t in missing: continue
        row = read([t])[0]
        if not row.get('base64'): missing.append(t); continue
        b = base64.b64decode(row['base64']); assert hashlib.sha256(b).hexdigest() == row['sha256']
        f = os.path.join(out, '%03d' % len(man) + os.path.splitext(t)[1]); open(f, 'wb').write(b)
        man.append({'path': t, 'base': None, 'new': row['sha256'], 'source': f}); todo.append(t)
json.dump(man, open(os.path.join(out, 'manifest.json'), 'w'), ensure_ascii=False, indent=1)
for m in man: print('from', o, m['new'][:12], m['path'])
for t in missing: print('UNRESOLVABLE (missing on', o, 'too)', t)
print('closure files', len(man), '| unresolvable', len(missing)); sys.exit(1 if missing else 0)
