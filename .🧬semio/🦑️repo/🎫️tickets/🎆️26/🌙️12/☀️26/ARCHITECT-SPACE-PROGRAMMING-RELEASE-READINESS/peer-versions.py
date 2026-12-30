"""Compare one set of files across the reachable fleet peers with the read verb of `repo fleet mesh call`."""
import base64, hashlib, json, os, re, subprocess, sys, unicodedata
from concurrent.futures import ThreadPoolExecutor
ROOT = os.path.expanduser('~/Documents/semio')
def call(origin, paths):
    run = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'read', '--input=' + json.dumps({'paths': paths}, ensure_ascii=False), '--json'], cwd=ROOT, capture_output=True, text=True, timeout=110, env={**os.environ, 'SEMIO_LANGUAGE': 'en'})
    return origin, run.returncode, run.stdout, run.stderr
PEERS = ['g1-server', 'g1-m07', 'g1-m20', 'g1-m08', 'g1-m11', 'g1-m17', 'g1-m15', 'g1-m21']
def versions(paths, peers=PEERS):
    """Map path to {sha256: (bytes, newest mtime ms, [origins])}; the local copy is listed as `here`."""
    table = {path: {} for path in paths}
    known = {unicodedata.normalize('NFC', path): path for path in paths}
    def add(path, origin, data, mtime):
        path = known.get(unicodedata.normalize('NFC', path))
        if path is None: return print('! unknown path from', origin, file=sys.stderr)
        row = table[path].setdefault(hashlib.sha256(data).hexdigest(), [data, 0, []])
        row[1] = max(row[1], mtime); row[2].append(origin)
    for path in paths:
        full = os.path.join(ROOT, path)
        if os.path.isfile(full): add(path, 'here', open(full, 'rb').read(), os.stat(full).st_mtime * 1000)
    chunks = [paths[i:i + 60] for i in range(0, len(paths), 60)]
    with ThreadPoolExecutor(4) as pool:
        for origin, code, out, err in pool.map(lambda job: call(*job), [(peer, chunk) for peer in peers for chunk in chunks]):
            if code: print('!', origin, code, out[:200], err[-200:], file=sys.stderr); continue
            for row in json.loads(out)['result']['rows']:
                if row.get('base64') is not None:
                    data = base64.b64decode(row['base64']); assert hashlib.sha256(data).hexdigest() == row['sha256']
                    add(row['path'], origin, data, row['mtimeMs'])
    return table
if __name__ == '__main__':
    import datetime
    want = [line.split('\t') for line in sys.stdin.read().splitlines() if line]
    paths = sorted({row[0] for row in want}); names = {path: [row[1] for row in want if row[0] == path and len(row) > 1] for path in paths}
    for path, found in versions(paths).items():
        print(path)
        for digest, (data, mtime, origins) in sorted(found.items(), key=lambda item: -item[1][1]):
            text = data.decode('utf8', 'replace'); missing = [name for name in names[path] if not re.search(r'export[^;]*?\b' + name + r'\b', text)]
            print('   ', digest[:10], len(data), datetime.datetime.fromtimestamp(mtime / 1000).strftime('%d %H:%M'), ' '.join(o.replace('g1-', '') for o in origins), 'LACKS ' + ' '.join(missing) if missing else 'complete')
