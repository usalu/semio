"""Align stale files of one import graph with the version the fleet agrees on. A local version is replaced only when another machine holds or once committed the same content: anything else is local work and is kept."""
import hashlib, importlib.util, os, shutil, subprocess, sys, datetime
here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('peers', here + '/peer-versions.py'); peers = importlib.util.module_from_spec(spec); spec.loader.exec_module(peers)
listing, backup, go = sys.argv[1], sys.argv[2], '--go' in sys.argv
paths = [line for line in open(listing).read().splitlines() if line]
found = peers.versions(paths, os.environ.get('PEERS', 'g1-server,g1-m07,g1-m20').split(','))
def published(path, digest, data):
    """Whether this exact content is known elsewhere: on any reachable peer, or in the committed history of the path."""
    if any('here' not in row[2] or len(row[2]) > 1 for known, row in peers.versions([path])[path].items() if known == digest): return True
    blob = hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest()
    log = subprocess.run(['git', 'log', '--format=', '--raw', '--no-abbrev', '-n', '200', '--', path], cwd=peers.ROOT, capture_output=True, text=True).stdout
    return blob in log
stamp = lambda ms: datetime.datetime.fromtimestamp(ms / 1000).strftime('%d %H:%M')
applied = kept = 0
for path in paths:
    rows = found[path]
    if not rows: continue
    remote = [(digest, row) for digest, row in rows.items() if any(origin != 'here' for origin in row[2])]
    if not remote: print('ONLY HERE', path); continue
    local = next(((digest, row) for digest, row in rows.items() if 'here' in row[2]), None)
    digest, row = max(remote, key=lambda item: (len([o for o in item[1][2] if o != 'here']), item[1][1]))
    if local and local[0] == digest: continue
    agree = [o for o in row[2] if o != 'here']
    if local and (len(agree) < 2 or row[1] <= local[1][1]): kept += 1; print('KEPT', path, 'local', stamp(local[1][1]), len(local[1][0]), '| peer', stamp(row[1]), len(row[0]), agree); continue
    if local and not published(path, local[0], local[1][0]): kept += 1; print('LOCAL WORK, KEPT', path, stamp(local[1][1])); continue
    applied += 1; print('ALIGN' if local else 'ADD', path, (stamp(local[1][1]) + ' -> ') if local else '', stamp(row[1]), agree)
    if go:
        full = os.path.join(peers.ROOT, path); os.makedirs(os.path.dirname(full), exist_ok=True)
        if local: os.makedirs(os.path.dirname(os.path.join(backup, path)), exist_ok=True); shutil.copy2(full, os.path.join(backup, path))
        open(full + '.semio-tmp', 'wb').write(row[0]); os.replace(full + '.semio-tmp', full)
print(applied, 'to align' if not go else 'aligned', kept, 'kept', len(paths), 'checked')
