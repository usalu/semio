import importlib.util, json, pathlib, re, signal, sys, time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('checkpoint_target', pathlib.Path(__file__).with_name('checkpoint-target.py'))
checkpoint_target = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checkpoint_target)


def main(checkpoint, recovery, previous, peer_report, report, raw_output):
    if not hasattr(signal, 'setitimer'):
        raise RuntimeError('a real-time signal timer is required')
    def expired(_signal, _frame):
        raise TimeoutError('checkpoint batch exceeded ten seconds')
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 10)
    started = time.monotonic()
    recovery = pathlib.Path(recovery)
    with (recovery / 'g1-m12-20261227-current-42' / 'manifest.jsonl').open() as f:
        captured = {row['path']: row['clone_sha256'] for row in map(json.loads, f)}
    with (recovery / 'g1-m12-20261227-visible' / 'verification.jsonl').open() as f:
        old = {row['path']: row['clone_sha256'] for row in map(json.loads, f) if not row.get('ok') and 'clone_sha256' in row}
    if len(captured) != 42 or set(captured) != set(old):
        raise ValueError('unexpected preserved path set')
    observed = checkpoint_target.extract_many(checkpoint, sorted(captured))
    sample = json.loads(pathlib.Path(previous).read_text())['observation']
    sample_row = observed['rows'].get(sample['path'])
    same_checkpoint = observed['checkpoint']['generation'] == sample['checkpoint']['generation'] and observed['checkpoint']['payload_sha256'] == sample['checkpoint']['payload_sha256']
    if sample_row is None or (same_checkpoint and (sample_row['files'] != sample['files'] or sample_row['queue'] != sample['queue'] or sample_row['path_id'] != sample['path_id'])):
        raise ValueError('batch differs from the earlier single-path result')
    peer = {}
    for line in pathlib.Path(peer_report).read_text().splitlines():
        fields = [field.strip().strip('`') for field in line.split('|')]
        if len(fields) >= 7 and fields[1] in captured and re.fullmatch(r'[a-f0-9]{64}', fields[5]):
            peer[fields[1]] = fields[5]
    comparison = {}
    for path, row in observed['rows'].items():
        basis = row['queue'] if row['queue'] is not None else row['files']
        sha = basis.get('sha256') if basis else None
        matches = [label for label, digest in (('old_local_clone', old[path]), ('later_local_clone', captured[path]), ('verified_peer_sample', peer.get(path))) if sha is not None and digest == sha]
        comparison[path] = {'basis': 'queued' if row['queue'] is not None else 'files' if row['files'] is not None else 'absent', 'checkpoint_sha256': sha, 'matches': matches, 'peer_sample_available': path in peer}
    observed['method'] = {'max_checkpoint_bytes': checkpoint_target.MAX_FILE, 'chunk_bytes': checkpoint_target.CHUNK, 'wall_budget_seconds': 10, 'elapsed_seconds': time.monotonic() - started, 'reservation': 'repo tools exec --light', 'same_checkpoint_as_single': same_checkpoint}
    with pathlib.Path(raw_output).open('x') as out:
        json.dump({'observation': observed, 'comparison': comparison}, out, indent=2, ensure_ascii=False)
    with pathlib.Path(report).open('x') as out:
        out.write('# Batch local checkpoint observation\n\n')
        out.write('This is a digest-validated local checkpoint, not a current store-head assertion. The `files` column is the persisted local row; the queued row, when present, is the saved manifest row. The persisted cursor map is not the live heartbeat cut. The WAL was not replayed; a nonempty or changed WAL prevents treating this as the complete persisted state. Peer samples and local captures are observations at different times. No live or store content was changed.\n\n')
        out.write(f"Generation: {observed['checkpoint']['generation']}; payload SHA-256: `{observed['checkpoint']['payload_sha256']}`; same checkpoint as single-path observation: {same_checkpoint}.\n\n")
        out.write('Persisted `memo:cursors`:\n\n```json\n' + json.dumps(observed['cursors'], indent=2, ensure_ascii=False) + '\n```\n\n')
        out.write('| Path | Files row | Queued row | Matches of checkpoint basis | Peer sample |\n| --- | --- | --- | --- | --- |\n')
        for path, row in observed['rows'].items():
            def describe(value):
                return 'absent' if value is None else value['operation'] + ' ' + value['hlc'] + (' ' + value['sha256'] if 'sha256' in value else '')
            out.write(f"| `{path}` | `{describe(row['files'])}` | `{describe(row['queue'])}` | {', '.join(comparison[path]['matches']) or 'none'} | {'available' if path in peer else 'unavailable'} |\n")
        out.write('\nWAL observation:\n\n```json\n' + json.dumps(observed['wal'], indent=2) + '\n```\n')
    counts = {'paths': len(observed['rows']), 'files_rows': sum(row['files'] is not None for row in observed['rows'].values()), 'queue_rows': sum(row['queue'] is not None for row in observed['rows'].values()), 'absent': sum(value['basis'] == 'absent' for value in comparison.values()), 'matches_old': sum('old_local_clone' in value['matches'] for value in comparison.values()), 'matches_later': sum('later_local_clone' in value['matches'] for value in comparison.values()), 'matches_peer': sum('verified_peer_sample' in value['matches'] for value in comparison.values()), 'peer_available': len(peer), 'cursor_origins': len(observed['cursors']) if observed['cursors'] is not None else None, 'same_checkpoint_as_single': same_checkpoint, 'elapsed_seconds': observed['method']['elapsed_seconds']}
    print(json.dumps(counts), flush=True)
    signal.setitimer(signal.ITIMER_REAL, 0)


if __name__ == '__main__':
    main(*sys.argv[1:])
