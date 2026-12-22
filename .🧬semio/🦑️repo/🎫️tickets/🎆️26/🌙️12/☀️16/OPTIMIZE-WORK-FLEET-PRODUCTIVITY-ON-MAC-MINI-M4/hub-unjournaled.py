"""🧾️ Lists every file of g1-server's tree written since a given time whose content is not the newest journaled content of its path, and saves those versions with their hashes into a durable folder."""
import glob, hashlib, json, os, shutil, subprocess, sys, time
W = '/Users/ueli/Documents/semio/'
since, out = time.mktime(time.strptime(sys.argv[1], '%Y-%m-%d %H:%M:%S')), sys.argv[2]
found = subprocess.run(['find', '.', '(', '-path', './.cache', '-o', '-path', './target', '-o', '-name', 'node_modules', '-o', '-path', './.git', '-o', '-path', './.🧬semio/🦑️repo/⚡️cache', ')', '-prune', '-o', '-type', 'f', '-newermt', sys.argv[1], '-print0'], cwd=W, capture_output=True).stdout.split(b'\0')
paths = [p.decode()[2:] for p in found if p]
head = {}
want = set(paths)
for seg in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(seg, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        p = d.get('path')
        if p in want:
            t = int(d['hlc'].split('-')[0])
            if p not in head or t > head[p][0]: head[p] = (t, d.get('sha256'), d.get('operation'))
os.makedirs(out + '/blobs', exist_ok=True)
rows = []
for p in sorted(paths):
    try: data = open(W + p, 'rb').read()
    except OSError: continue
    s = hashlib.sha256(data).hexdigest(); h = head.get(p)
    if h and h[1] == s: continue
    open(out + '/blobs/' + s, 'wb').write(data)
    rows.append({'path': p, 'sha256': s, 'bytes': len(data), 'mtimeMs': int(os.stat(W + p).st_mtime * 1000), 'journalHead': h[1] if h else None})
json.dump({'origin': 'g1-server', 'since': sys.argv[1], 'savedAtMs': int(time.time() * 1000), 'files': rows}, open(out + '/index.json', 'w'), ensure_ascii=False, indent=1)
print(len(paths), 'files written since', sys.argv[1], '|', len(rows), 'not journaled with their current content, saved to', out)
for r in rows[:80]: print(' ', 'new' if r['journalHead'] is None else 'changed', r['path'][-110:])
