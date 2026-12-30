import collections, json, os, pathlib, sys


def main(root, capture, report):
    root, capture, report = map(pathlib.Path, (root, capture, report))
    manifest = {}
    with (capture / 'manifest.jsonl').open() as f:
        for line in f:
            row = json.loads(line)
            if row.get('kind') == 'file':
                manifest[row['path']] = row
    counts = collections.Counter()
    with report.open('x') as out, (capture / 'verification.jsonl').open() as f:
        out.write('# Visible capture differences\n\nThese observations compare current source metadata with the original capture. The retained clone hash and later source hash differ for each listed item. Current metadata can change again; this does not establish semantic reconciliation.\n\n')
        for line in f:
            row = json.loads(line)
            if row.get('ok'):
                continue
            path = row['path']
            captured = manifest[path]['metadata']
            try:
                s = (root / path).lstat()
                current = {'dev': s.st_dev, 'ino': s.st_ino, 'size': s.st_size, 'mtime_ns': s.st_mtime_ns, 'ctime_ns': s.st_ctime_ns}
                changed = [key for key, value in current.items() if value != captured[key]]
                state = 'changed metadata' if changed else 'same metadata'
                detail = ', '.join(changed) or 'none'
            except OSError as error:
                state, detail = 'unavailable', str(error)
            counts[state] += 1
            out.write(f'- `{path}`: {state}; fields: {detail}.\n')
    print(json.dumps(dict(counts)))


if __name__ == '__main__':
    main(*sys.argv[1:])
