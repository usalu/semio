import collections, json, pathlib, sys


def main(source, visible, report):
    source, visible, report = map(pathlib.Path, (source, visible, report))
    if not ((source / 'complete.json').exists() or (source / 'incomplete.json').exists()):
        raise RuntimeError('source capture has no terminal receipt')
    wanted = {}
    with (visible / 'manifest.jsonl').open() as f:
        for line in f:
            row = json.loads(line)
            if row.get('kind') == 'file':
                wanted[row['path']] = row
    found = {}
    exceptions = []
    visible_hashes = {}
    verification = visible / 'verification.jsonl'
    if verification.exists():
        with verification.open() as f:
            for line in f:
                row = json.loads(line)
                if 'clone_sha256' in row:
                    visible_hashes[row['path']] = row['clone_sha256']
    with (source / 'manifest.jsonl').open() as f:
        for line in f:
            row = json.loads(line)
            path = row.get('path')
            if row.get('kind') in ('error', 'raced-file', 'unsupported', 'excluded'):
                exceptions.append((row.get('kind'), path, row.get('reason') or row.get('error', '')))
            if path in wanted and row.get('kind') == 'file':
                found[path] = row
    counts = collections.defaultdict(collections.Counter)
    unmatched = []
    hash_mismatch = []
    for path, before in wanted.items():
        current = found.get(path)
        category = path.split('/', 1)[0]
        if current is None:
            state = 'missing'
        else:
            keys = ('dev', 'ino', 'size', 'mtime_ns', 'ctime_ns')
            state = 'same metadata' if all(before['metadata'][key] == current['metadata'][key] for key in keys) else 'changed metadata'
        counts[category][state] += 1
        if current is not None and path in visible_hashes:
            hash_state = 'same hash' if visible_hashes[path] == current['sha256'] else 'different hash'
            counts[category][hash_state] += 1
            if hash_state == 'different hash':
                hash_mismatch.append(path)
        if state != 'same metadata':
            unmatched.append((path, state))
    with report.open('x') as out:
        out.write('# Source capture and visible-work comparison\n\n')
        out.write('Metadata and captured clone hashes compare observations at different times; matching evidence does not establish an atomic snapshot. Source file rows contain source/clone SHA-256 checks at capture time.\n\n')
        out.write('| Top level | Same metadata | Changed metadata | Missing | Same clone hash | Different clone hash |\n| --- | ---: | ---: | ---: | ---: | ---: |\n')
        for category, count in sorted(counts.items()):
            out.write(f"| {category.replace('|', chr(92) + '|')} | {count['same metadata']} | {count['changed metadata']} | {count['missing']} | {count['same hash']} | {count['different hash']} |\n")
        out.write(f'\nSource capture exceptions: {len(exceptions)}. Visible paths without matching metadata: {len(unmatched)}.\n\n')
        for kind, path, detail in exceptions:
            out.write(f'- Source {kind}: `{path}` {detail}\n')
        for path, state in unmatched:
            out.write(f'- Visible {state}: `{path}`\n')
        for path in hash_mismatch:
            out.write(f'- Clone hash differs: `{path}`\n')
    print(json.dumps({'visible': len(wanted), 'same_metadata': sum(c['same metadata'] for c in counts.values()), 'changed_metadata': sum(c['changed metadata'] for c in counts.values()), 'missing': sum(c['missing'] for c in counts.values()), 'same_hash': sum(c['same hash'] for c in counts.values()), 'different_hash': len(hash_mismatch), 'source_exceptions': len(exceptions)}, ensure_ascii=True))


if __name__ == '__main__':
    main(*sys.argv[1:])
