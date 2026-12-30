import base64, hashlib, json, pathlib, subprocess, sys, time


def checked(row):
    data = base64.b64decode(row['base64'], validate=True)
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != row['bytes'] or digest != row['sha256']:
        raise ValueError('peer content failed size or hash check')
    return digest


def main(root, recovery, report):
    root, recovery, report = map(pathlib.Path, (root, recovery, report))
    with (recovery / 'g1-m12-20261227-current-42' / 'manifest.jsonl').open() as f:
        current = [json.loads(line) for line in f]
    with (recovery / 'g1-m12-20261227-visible' / 'verification.jsonl').open() as f:
        old = {row['path']: row.get('clone_sha256') for row in map(json.loads, f) if not row.get('ok')}
    if len(current) != 42 or set(old) != {row['path'] for row in current}:
        raise RuntimeError('preserved variant scope changed')
    results = []
    for offset in range(0, len(current), 4):
        batch = current[offset:offset + 4]
        paths = [row['path'] for row in batch]
        request = json.dumps({'paths': paths}, ensure_ascii=False)
        try:
            run = subprocess.run(['repo', 'fleet', 'mesh', 'call', 'g1-server', 'read', '--input=' + request, '--json'], cwd=root, capture_output=True, text=True, timeout=30)
            response = next(json.loads(line) for line in run.stdout.splitlines() if line.startswith('{'))
            if run.returncode or not response.get('ok'):
                raise RuntimeError('peer read refused')
            peer = {row['path']: row for row in response['result']['rows']}
        except (OSError, ValueError, RuntimeError, StopIteration, KeyError, subprocess.TimeoutExpired) as error:
            peer = {}
            failure = str(error)
        else:
            failure = 'peer did not return path'
        for row in batch:
            name = row['path']
            item = {'path': name, 'old': old[name], 'current': row['clone_sha256']}
            try:
                result = peer.get(name)
                if result is None:
                    raise ValueError(failure)
                item['peer'] = checked(result)
                item['peer_mtime_ms'] = result.get('mtimeMs')
            except (ValueError, KeyError, TypeError) as error:
                item['error'] = str(error)
            results.append(item)
        print(f'checked {len(results)} of {len(current)} paths', flush=True)
    counts = {'same_old': 0, 'same_current': 0, 'same_both': 0, 'different_both': 0, 'unavailable': 0}
    for row in results:
        peer = row.get('peer')
        state = 'unavailable' if peer is None else 'same_both' if peer == row['old'] == row['current'] else 'same_old' if peer == row['old'] else 'same_current' if peer == row['current'] else 'different_both'
        row['relation'] = state
        counts[state] += 1
    with report.open('x') as out:
        out.write('# Peer comparison of 42 preserved paths\n\n')
        out.write('Read-only observations from g1-server; its tree is not proven to be an atomic or current folded-store head. Each returned byte string was independently SHA-256 and length checked. Old and current refer to the two protected local captures, not semantic authorship.\n\n')
        out.write('| Path | Relation | Old hash | Current hash | Peer hash or error |\n| --- | --- | --- | --- | --- |\n')
        for row in results:
            out.write(f"| `{row['path']}` | {row['relation']} | `{row['old']}` | `{row['current']}` | `{row.get('peer', row.get('error'))}` |\n")
        out.write('\nPeer reads were taken over multiple calls; other workers may have written between calls. No file was restored or published.\n')
    print(json.dumps({'counts': counts, 'completed_ms': int(time.time() * 1000)}), flush=True)


if __name__ == '__main__':
    main(*sys.argv[1:])
