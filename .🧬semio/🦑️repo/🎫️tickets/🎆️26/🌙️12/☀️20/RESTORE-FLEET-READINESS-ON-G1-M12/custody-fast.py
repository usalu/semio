import ctypes, json, os, pathlib, shutil, stat, sys, time

libc = ctypes.CDLL(None, use_errno=True)
libc.clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
libc.clonefile.restype = ctypes.c_int


def main(root, output):
    root = pathlib.Path(root).resolve(strict=True)
    output = pathlib.Path(output).resolve()
    if output.exists() or shutil.disk_usage(output.parent).free < 5 * 1024**3:
        raise RuntimeError('output exists or less than 5 GiB is free')
    os.umask(0o077)
    output.mkdir()
    (output / 'b').mkdir()
    manifest = (output / 'manifest.jsonl').open('x')
    errors = []
    visited = 0
    files = 0
    start = time.time_ns()
    dev = os.lstat(root).st_dev

    def emit(row):
        manifest.write(json.dumps(row, ensure_ascii=True) + '\n')
        manifest.flush()

    def scan(path):
        nonlocal visited, files
        rel = str(path.relative_to(root))
        try:
            if visited >= 25000 or shutil.disk_usage(output).free < 5 * 1024**3:
                raise OverflowError('entry or free-space limit')
            visited += 1
            before = os.lstat(path)
            meta = {'dev': before.st_dev, 'ino': before.st_ino, 'mode': before.st_mode, 'uid': before.st_uid, 'gid': before.st_gid, 'nlink': before.st_nlink, 'size': before.st_size, 'mtime_ns': before.st_mtime_ns, 'ctime_ns': before.st_ctime_ns, 'flags': before.st_flags}
            if before.st_dev != dev:
                errors.append(rel)
                emit({'kind': 'mount', 'path': rel, 'metadata': meta})
            elif stat.S_ISDIR(before.st_mode):
                entries = sorted(os.listdir(path))
                emit({'kind': 'directory', 'path': rel, 'metadata': meta})
                for name in entries:
                    scan(path / name)
                after = os.lstat(path)
                if before.st_mtime_ns != after.st_mtime_ns or before.st_ino != after.st_ino or entries != sorted(os.listdir(path)):
                    errors.append(rel)
                    emit({'kind': 'race', 'path': rel})
            elif stat.S_ISLNK(before.st_mode):
                emit({'kind': 'symlink', 'path': rel, 'target': os.readlink(path), 'metadata': meta})
            elif stat.S_ISREG(before.st_mode):
                ident = f'{files:012x}'
                files += 1
                dest = output / 'b' / ident
                if libc.clonefile(os.fsencode(path), os.fsencode(dest), 0):
                    code = ctypes.get_errno()
                    raise OSError(code, os.strerror(code), str(path))
                emit({'kind': 'file', 'path': rel, 'id': ident, 'metadata': meta})
                after = os.lstat(path)
                if (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns) != (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns):
                    errors.append(rel)
                    emit({'kind': 'race', 'path': rel})
                if files % 1000 == 0:
                    print(f'cloned {files} files, {len(errors)} errors', flush=True)
            else:
                emit({'kind': 'special', 'path': rel, 'metadata': meta})
                errors.append(rel)
        except FileNotFoundError:
            emit({'kind': 'missing', 'path': rel})
            errors.append(rel)
        except OSError as error:
            emit({'kind': 'error', 'path': rel, 'error': str(error)})
            errors.append(rel)

    required = ['.git', '.cache/f/lost', '.cache/f/conflicts', '.cache/f/quarantine', '.cache/f/state.ckp', '.cache/f/state.ckp.prev', '.cache/f/state.wal', '.cache/f/state.wal.prev', '.cache/f/machine.json', '.cache/f/sync.json', '.cache/f/conflicts.json', '.cache/f/held-stale.jsonl', '.cache/f/replica-cut.json', '.cache/f/replica-segments.json']
    try:
        for path in required:
            if (root / path).exists() or (root / path).is_symlink():
                scan(root / path)
            else:
                emit({'kind': 'absent', 'path': path})
    except OverflowError as error:
        errors.append(str(error))
        emit({'kind': 'limit', 'error': str(error)})
    manifest.flush()
    os.fsync(manifest.fileno())
    manifest.close()
    result = {'source': str(root), 'started_ns': start, 'finished_ns': time.time_ns(), 'entries': visited, 'files': files, 'errors': errors, 'verification': 'metadata only; hashes not checked', 'limitations': ['not an atomic snapshot', 'same volume, not independent backup', 'not all replica state or worktree content captured']}
    with (output / ('incomplete.json' if errors else 'captured.json')).open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps(result), flush=True)
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
