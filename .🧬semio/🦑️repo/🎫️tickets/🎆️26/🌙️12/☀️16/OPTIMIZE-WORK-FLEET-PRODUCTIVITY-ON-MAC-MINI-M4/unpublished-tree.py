"""🌳️ Finds files of whole peer trees whose size differs from the fleet head or that the fleet never saw, and keeps those whose bytes were never journaled. Read-only on the peer; files of equal size are read when they were written after the content of the fleet head first appeared (repeated puts of the same content do not count)."""
import base64, glob, json, os, pickle, re, subprocess, sys, time, urllib.parse
from concurrent.futures import ThreadPoolExecutor
S, ROOT = '/Users/Shared/semio-store/v1/', '/Users/ueli/Documents/semio/'
CALL, OUT = '/private/tmp/claude-501/s/987926394926/scratchpad/mc.sh', '/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/tree/'
STATE = '/private/tmp/claude-501/s/987926394926/scratchpad/heads.pickle'
SKIP = {'node_modules', 'target', '.git', '.cache', '.nx', '.venv', 'dist', '__pycache__', '⚡️cache', '🗑️generated', '.DS_Store'}
def heads():
    if os.path.exists(STATE) and time.time() - os.path.getmtime(STATE) < 1800:
        return pickle.load(open(STATE, 'rb'))
    man, known, runs = {}, set(), {}
    snap = sorted(glob.glob(S + 'snapshots/*/*.json'), key=os.path.getmtime)[-1]
    for path, e in json.load(open(snap))['manifest'].items():
        man[path] = (e['hlc'], e.get('bytes') if e['operation'] == 'put' else None)
        if e.get('sha256'): known.add(e['sha256'])
        runs[path] = [(e['hlc'].split('-', 1), e.get('sha256'))]
    digest = re.compile(r'"sha256":\s*"([0-9a-f]{64})"')
    for p in glob.glob(S + 'origins/*/segments/*.jsonl'):
        for l in open(p, errors='replace'):
            known.update(digest.findall(l))
            if '"path":".git/' in l: continue
            try: d = json.loads(l)
            except ValueError: continue
            key = d['hlc'].split('-', 1)
            runs.setdefault(d['path'], []).append((key, d.get('sha256')))
            if d['path'] not in man or man[d['path']][0].split('-', 1) < key:
                man[d['path']] = (d['hlc'], d.get('bytes') if d['operation'] == 'put' else None)
    start = {}
    for path, rows in runs.items():
        rows.sort(key=lambda row: row[0]); at = len(rows) - 1
        while at > 0 and rows[at - 1][1] == rows[-1][1]: at -= 1
        start[path] = int(rows[at][0][0])
    pickle.dump((man, known, start), open(STATE, 'wb')); return man, known, start
def call(origin, verb, request):
    last = ''
    for _ in range(3):
        r = subprocess.run([CALL, origin, verb, json.dumps(request, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
        try: return json.loads(r.stdout)['answer']['result']
        except (ValueError, KeyError, TypeError): last = (r.stdout + r.stderr)[:160]
    return {'rows': [], 'failed': last}
man, known, start = heads()
os.makedirs(OUT, exist_ok=True)
for origin in sys.argv[1:]:
    done = OUT + origin + '.json'
    if os.path.exists(done) and time.time() - os.path.getmtime(done) < 3 * 3600:
        print(origin, 'already read', flush=True); continue
    started, pending, remote, unread = time.time(), [''], {}, []
    while pending:
        groups = [pending[i:i + 240] for i in range(0, len(pending), 240)]; pending = []
        with ThreadPoolExecutor(4) as pool:
            for group, result in zip(groups, pool.map(lambda g: call(origin, 'listing', {'dirs': g}), groups)):
                if result.get('failed') is not None: unread += group
                pending += result.get('rest') or []
                for row in result.get('rows', []):
                    if row.get('error'): unread.append(row['dir'] + ' (' + row['error'] + ')')
                    for e in row.get('entries') or []:
                        name = urllib.parse.unquote(e[0]); path = (row['dir'] + '/' if row['dir'] else '') + name
                        if name in SKIP: continue
                        if e[1] == 'd': pending.append(path)
                        elif e[1] == 'f' and e[2] < 2_000_000: remote[path] = (e[2], e[3])
    cand = [p for p, (size, _) in remote.items() if man.get(p, (None, None))[1] != size and not p.endswith('Cargo.lock')]
    fresh = [p for p in cand if p not in man or man[p][1] is None]
    ignored = set()
    if fresh:
        r = subprocess.run(['git', '-C', ROOT, 'check-ignore', '--no-index', '-z', '--stdin'], input='\0'.join(fresh).encode(), capture_output=True)
        ignored = set(r.stdout.decode(errors='replace').split('\0'))
    cand = [p for p in cand if p not in ignored]
    same = [p for p, (size, mtime) in remote.items() if man.get(p, (None, None))[1] == size and mtime > start.get(p, 0) and mtime > (time.time() - 60 * 3600) * 1000 and not p.endswith('Cargo.lock')]
    print(origin, 'different size', len(cand), 'same size to read', len(same), flush=True)
    cand += same
    found = []; os.makedirs(OUT + origin, exist_ok=True)
    groups = [cand[i:i + 24] for i in range(0, len(cand), 24)]
    for attempt in range(6):
        failed = []
        with ThreadPoolExecutor(6) as pool:
            for at in range(0, len(groups), 60):
                batch = groups[at:at + 60]
                for group, result in zip(batch, pool.map(lambda g: call(origin, 'read', {'paths': g}), batch)):
                    if result.get('failed') is not None: failed.append(group); continue
                    for r in result.get('rows', []):
                        if r.get('sha256') and r.get('base64') is not None and r['sha256'] not in known:
                            open(OUT + origin + '/' + r['sha256'], 'wb').write(base64.b64decode(r['base64']))
                            found.append({'path': r['path'], 'sha256': r['sha256'], 'mtimeMs': r['mtimeMs'], 'state': 'changed' if man.get(r['path'], (0, None))[1] is not None else 'deleted-in-fleet' if r['path'] in man else 'new'})
        groups = failed
        if not groups: break
        time.sleep(30)
    unread += ['read failed: ' + path for group in groups for path in group]
    json.dump({'origin': origin, 'files': found, 'unread': unread, 'listed': len(remote), 'candidates': len(cand)}, open(OUT + origin + '.json', 'w'), ensure_ascii=False, indent=1)
    kinds = {k: sum(f['state'] == k for f in found) for k in ('changed', 'new', 'deleted-in-fleet')}
    print(origin, 'listed', len(remote), 'candidates', len(cand), 'unpublished', len(found), kinds, 'unread dirs', len(unread), round(time.time() - started), 's', flush=True)
