"""🧭 Bounded read-only snapshot cursor coverage and raw journal window diagnostic."""

import importlib.util
import json
import os
from pathlib import Path
import signal
import sys
import time

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location('tail_audit', HERE / 'journal-tail-audit.py')
tail = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tail)


def boundary(path, offset):
    """📍 Validate a cursor against a stable segment and an exact newline boundary."""
    with path.open('rb') as stream:
        before = tail.identity(__import__('os').fstat(stream.fileno()))
        if offset > before[2]:
            raise ValueError('cursor past segment end')
        if offset:
            stream.seek(offset - 1)
            if stream.read(1) != b'\n':
                raise ValueError('cursor splits a line')
        after = tail.identity(__import__('os').fstat(stream.fileno()))
        named = tail.identity(path.stat())
        if before != after or before != named:
            raise ValueError('segment changed while checking boundary')


def coverage(origins, starts, observed):
    """📊 Classify coverage without inventing cursors for unseen origins."""
    rows = {}
    for name in sorted(set(starts) | set(observed)):
        head = observed.get(name, (None, None))[0]
        if name not in starts:
            rows[name] = 'snapshot-cursor-absent'
            continue
        if head is None:
            rows[name] = 'published-head-absent'
            continue
        start, end = tail.cursor(starts[name]), tail.cursor(head)
        if start > end:
            rows[name] = 'snapshot-ahead-of-head'
            continue
        try:
            for segment, offset in (start, end):
                if offset:
                    boundary(origins / name / 'segments' / f'{segment:012}.jsonl', offset)
            rows[name] = 'endpoints-on-line-boundaries'
        except (OSError, ValueError) as error:
            rows[name] = f'unproven: {error}'
    return rows


def inventory(origins):
    """📇 Refuse an unexpectedly large or changing origin inventory."""
    result = set()
    with os.scandir(origins) as folders:
        for folder in folders:
            if tail.ORIGIN.fullmatch(folder.name) and folder.is_dir(follow_symlinks=False):
                result.add(folder.name)
                if len(result) > 128:
                    raise ValueError('origin inventory exceeds limit')
    return result


def main(scope_path, store):
    """🧾 Capture a time-bounded observation, then refuse any unproven common cut."""
    started = time.monotonic()
    signal.signal(signal.SIGALRM, tail.expire)
    signal.alarm(20)
    try:
        scope = json.loads(Path(scope_path).read_bytes())
        starts = scope['metadata']['cursors']
        targets = set(scope['rows'])
        if len(starts) > 128 or len(targets) > 64:
            raise ValueError('scope exceeds limits')
        origins = Path(store) / 'v1' / 'origins'
        names = inventory(origins)
        if not names:
            raise ValueError('empty origin inventory')
        first = tail.heads(origins, names)
        covered = coverage(origins, starts, first)
        stable = names == inventory(origins) and first == tail.heads(origins, names)
        ready = stable and all(value == 'endpoints-on-line-boundaries' for value in covered.values())
        result = {'scope': 'snapshot-raw-journal-window', 'snapshot_sha256': scope['sha256'], 'head_observation_stable': stable, 'coverage': covered, 'raw_window_double_read_consistent': False, 'raw_scan': None}
        if ready:
            scan = tail.scan(origins, starts, targets, names)
            result['raw_scan'] = scan
            result['raw_window_double_read_consistent'] = scan['stable_double_read'] and scan['ends'] == first and names == inventory(origins)
        result['elapsed_seconds'] = round(time.monotonic() - started, 3)
        output = HERE / '🗑️generated' / 'snapshot-tail-coverage.json'
        with output.open('x', encoding='utf-8') as stream:
            json.dump(result, stream, ensure_ascii=False)
        print(json.dumps({'output': str(output), 'head_observation_stable': stable, 'origin_count': len(covered), 'exceptions': {k: v for k, v in covered.items() if v != 'endpoints-on-line-boundaries'}, 'raw_scan': result['raw_scan'] is not None, 'elapsed_seconds': result['elapsed_seconds']}, ensure_ascii=False))
    finally:
        signal.alarm(0)


if __name__ == '__main__':
    main(*sys.argv[1:])
