"""🔄️ Re-reads the saved unpublished files of peers and keeps every version that was written after the first copy. Read-only on the peer."""
import base64, hashlib, json, os, subprocess, sys, time
K, S = '/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/', '/private/tmp/claude-501/s/987926394926/scratchpad/'
for o in sys.argv[1:]:
    rows = {}
    for p in (K + o + '.json', K + 'tree/' + o + '.json'):
        if os.path.exists(p):
            d = json.load(open(p))
            for f in d['files'] if isinstance(d, dict) else d: rows.setdefault(f['path'], set()).add(f['sha256'])
    ps, newer, errors = sorted(rows), [], []
    for i in range(0, len(ps), 20):
        r = subprocess.run([S + 'mc.sh', o, 'read', json.dumps({'paths': ps[i:i + 20]}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
        for x in json.loads(r.stdout)['answer']['result']['rows']:
            if x.get('error') or not x.get('sha256'): errors.append([x['path'], x.get('error')]); continue
            if x['sha256'] in rows[x['path']]: continue
            b = base64.b64decode(x['base64']); assert hashlib.sha256(b).hexdigest() == x['sha256']
            open(K + 'tree/' + o + '/' + x['sha256'], 'wb').write(b)
            newer.append({'path': x['path'], 'sha256': x['sha256'], 'mtimeMs': x['mtimeMs'], 'before': sorted(rows[x['path']])})
    json.dump(newer, open(K + 'tree/' + o + '.newer.json', 'w'), ensure_ascii=False, indent=1)
    print(time.strftime('%H:%M:%S'), o, 'files', len(ps), 'newer versions saved', len(newer), 'not readable', errors[:5], flush=True)
    for n in newer: print('   ', n['path'][-110:], time.strftime('%H:%M:%S', time.localtime(n['mtimeMs'] / 1000)))
