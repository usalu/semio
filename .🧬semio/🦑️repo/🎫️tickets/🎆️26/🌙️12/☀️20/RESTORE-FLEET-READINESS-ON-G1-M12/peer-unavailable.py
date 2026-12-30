import base64, concurrent.futures, hashlib, json, pathlib, subprocess, sys


def read(root, name):
    request = json.dumps({'paths': [name]}, ensure_ascii=False)
    try:
        run = subprocess.run(['repo', 'fleet', 'mesh', 'call', 'g1-server', 'read', '--input=' + request, '--json'], cwd=root, capture_output=True, text=True, timeout=30, check=True)
        result = next(json.loads(line) for line in run.stdout.splitlines() if line.startswith('{'))
        rows = result['result']['rows']
        if not result.get('ok') or len(rows) != 1 or rows[0]['path'] != name:
            raise ValueError('unexpected peer response')
        row = rows[0]
        if 'error' in row:
            return {'path': name, 'error': row['error']}
        data = base64.b64decode(row['base64'], validate=True)
        digest = hashlib.sha256(data).hexdigest()
        if digest != row['sha256'] or len(data) != row['bytes']:
            raise ValueError('peer content failed size or hash check')
        return {'path': name, 'peer_sha256': digest, 'bytes': len(data)}
    except (OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError) as error:
        return {'path': name, 'error': str(error)}


def main(root, recovery, previous, report):
    root, recovery, previous, report = map(pathlib.Path, (root, recovery, previous, report))
    names = [line.split('`', 2)[1] for line in previous.read_text().splitlines() if '| unavailable |' in line]
    with (recovery / 'g1-m12-20261227-current-42' / 'manifest.jsonl').open() as f:
        current = {row['path']: row['clone_sha256'] for row in map(json.loads, f)}
    with (recovery / 'g1-m12-20261227-visible' / 'verification.jsonl').open() as f:
        old = {row['path']: row.get('clone_sha256') for row in map(json.loads, f) if not row.get('ok')}
    if len(names) != 17 or any(name not in current or name not in old for name in names):
        raise ValueError('unexpected retry scope')
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        rows = []
        for result in pool.map(lambda name: read(root, name), names):
            rows.append(result)
            print(f'checked {len(rows)} of {len(names)} paths', flush=True)
    counts = {'same_old': 0, 'same_current': 0, 'different_both': 0, 'unavailable': 0}
    with report.open('x') as out:
        out.write('# Peer retry for 17 paths\n\nIndividual point-in-time reads from g1-server; its tree is not proven the folded-store head. Returned bytes were hash and length checked. Missing is not proof of global absence.\n\n')
        for row in rows:
            name, digest = row['path'], row.get('peer_sha256')
            relation = 'unavailable' if digest is None else 'same_old' if digest == old[name] else 'same_current' if digest == current[name] else 'different_both'
            counts[relation] += 1
            out.write(f"- `{name}`: {relation}; `{digest or row['error']}`.\n")
    print(json.dumps(counts), flush=True)


if __name__ == '__main__':
    main(*sys.argv[1:])
