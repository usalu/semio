import hashlib, json, os, pathlib, sys, time


def digest(path):
    value = hashlib.sha256()
    with path.open('rb', buffering=0) as source:
        while data := source.read(1024 * 1024):
            value.update(data)
    return value.hexdigest()


def signature(path):
    s = path.lstat()
    return (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns)


def main(root, capture):
    root, capture = pathlib.Path(root).resolve(), pathlib.Path(capture).resolve()
    rows = (json.loads(line) for line in (capture / 'manifest.jsonl').open())
    output = (capture / 'verification.jsonl').open('x')
    checked = 0
    errors = 0
    for row in rows:
        if row.get('kind') != 'file':
            continue
        try:
            source = root / row['path']
            clone = capture / 'b' / row['id']
            clone_hash = digest(clone)
            before = signature(source)
            meta = row['metadata']
            expected = (meta['dev'], meta['ino'], meta['size'], meta['mtime_ns'], meta['ctime_ns'])
            source_hash = digest(source)
            after = signature(source)
            ok = before == after == expected and clone_hash == source_hash
            result = {'path': row['path'], 'id': row['id'], 'clone_sha256': clone_hash, 'source_sha256': source_hash, 'ok': ok}
            if not ok:
                errors += 1
        except OSError as error:
            errors += 1
            result = {'path': row['path'], 'id': row['id'], 'error': str(error), 'ok': False}
        output.write(json.dumps(result, ensure_ascii=True) + '\n')
        output.flush()
        checked += 1
        if checked % 100 == 0:
            print(f'verified {checked} files, {errors} errors', flush=True)
    output.flush()
    os.fsync(output.fileno())
    output.close()
    result = {'checked': checked, 'errors': errors, 'finished_ns': time.time_ns(), 'scope': 'only cloned regular files; not an atomic snapshot'}
    with (capture / 'verification-result.json').open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps(result), flush=True)
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
