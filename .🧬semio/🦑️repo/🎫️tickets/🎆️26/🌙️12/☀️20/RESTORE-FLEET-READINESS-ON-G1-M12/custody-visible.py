import ctypes, json, os, pathlib, shutil, signal, stat, subprocess, sys, tempfile, time

libc = ctypes.CDLL(None, use_errno=True)
libc.clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
libc.clonefile.restype = ctypes.c_int


def parse(data):
    parts = data.split(b'\0')
    if parts[-1]:
        raise ValueError('incomplete status stream')
    rows = []
    index = 0
    while index < len(parts) - 1:
        entry = parts[index]
        index += 1
        if len(entry) < 4 or entry[2:3] != b' ':
            raise ValueError('invalid status entry')
        state, name = entry[:2].decode('ascii'), os.fsdecode(entry[3:])
        path = pathlib.PurePosixPath(name)
        if path.is_absolute() or not name or '..' in path.parts:
            raise ValueError('unsafe path')
        old = None
        if 'R' in state or 'C' in state:
            if index >= len(parts) - 1:
                raise ValueError('missing rename source')
            old = os.fsdecode(parts[index])
            index += 1
            previous = pathlib.PurePosixPath(old)
            if previous.is_absolute() or not old or '..' in previous.parts:
                raise ValueError('unsafe rename source')
        rows.append((state, name, old))
        if len(rows) > 25000:
            raise ValueError('more than 25000 status entries')
    return rows


def enumerate_status(root, scratch):
    command = ['repo', 'tools', 'exec', '--light', 'git', '--', '--no-optional-locks', '-c', 'core.fsmonitor=false', 'status', '--porcelain=v1', '-z', '--untracked-files=all']
    with tempfile.TemporaryFile(dir=scratch) as out:
        process = subprocess.Popen(command, cwd=root, stdout=out, stderr=subprocess.DEVNULL, start_new_session=True)
        end = time.monotonic() + 30
        while process.poll() is None:
            if time.monotonic() > end or out.tell() > 8 * 1024 * 1024:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait(timeout=5)
                raise RuntimeError('status exceeded time or output limit')
            time.sleep(0.1)
        if process.returncode or out.tell() > 8 * 1024 * 1024:
            raise RuntimeError('status failed or exceeded output limit')
        out.seek(0)
        data = out.read()
    if data.startswith(b'Run '):
        data = data.partition(b'\n')[2]
    if b'\0' not in data:
        return []
    return parse(data[:data.rfind(b'\0') + 1])


def main(root, output, scratch):
    root, output, scratch = pathlib.Path(root).resolve(), pathlib.Path(output).resolve(), pathlib.Path(scratch).resolve()
    rows = enumerate_status(root, scratch)
    if output.exists() or shutil.disk_usage(output.parent).free < 5 * 1024**3:
        raise RuntimeError('output exists or less than 5 GiB is free')
    os.umask(0o077)
    output.mkdir()
    (output / 'b').mkdir()
    errors = 0
    cloned = 0
    with (output / 'manifest.jsonl').open('x') as manifest:
        for state, name, old in rows:
            item = {'path': name, 'status': state, 'old_path': old}
            if cloned % 100 == 0 and shutil.disk_usage(output).free < 5 * 1024**3:
                errors += 1
                manifest.write(json.dumps({'error': 'less than 5 GiB free', 'stopped_before': name}) + '\n')
                break
            try:
                path = root / name
                if not path.parent.resolve().is_relative_to(root):
                    raise ValueError('parent escapes worktree')
                try:
                    before = path.lstat()
                except FileNotFoundError:
                    item['kind'] = 'absent'
                else:
                    item['metadata'] = {'dev': before.st_dev, 'ino': before.st_ino, 'mode': before.st_mode, 'size': before.st_size, 'mtime_ns': before.st_mtime_ns, 'ctime_ns': before.st_ctime_ns, 'nlink': before.st_nlink}
                    if stat.S_ISLNK(before.st_mode):
                        item.update(kind='symlink', target=os.readlink(path))
                    elif stat.S_ISREG(before.st_mode):
                        ident = f'{cloned:012x}'
                        cloned += 1
                        if libc.clonefile(os.fsencode(path), os.fsencode(output / 'b' / ident), 0):
                            code = ctypes.get_errno()
                            raise OSError(code, os.strerror(code), str(path))
                        item.update(kind='file', id=ident)
                        after = path.lstat()
                        if (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns) != (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns):
                            raise RuntimeError('file changed while cloning')
                    else:
                        raise ValueError('unsupported file kind')
            except (OSError, ValueError, RuntimeError) as error:
                errors += 1
                item['error'] = str(error)
            manifest.write(json.dumps(item, ensure_ascii=True) + '\n')
            manifest.flush()
        os.fsync(manifest.fileno())
    result = {'status_entries': len(rows), 'cloned': cloned, 'errors': errors, 'verification': 'metadata only, no hashes', 'limitations': ['Git status scope only; ignored work excluded', 'not an atomic snapshot', 'same-volume custody']}
    with (output / ('incomplete.json' if errors else 'captured.json')).open('x') as out:
        json.dump(result, out, indent=2)
        out.flush()
        os.fsync(out.fileno())
    print(json.dumps(result), flush=True)
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
