"""🧺️ Lists files of a peer whose bytes never reached the fleet journal and stores a copy of each: read-only on the peer."""
import base64, glob, json, os, re, subprocess, sys, time, urllib.parse
from concurrent.futures import ThreadPoolExecutor
ROOT = '/Users/ueli/Documents/semio/'
S = '/Users/Shared/semio-store/v1/'
CALL = '/private/tmp/claude-501/s/987926394926/scratchpad/mc.sh'
origin, tops = sys.argv[1], sys.argv[2:]
out = f'/private/tmp/claude-501/s/987926394926/scratchpad/harvest/{origin}'
os.makedirs(out, exist_ok=True)
def call(verb, request):
    for _ in range(3):
        r = subprocess.run([CALL, origin, verb, json.dumps(request, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
        try:
            return json.loads(r.stdout)['answer']['result']
        except (ValueError, KeyError, TypeError):
            last = (r.stdout + r.stderr)[:200]
    print('call failed', verb, last, file=sys.stderr)
    return {'rows': []}
skip = {'node_modules', 'target', '.git', '.cache', 'dist'}
pending, remote, batch = list(tops), {}, 60
while pending:
    groups = [pending[i:i + batch] for i in range(0, len(pending), batch)]
    pending = []
    with ThreadPoolExecutor(6) as pool:
        for result in pool.map(lambda g: call('listing', {'dirs': g}), groups):
            for row in result.get('rows', []):
                for e in row.get('entries') or []:
                    name = urllib.parse.unquote(e[0]) if e[0].startswith('%') else e[0]
                    path = (row['dir'] + '/' if row['dir'] else '') + name
                    if e[1] == 'd':
                        if name not in skip and '🗑️' not in name:
                            pending.append(path)
                    elif e[1] == 'f':
                        remote[path] = (e[2], e[3])
print(origin, 'files listed', len(remote))
differs = []
for path, (size, mtime) in remote.items():
    try:
        st = os.stat(ROOT + path)
        if st.st_size == size and abs(st.st_mtime * 1000 - mtime) < 2:
            continue
    except OSError:
        pass
    if mtime > (time.time() - 36 * 3600) * 1000 and size < 400_000:
        differs.append(path)
print('changed within 36 h and not identical by size and time', len(differs))
known = set()
digest = re.compile(r'"(?:sha256|base)":\s*"([0-9a-f]{64})"')
for p in glob.glob(S + 'origins/*/segments/*.jsonl'):
    for l in open(p, errors='replace'):
        known.update(digest.findall(l))
for p in sorted(glob.glob(S + 'snapshots/*/*.json'), key=os.path.getmtime)[-1:]:
    known.update(digest.findall(open(p, errors='replace').read()))
rows = []
groups = [differs[i:i + 24] for i in range(0, len(differs), 24)]
with ThreadPoolExecutor(6) as pool:
    for result in pool.map(lambda g: call('read', {'paths': g}), groups):
        rows += [r for r in result.get('rows', []) if r.get('sha256')]
found = []
for r in rows:
    if r['sha256'] in known:
        continue
    open(f"{out}/{r['sha256']}", 'wb').write(base64.b64decode(r['base64']))
    found.append({'path': r['path'], 'sha256': r['sha256'], 'mtimeMs': r['mtimeMs'], 'here': os.path.exists(ROOT + r['path'])})
found.sort(key=lambda r: r['mtimeMs'])
json.dump(found, open(out + '.json', 'w'), ensure_ascii=False, indent=1)
print('read', len(rows), 'never journaled', len(found))
for r in found[:80]:
    print(time.strftime('%d %H:%M', time.localtime(r['mtimeMs'] / 1000)), r['sha256'][:8], 'exists' if r['here'] else 'NEW', r['path'][-130:])
