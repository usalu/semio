import importlib.util, json, os, pathlib, shutil, stat, sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('custody', pathlib.Path(__file__).with_name('custody.py'))
custody = importlib.util.module_from_spec(spec)
spec.loader.exec_module(custody)


def main(root, baseline, output):
    root, baseline, output = map(lambda value: pathlib.Path(value).resolve(), (root, baseline, output))
    previous = {}
    with (baseline / 'manifest.jsonl').open() as f:
        for line in f:
            row = json.loads(line)
            if row.get('kind') in ('file', 'symlink') and row.get('path', '').startswith('.cache/f/lost/'):
                previous[row['path']] = row['metadata']
    lost = root / '.cache/f/lost'
    if not lost.is_dir() or output.exists() or shutil.disk_usage(output.parent).free < 5 * 1024**3:
        raise RuntimeError('lost tree absent, output exists or insufficient space')
    keys = ('dev', 'ino', 'size', 'mtime_ns', 'ctime_ns')
    selected, errors = [], []
    def failed(error):
        errors.append({'path': error.filename, 'reason': str(error)})

    for folder, dirs, files in os.walk(lost, followlinks=False, onerror=failed):
        folder = pathlib.Path(folder)
        for name in sorted(dirs + files):
            path = folder / name
            try:
                meta = custody.metadata(path)
                if stat.S_ISDIR(meta['mode']):
                    continue
                rel = str(path.relative_to(root))
                if not (stat.S_ISREG(meta['mode']) or stat.S_ISLNK(meta['mode'])):
                    errors.append({'path': rel, 'reason': 'unsupported'})
                    continue
                before = previous.get(rel)
                if before is None or any(before.get(key) != meta[key] for key in keys):
                    selected.append((rel, path, meta))
            except OSError as error:
                errors.append({'path': str(path.relative_to(root)), 'reason': str(error)})
        if len(selected) + len(errors) > 10000:
            raise RuntimeError('more than 10000 changed entries')
    size = sum(meta['size'] for _, _, meta in selected if stat.S_ISREG(meta['mode']))
    if size > 128 * 1024**2:
        raise RuntimeError('changed regular files exceed 128 MiB')
    os.umask(0o077)
    output.mkdir()
    (output / 'b').mkdir()
    with (output / 'manifest.jsonl').open('x') as out:
        for index, (rel, path, before) in enumerate(selected):
            row = {'path': rel, 'metadata': before}
            try:
                if stat.S_ISLNK(before['mode']):
                    row.update(kind='symlink', target=os.readlink(path), stable=before == custody.metadata(path))
                else:
                    ident = f'{index:012x}'
                    dest = output / 'b' / ident
                    custody.clone(path, dest)
                    row.update(kind='file', id=ident, clone_sha256=custody.digest(dest), source_sha256=custody.digest(path))
                    row['stable'] = before == custody.metadata(path) and row['clone_sha256'] == row['source_sha256']
                if not row['stable']:
                    errors.append({'path': rel, 'reason': 'changed during capture'})
            except (OSError, RuntimeError) as error:
                errors.append({'path': rel, 'reason': str(error)})
                row['error'] = str(error)
            out.write(json.dumps(row, ensure_ascii=True) + '\n')
            out.flush()
        os.fsync(out.fileno())
    result = {'selected': len(selected), 'source_bytes': size, 'errors': errors, 'scope': 'lost entries new or metadata-changed since Git/state custody; not an atomic or independent backup'}
    with (output / ('incomplete.json' if errors else 'captured.json')).open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps({'selected': len(selected), 'source_bytes': size, 'errors': len(errors)}), flush=True)
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
