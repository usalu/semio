import base64, ctypes, errno, hashlib, json, os, pathlib, shutil, sqlite3, stat, sys, time

libc = ctypes.CDLL(None, use_errno=True)
libc.clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
libc.clonefile.restype = ctypes.c_int
libc.listxattr.argtypes = [ctypes.c_char_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int]
libc.listxattr.restype = ctypes.c_ssize_t
libc.getxattr.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.c_uint32, ctypes.c_int]
libc.getxattr.restype = ctypes.c_ssize_t
libc.acl_get_link_np.argtypes = [ctypes.c_char_p, ctypes.c_int]
libc.acl_get_link_np.restype = ctypes.c_void_p
libc.acl_to_text.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_ssize_t)]
libc.acl_to_text.restype = ctypes.c_void_p
libc.acl_free.argtypes = [ctypes.c_void_p]


def acl(path):
    ctypes.set_errno(0)
    value = libc.acl_get_link_np(os.fsencode(path), 0x100)
    if not value:
        code = ctypes.get_errno()
        if code == errno.ENOENT:
            return None
        raise OSError(code, os.strerror(code), str(path))
    try:
        length = ctypes.c_ssize_t()
        text = libc.acl_to_text(value, ctypes.byref(length))
        if not text:
            code = ctypes.get_errno()
            raise OSError(code, os.strerror(code), str(path))
        try:
            return base64.b64encode(ctypes.string_at(text, length.value)).decode()
        finally:
            libc.acl_free(text)
    finally:
        libc.acl_free(value)


def xattrs(path):
    path = os.fsencode(path)
    size = libc.listxattr(path, None, 0, 1)
    if size < 0:
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code), os.fsdecode(path))
    if not size:
        return {}
    data = ctypes.create_string_buffer(size)
    actual = libc.listxattr(path, data, size, 1)
    if actual != size:
        raise RuntimeError('extended attributes changed while reading')
    result = {}
    for name in sorted(data.raw[:actual].split(b'\0')):
        if not name:
            continue
        size = libc.getxattr(path, name, None, 0, 0, 1)
        if size < 0:
            code = ctypes.get_errno()
            raise OSError(code, os.strerror(code), os.fsdecode(path))
        value = ctypes.create_string_buffer(size)
        actual = libc.getxattr(path, name, value, size, 0, 1)
        if actual != size:
            raise RuntimeError('extended attribute changed while reading')
        result[os.fsdecode(name)] = base64.b64encode(value.raw[:actual]).decode()
    return result


def metadata(path):
    s = os.lstat(path)
    attrs = xattrs(path)
    return {'dev': s.st_dev, 'ino': s.st_ino, 'mode': s.st_mode, 'uid': s.st_uid, 'gid': s.st_gid, 'nlink': s.st_nlink, 'size': s.st_size, 'mtime_ns': s.st_mtime_ns, 'ctime_ns': s.st_ctime_ns, 'flags': s.st_flags, 'xattrs': attrs, 'acl': acl(path)}


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb', buffering=0) as f:
        while data := f.read(1024 * 1024):
            h.update(data)
    return h.hexdigest()


def clone(source, target):
    if libc.clonefile(os.fsencode(source), os.fsencode(target), 0):
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code), str(source))


class StorageLimit(Exception):
    pass


def main(root, output, capture_mode='full'):
    root = pathlib.Path(root).resolve(strict=True)
    output = pathlib.Path(output).resolve()
    if output.exists() or capture_mode not in ('full', 'source'):
        raise ValueError('output must be a new directory and mode must be full or source')
    os.umask(0o077)
    if shutil.disk_usage(output.parent).free < 5 * 1024**3:
        raise RuntimeError('less than 5 GiB free')
    output.mkdir()
    (output / 'b').mkdir()
    manifest_path = output / 'manifest.jsonl'
    manifest = manifest_path.open('x', encoding='utf8')
    errors = []
    db = sqlite3.connect(output / 'index.sqlite')
    db.execute('create table observed (path text, metadata text, names text)')
    db.execute('create table links (dev integer, ino integer, id text, sha text, primary key (dev, ino))')
    count = 0
    unique_count = 0
    next_id = 0
    start = time.time_ns()
    root_dev = os.lstat(root).st_dev

    def emit(row):
        manifest.write(json.dumps(row, ensure_ascii=True, separators=(',', ':')) + '\n')

    def failed(path, error):
        errors.append(str(path))
        emit({'kind': 'error', 'path': str(path), 'error': str(error)})

    def walk(path):
        nonlocal count, next_id, unique_count
        rel = str(path.relative_to(root))
        if path == output:
            emit({'kind': 'excluded', 'path': rel, 'reason': 'output'})
            return
        if capture_mode == 'source' and rel == '.git':
            emit({'kind': 'excluded', 'path': rel, 'reason': 'separate-git-custody'})
            return
        try:
            before = metadata(path)
            if before['dev'] != root_dev:
                cache_mount = capture_mode == 'source' and rel == '.cache/b/p/m'
                emit({'kind': 'excluded', 'path': rel, 'reason': 'mounted-build-cache' if cache_mount else 'unclassified-mount', 'metadata': before})
                if not cache_mount:
                    errors.append(rel)
                return
            mode = before['mode']
            if stat.S_ISDIR(mode):
                names = sorted(os.listdir(path), key=lambda name: (path == root and name == '.cache', name))
                emit({'kind': 'directory', 'path': rel, 'metadata': before})
                db.execute('insert into observed values (?, ?, ?)', (str(path), json.dumps(before), json.dumps(names)))
                for name in names:
                    walk(path / name)
            elif stat.S_ISLNK(mode):
                target = os.readlink(path)
                if metadata(path) != before:
                    raise RuntimeError('symlink changed while reading')
                emit({'kind': 'symlink', 'path': rel, 'target': target, 'metadata': before})
                db.execute('insert into observed values (?, ?, null)', (str(path), json.dumps(before)))
            elif stat.S_ISREG(mode):
                key = (before['dev'], before['ino'])
                linked = db.execute('select id, sha from links where dev=? and ino=?', key).fetchone()
                if linked is None:
                    if unique_count % 1000 == 0 and shutil.disk_usage(output).free < 5 * 1024**3:
                        raise StorageLimit('less than 5 GiB free; stopping')
                    ident = f'{next_id:012x}'
                    next_id += 1
                    destdir = output / 'b' / ident[:2]
                    destdir.mkdir(exist_ok=True)
                    dest = destdir / ident
                    clone(path, dest)
                    emit({'kind': 'clone-created', 'path': rel, 'id': ident, 'metadata': before})
                    manifest.flush()
                    source_hash = digest(path)
                    clone_hash = digest(dest)
                    if source_hash != clone_hash or metadata(path) != before:
                        emit({'kind': 'raced-file', 'path': rel, 'id': ident, 'clone_sha256': clone_hash, 'source_sha256': source_hash, 'metadata': before})
                        errors.append(rel)
                        return
                    linked = (ident, source_hash)
                    db.execute('insert into links values (?, ?, ?, ?)', (*key, ident, source_hash))
                    unique_count += 1
                ident, sha = linked
                if metadata(path) != before:
                    raise RuntimeError('hard link changed while reading')
                emit({'kind': 'file', 'path': rel, 'id': ident, 'sha256': sha, 'metadata': before})
                db.execute('insert into observed values (?, ?, null)', (str(path), json.dumps(before)))
                count += 1
                if count % 1000 == 0:
                    manifest.flush()
                    db.commit()
                    print(f'captured {count} files, {len(errors)} errors', flush=True)
            else:
                emit({'kind': 'unsupported', 'path': rel, 'metadata': before})
                errors.append(rel)
        except (OSError, RuntimeError) as error:
            failed(rel, error)

    try:
        walk(root)
    except StorageLimit as error:
        failed('.', error)
    db.commit()
    print('checking captured entries', flush=True)
    for path_text, metadata_json, names_json in db.execute('select path, metadata, names from observed'):
        path = pathlib.Path(path_text)
        before = json.loads(metadata_json)
        names = json.loads(names_json) if names_json is not None else None
        try:
            if metadata(path) != before or (names is not None and sorted(os.listdir(path)) != sorted(names)):
                raise RuntimeError('changed since capture')
        except (OSError, RuntimeError) as error:
            failed(path.relative_to(root), error)
    db.close()
    manifest.flush()
    os.fsync(manifest.fileno())
    manifest.close()
    result = {'version': 1, 'source': str(root), 'started_ns': start, 'finished_ns': time.time_ns(), 'files': count, 'blobs': unique_count, 'errors': len(errors), 'manifest_sha256': digest(manifest_path), 'limitations': ['not an atomic snapshot', 'some filesystem-specific metadata may not be captured']}
    name = 'complete.json' if not errors else 'incomplete.json'
    with (output / name).open('x') as f:
        json.dump(result, f, indent=2)
        f.flush()
        os.fsync(f.fileno())
    print(json.dumps(result), flush=True)
    return 1 if errors else 0


if __name__ == '__main__':
    if len(sys.argv) not in (3, 4):
        raise SystemExit('usage: custody.py SOURCE NEW_OUTPUT [full|source]')
    raise SystemExit(main(*sys.argv[1:]))
