import base64, hashlib, json, pathlib, subprocess, sys, time


def main(root, recovery, report):
    root, recovery, report = map(pathlib.Path, (root, recovery, report))
    with (recovery / 'g1-m12-20261227-current-42' / 'manifest.jsonl').open() as f:
        current = next(row for row in map(json.loads, f) if row['metadata']['size'] < 10000)
    with (recovery / 'g1-m12-20261227-visible' / 'verification.jsonl').open() as f:
        old = next(row for row in map(json.loads, f) if row['path'] == current['path'] and not row['ok'])
    request = json.dumps({'paths': [current['path']]}, ensure_ascii=False)
    began = time.time_ns()
    run = subprocess.run(['repo', 'fleet', 'mesh', 'call', 'g1-server', 'read', '--input=' + request, '--json'], cwd=root, capture_output=True, text=True, timeout=30, check=True)
    answer = next(json.loads(line) for line in run.stdout.splitlines() if line.startswith('{'))
    if not answer['ok'] or len(answer['result']['rows']) != 1:
        raise RuntimeError('peer did not return one path')
    row = answer['result']['rows'][0]
    data = base64.b64decode(row['base64'], validate=True)
    peer_hash = hashlib.sha256(data).hexdigest()
    if row['path'] != current['path'] or len(data) != row['bytes'] or peer_hash != row['sha256']:
        raise RuntimeError('peer content failed verification')
    path = root / current['path']
    before = path.stat()
    live_hash = hashlib.sha256(path.read_bytes()).hexdigest()
    after = path.stat()
    stable = (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns) == (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
    with report.open('x') as out:
        out.write('# Peer sample of preserved work\n\n')
        out.write(f"Path: `{current['path']}`\n\n")
        out.write(f"Old local clone: `{old['clone_sha256']}`\n\nCurrent local capture: `{current['clone_sha256']}`\n\n")
        out.write(f'Peer file: `{peer_hash}`; peer bytes and SHA-256 independently verified.\n\n')
        out.write(f'Live local file: `{live_hash}`; stable during this individual read: {stable}.\n\n')
        out.write(f'Started at {began} ns; ended at {time.time_ns()} ns. The peer tree is not proven to be the folded-store head, and concurrent writes can occur. No content was restored or published.\n')
    print(json.dumps({'old_matches_peer': old['clone_sha256'] == peer_hash, 'current_matches_peer': current['clone_sha256'] == peer_hash, 'live_matches_peer': live_hash == peer_hash, 'live_stable': stable}))


if __name__ == '__main__':
    main(*sys.argv[1:])
