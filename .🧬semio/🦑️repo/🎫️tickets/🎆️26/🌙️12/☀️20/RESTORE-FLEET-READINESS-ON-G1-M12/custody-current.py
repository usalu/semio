import importlib.util, json, os, pathlib, shutil, stat, sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('custody', pathlib.Path(__file__).with_name('custody.py'))
custody = importlib.util.module_from_spec(spec)
spec.loader.exec_module(custody)


def main(root, old, output, scope='current versions of visible verification differences; not an atomic or independent backup'):
    root, old, output = map(lambda value: pathlib.Path(value).resolve(), (root, old, output))
    with (old / 'verification.jsonl').open() as f:
        names = [row['path'] for row in map(json.loads, f) if not row.get('ok')]
    if not names or len(names) > 100 or output.exists() or shutil.disk_usage(output.parent).free < 5 * 1024**3:
        raise RuntimeError('invalid scope, existing destination or insufficient free space')
    inputs = []
    preflight_errors = []
    for name in names:
        try:
            path = root / name
            if not path.parent.resolve().is_relative_to(root):
                raise RuntimeError('source escapes worktree')
            meta = custody.metadata(path)
            if not stat.S_ISREG(meta['mode']):
                raise RuntimeError('source is not a regular file')
            inputs.append((name, path, meta))
        except (OSError, RuntimeError) as error:
            preflight_errors.append({'path': name, 'error': str(error)})
    if sum(meta['size'] for _, _, meta in inputs) > 128 * 1024**2:
        raise RuntimeError('source scope exceeds 128 MiB')
    os.umask(0o077)
    output.mkdir()
    (output / 'b').mkdir()
    errors = len(preflight_errors)
    with (output / 'manifest.jsonl').open('x') as out:
        for row in preflight_errors:
            out.write(json.dumps(row, ensure_ascii=True) + '\n')
        for index, (name, path, before) in enumerate(inputs):
            ident = f'{index:012x}'
            row = {'path': name, 'id': ident, 'metadata': before}
            try:
                dest = output / 'b' / ident
                custody.clone(path, dest)
                row['clone_sha256'] = custody.digest(dest)
                row['source_sha256'] = custody.digest(path)
                row['stable'] = before == custody.metadata(path) and row['clone_sha256'] == row['source_sha256']
                if not row['stable']:
                    errors += 1
            except (OSError, RuntimeError) as error:
                errors += 1
                row['error'] = str(error)
            out.write(json.dumps(row, ensure_ascii=True) + '\n')
            out.flush()
        os.fsync(out.fileno())
    result = {'attempted': len(names), 'files': len(inputs), 'errors': errors, 'source_bytes': sum(meta['size'] for _, _, meta in inputs), 'scope': scope}
    with (output / ('incomplete.json' if errors else 'captured.json')).open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps(result), flush=True)
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
