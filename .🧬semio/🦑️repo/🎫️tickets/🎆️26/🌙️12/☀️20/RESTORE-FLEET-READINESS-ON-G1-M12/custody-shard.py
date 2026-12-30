import hashlib, json, os, pathlib, sys


def signature(path):
    s = path.lstat()
    return (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns)


def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        while data := f.read(1024 * 1024):
            h.update(data)
    return h.hexdigest()


def main(root, capture):
    root, capture = pathlib.Path(root).resolve(), pathlib.Path(capture).resolve()
    checked = 0
    errors = 0
    size = 0
    with (capture / 'manifest.jsonl').open() as manifest, (capture / 'verification-tracked-shard.jsonl').open('x') as out:
        for line in manifest:
            row = json.loads(line)
            if row.get('kind') != 'file' or row.get('status') == '??':
                continue
            length = row['metadata']['size']
            if length > 1024 * 1024 or size + length > 32 * 1024 * 1024:
                continue
            meta = row['metadata']
            expected = (meta['dev'], meta['ino'], meta['size'], meta['mtime_ns'], meta['ctime_ns'])
            try:
                source, clone = root / row['path'], capture / 'b' / row['id']
                before = signature(source)
                clone_hash, source_hash = digest(clone), digest(source)
                ok = before == signature(source) == expected and clone_hash == source_hash
                result = {'path': row['path'], 'clone_sha256': clone_hash, 'source_sha256': source_hash, 'ok': ok}
            except OSError as error:
                result = {'path': row['path'], 'error': str(error), 'ok': False}
            errors += not result['ok']
            out.write(json.dumps(result, ensure_ascii=True) + '\n')
            checked += 1
            size += length
            if checked >= 50:
                break
        out.flush()
        os.fsync(out.fileno())
    result = {'checked': checked, 'errors': errors, 'source_bytes': size, 'scope': 'first 50 eligible tracked regular files only'}
    with (capture / 'verification-tracked-shard-result.json').open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps(result), flush=True)
    return bool(errors) or checked == 0


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
