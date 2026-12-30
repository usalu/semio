import hashlib, json, math, os, pathlib, re, signal, struct, sys, time

HEADER = 96
ENTRY = 32
CHUNK = 1024 * 1024
MAX_FILE = 300 * 1024**2


def signature(path):
    try:
        s = path.stat()
        return {'dev': s.st_dev, 'ino': s.st_ino, 'size': s.st_size, 'mtime_ns': s.st_mtime_ns, 'ctime_ns': s.st_ctime_ns}
    except FileNotFoundError:
        return None


def read_at(stream, offset, length):
    stream.seek(offset)
    data = stream.read(length)
    if len(data) != length:
        raise ValueError('short checkpoint read')
    return data


def extract_many(path, targets):
    path = pathlib.Path(path)
    wal = path.with_name('state.wal')
    before_wal = signature(wal)
    before = signature(path)
    if before is None or before['size'] < HEADER or before['size'] > MAX_FILE:
        raise ValueError('checkpoint absent or outside bounds')
    if not targets or len(targets) > 42 or len(set(targets)) != len(targets):
        raise ValueError('invalid target count')
    needles = {target: target.encode('utf8') for target in targets}
    if any(not value or len(value) > 65535 for value in needles.values()):
        raise ValueError('invalid target')
    max_needle = max(map(len, needles.values()))
    with path.open('rb', buffering=0) as f:
        opened = os.fstat(f.fileno())
        if (opened.st_dev, opened.st_ino) != (before['dev'], before['ino']):
            raise ValueError('checkpoint replaced before open')
        header = f.read(HEADER)
        magic, version, generation, paths, files, queued, parts, payload = struct.unpack_from('<8sIIIIIIQ', header)
        if magic != b'SEMIOSNP' or version != 1 or parts > 256 or paths > 5000000:
            raise ValueError('unsupported checkpoint header')
        if header[72:80] != hashlib.sha256(header[:72]).digest()[:8] or any(header[80:]):
            raise ValueError('checkpoint header checksum')
        if payload != before['size'] - HEADER or parts * ENTRY > payload:
            raise ValueError('checkpoint length')
        directory = f.read(parts * ENTRY)
        if len(directory) != parts * ENTRY:
            raise ValueError('short directory')
        sections = {}
        offset = HEADER + len(directory)
        for index in range(parts):
            data = directory[index * ENTRY:(index + 1) * ENTRY]
            raw, length = data[:24], struct.unpack_from('<Q', data, 24)[0]
            name = raw.split(b'\0', 1)[0].decode('ascii')
            if not name or name in sections or offset + length > before['size']:
                raise ValueError('invalid section directory')
            sections[name] = (offset, length)
            offset += length
        if offset != before['size']:
            raise ValueError('section lengths do not cover checkpoint')
        required = ('meta', 'origins', 'book.starts', 'book.lengths', 'book.pages', 'files.flags', 'files.ms', 'files.counter', 'files.origin', 'files.bytes', 'files.sha', 'files.mtime', 'files.seen', 'files.targets', 'queue.ids', 'queue.flags', 'queue.ms', 'queue.counter', 'queue.origin', 'queue.bytes', 'queue.sha', 'queue.targets')
        if any(name not in sections for name in required) or sections['origins'][1] > 1024 * 1024:
            raise ValueError('missing or oversized required section')
        if sections['book.starts'][1] != paths * 8 or sections['book.lengths'][1] != paths * 2 or sections['queue.ids'][1] % 4:
            raise ValueError('path or queue column size')
        digest = hashlib.sha256(directory)
        f.seek(HEADER + len(directory))
        matches = {target: [] for target in targets}
        origins = b''
        cursor_bytes = b''
        for name, (start, length) in sections.items():
            remaining = length
            scanned = 0
            carry = b''
            while remaining:
                chunk = f.read(min(CHUNK, remaining))
                if not chunk:
                    raise ValueError('short checkpoint payload')
                digest.update(chunk)
                if name == 'origins':
                    origins += chunk
                if name == 'memo:cursors':
                    if length > 1024 * 1024:
                        raise ValueError('oversized cursor memo')
                    cursor_bytes += chunk
                if name == 'book.pages':
                    combined = carry + chunk
                    for target, needle in needles.items():
                        position = 0
                        while True:
                            position = combined.find(needle, position)
                            if position < 0:
                                break
                            if position + len(needle) > len(carry):
                                matches[target].append(scanned - len(carry) + position)
                            if len(matches[target]) > 100:
                                raise ValueError('too many target candidates')
                            position += 1
                    carry = combined[-(max_needle - 1):] if max_needle > 1 else b''
                scanned += len(chunk)
                remaining -= len(chunk)
        if digest.digest() != header[40:72]:
            raise ValueError('checkpoint payload checksum')
        origins = origins.decode('utf8').split('\n') if origins else []
        cursors = json.loads(cursor_bytes) if cursor_bytes else None
        if cursors is not None and (not isinstance(cursors, dict) or len(cursors) > 512 or any(not isinstance(origin, str) or not isinstance(row, dict) or set(row) != {'segment', 'bytes'} or any(type(row[key]) is not int or row[key] < 0 for key in ('segment', 'bytes')) for origin, row in cursors.items())):
            raise ValueError('invalid cursor memo')
        meta_offset, meta_size = sections['meta']
        if meta_size < 24:
            raise ValueError('short metadata')
        file_rows = struct.unpack('<d', read_at(f, meta_offset + 16, 8))[0]
        if not math.isfinite(file_rows) or file_rows < 0 or int(file_rows) != file_rows or file_rows > paths:
            raise ValueError('invalid file row count')
        file_rows = int(file_rows)
        qrows = sections['queue.ids'][1] // 4
        for prefix, rows, columns in (('files', file_rows, {'flags': 1, 'ms': 8, 'counter': 4, 'origin': 2, 'bytes': 8, 'sha': 32, 'mtime': 8, 'seen': 8}), ('queue', qrows, {'flags': 1, 'ms': 8, 'counter': 4, 'origin': 2, 'bytes': 8, 'sha': 32})):
            if any(sections[f'{prefix}.{name}'][1] != rows * width for name, width in columns.items()):
                raise ValueError('column row counts disagree')
        candidates = {}
        for target, positions in matches.items():
            for position in positions:
                candidates.setdefault(position, []).append(target)
        ids = {target: [] for target in targets}
        starts_offset, starts_size = sections['book.starts']
        f.seek(starts_offset)
        index = 0
        while index < paths:
            n = min(65536, paths - index)
            raw = f.read(n * 8)
            if len(raw) != n * 8:
                raise ValueError('short book starts')
            for position, (start,) in enumerate(struct.iter_unpack('<d', raw)):
                if start in candidates:
                    for target in candidates[start]:
                        ids[target].append((index + position, int(start)))
            index += n
        exact = {}
        for target, choices in ids.items():
            needle = needles[target]
            selected = []
            for ident, start in choices:
                length = struct.unpack('<H', read_at(f, sections['book.lengths'][0] + ident * 2, 2))[0]
                if length == len(needle) and start + length <= sections['book.pages'][1] and start % (1 << 20) + length <= 1 << 20 and read_at(f, sections['book.pages'][0] + start, length) == needle:
                    selected.append(ident)
            if len(selected) > 1:
                raise ValueError('duplicate interned target')
            exact[target] = selected[0] if selected else None

        def column(name, row, width, fmt=None):
            data = read_at(f, sections[name][0] + row * width, width)
            return struct.unpack(fmt, data)[0] if fmt else data

        def row_of(prefix, row):
            flag = column(prefix + '.flags', row, 1)[0]
            if not flag & 1:
                return None
            operation = (flag >> 1) & 3
            if operation not in (1, 2, 3):
                raise ValueError('invalid row operation')
            milliseconds = column(prefix + '.ms', row, 8, '<d')
            counter = column(prefix + '.counter', row, 4, '<I')
            origin = column(prefix + '.origin', row, 2, '<H')
            if not math.isfinite(milliseconds) or milliseconds < 0 or int(milliseconds) != milliseconds or origin >= len(origins) or counter > 999999:
                raise ValueError('invalid row clock')
            result = {'operation': {1: 'put', 2: 'delete', 3: 'link'}[operation], 'hlc': f'{int(milliseconds):013d}-{counter:06d}-{origins[origin]}', 'flags': flag}
            if operation == 1:
                result.update(sha256=column(prefix + '.sha', row, 32).hex(), bytes=column(prefix + '.bytes', row, 8, '<d'), executable=bool(flag & 8))
            if operation == 3:
                result['target'] = 'not decoded'
            if prefix == 'files':
                result.update(mtime_ms=column('files.mtime', row, 8, '<d'), seen_ms=column('files.seen', row, 8, '<d') if flag & 16 else None, verified=bool(flag & 32))
            return result

        result = {'checkpoint': {'generation': generation, 'paths': paths, 'files': files, 'queue': queued, 'payload_bytes': payload, 'payload_sha256': digest.hexdigest(), 'signature': before}, 'cursors': cursors, 'rows': {target: {'path_id': ident, 'files': None, 'queue': None} for target, ident in exact.items()}}
        wanted_ids = {ident: target for target, ident in exact.items() if ident is not None}
        queue_start, queue_size = sections['queue.ids']
        f.seek(queue_start)
        row_index = 0
        queue_matches = {}
        while row_index < qrows:
            n = min(65536, qrows - row_index)
            block = f.read(n * 4)
            if len(block) != n * 4:
                raise ValueError('short queue ids')
            for at, (value,) in enumerate(struct.iter_unpack('<i', block)):
                if value in wanted_ids:
                    if value in queue_matches:
                        raise ValueError('duplicate queued target')
                    queue_matches[value] = row_index + at
            row_index += n
        for ident, target in wanted_ids.items():
            if ident < file_rows:
                result['rows'][target]['files'] = row_of('files', ident)
            if ident in queue_matches:
                result['rows'][target]['queue'] = row_of('queue', queue_matches[ident])
        final = os.fstat(f.fileno())
        if (final.st_dev, final.st_ino, final.st_size, final.st_mtime_ns, final.st_ctime_ns) != tuple(before[key] for key in ('dev', 'ino', 'size', 'mtime_ns', 'ctime_ns')) or signature(path) != before:
            raise ValueError('checkpoint changed during extraction')
    after_wal = signature(wal)
    result['wal'] = {'before': before_wal, 'after': after_wal, 'unchanged': before_wal == after_wal, 'replayed': False}
    return result


def extract(path, target):
    batch = extract_many(path, [target])
    return {'checkpoint': batch['checkpoint'], 'cursors': batch['cursors'], 'path': target, **batch['rows'][target], 'wal': batch['wal']}


def main(checkpoint, recovery, report, raw_output):
    if not hasattr(signal, 'setitimer'):
        raise RuntimeError('a real-time signal timer is required')
    def expired(_signal, _frame):
        raise TimeoutError('checkpoint read exceeded ten seconds')
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 10)
    started = time.monotonic()
    recovery = pathlib.Path(recovery)
    with (recovery / 'g1-m12-20261227-current-42' / 'manifest.jsonl').open() as f:
        current = [row for row in map(json.loads, f) if row['path'].endswith('download-claims.ts')]
    if len(current) != 1:
        raise ValueError('target selection is not unique')
    result = extract(checkpoint, current[0]['path'])
    with (recovery / 'g1-m12-20261227-visible' / 'verification.jsonl').open() as f:
        old = next(row for row in map(json.loads, f) if row['path'] == result['path'] and not row['ok'])
    live = json.loads((recovery / 'g1-m12-20261227-live-download-claims' / 'manifest.jsonl').read_text())
    hashes = {'old_clone': old['clone_sha256'], 'current_42_clone': current[0]['clone_sha256'], 'later_live_clone': live['clone_sha256']}
    peer_file = pathlib.Path(report).with_name('peer-sample.md')
    match = re.search(r'Peer file: `([a-f0-9]{64})`', peer_file.read_text())
    if match:
        hashes['peer_sample'] = match.group(1)
    result['method'] = {'max_checkpoint_bytes': MAX_FILE, 'chunk_bytes': CHUNK, 'wall_budget_seconds': 10, 'elapsed_seconds': time.monotonic() - started, 'reservation': 'repo tools exec --light'}
    with pathlib.Path(raw_output).open('x') as out:
        json.dump({'observation': result, 'comparison_hashes': hashes}, out, indent=2, ensure_ascii=False)
    with pathlib.Path(report).open('x') as out:
        out.write('# Targeted local checkpoint observation\n\n')
        out.write('This reads the existing checkpoint directly and validates its header and full payload SHA-256 without opening a writable replica. It is local persisted evidence, not the current store head. The WAL is not replayed; a nonempty or changed WAL prevents treating this as the complete persisted state. The file may advance after this observation.\n\n')
        out.write('```json\n' + json.dumps(result, indent=2, ensure_ascii=False) + '\n```\n\n')
        out.write('Captured comparison hashes:\n\n```json\n' + json.dumps(hashes, indent=2) + '\n```\n')
    print(json.dumps({'generation': result['checkpoint']['generation'], 'path_id': result['path_id'], 'files': result['files'], 'queue': result['queue'], 'wal': result['wal'], 'finished_ns': time.time_ns()}))
    signal.setitimer(signal.ITIMER_REAL, 0)


if __name__ == '__main__':
    main(*sys.argv[1:])
