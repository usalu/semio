import json
from pathlib import Path
import selectors
import subprocess
import sys
import tempfile
import time

binary, scratch = sys.argv[1:]

def encode(origin, path, operation='delete'):
    record = dict(version=1, hlc=f'1796305182382-000000-{origin}', operation=operation, path=path, base=None)
    if operation == 'link':
        record['target'] = '../other'
    elif operation == 'put':
        record.update(bytes=13, executable=False, sha256='d' * 64)
    return json.dumps(record, ensure_ascii=False).encode() + b'\n'

def write(store, origin, segment, data):
    path = store / 'v1' / 'origins' / origin / 'segments' / f'{segment:012}.jsonl'
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return path

def location(segment, bytes):
    return dict(segment=segment, bytes=bytes)

def read(store, rows):
    child = subprocess.run([binary, '--read-fleet', 'replica-tail', str(store), '1796305182382'], input=json.dumps({'ranges': rows}).encode(), capture_output=True, timeout=7)
    return child.returncode, [json.loads(row) for row in child.stdout.splitlines()]

with tempfile.TemporaryDirectory(prefix='replica-tail-', dir=scratch) as root:
    store = Path(root)
    ignored = encode('a', 'old/path')
    first = encode('a', 'mixed/🧬.txt', 'put')
    second = encode('a', 'x/b')
    third = encode('b', 'else/target', 'link')
    a0 = write(store, 'a', 0, ignored + first + b'\n')
    a1 = write(store, 'a', 1, second + encode('a', 'unpublished'))
    b = write(store, 'b', 0, third + encode('b', 'partly published'))
    rows = [dict(origin='b', start=location(0, 0), head=location(0, len(third) + 10)),
            dict(origin='a', start=location(0, len(ignored)), head=location(1, len(second))),
            dict(origin='c', start=location(2, 101), head=location(2, 101))]
    slices = [b.read_bytes()[:len(third)+10], a0.read_bytes()[len(ignored):], a1.read_bytes()[:len(second)]]
    oracle = [json.loads(line)['path'] for segment in slices for line in segment.rsplit(b'\n',1)[0].splitlines() if line]
    status, frames = read(store, rows)
    assert status == 0 and frames[-1] == {'type':'complete', 'complete':True}, frames
    assert [path for frame in frames[:-1] for path in frame['paths']] == oracle
    malformed = encode('a', 'x/b').replace(b'"version": 1', b'"version": 2')
    a1.write_bytes(malformed)
    rows[1]['head']['bytes'] = len(malformed)
    status, frames = read(store, rows)
    assert status != 0 and any('unsupported event version 2 at byte 0' in frame.get('message','') for frame in frames), frames
    a1.unlink()
    status, frames = read(store, rows)
    assert status != 0 and any('000000000001.jsonl' in frame.get('message','') for frame in frames), frames
    rows[0]['origin'] = '../b'
    assert read(store, rows)[0] != 0
    large = encode('d', 'source/' + 'a' * 480) * 9500
    for segment in range(6):
        write(store, 'd', segment, large)
    ranges = [dict(origin='d', start=location(0, 0), head=location(5, len(large))),
              dict(origin='missing', start=location(0, 0), head=location(0, 500))]
    status, frames = read(store, ranges)
    assert status == 0 and sum(len(frame['paths']) for frame in frames[:-1]) == 50_000
    command = [binary, '--read-fleet', 'replica-tail', str(store), '1796305182382']
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        child.stdin.write(json.dumps({'ranges': ranges}).encode())
        child.stdin.close()
        with selectors.DefaultSelector() as selector:
            selector.register(child.stdout, selectors.EVENT_READ)
            assert selector.select(6), 'missing progress before cancellation'
            started = time.monotonic()
            child.kill()
            child.wait(3)
            cancelled = round((time.monotonic() - started) * 1000)
    print(json.dumps({'paths': oracle, 'checked': ['head bytes', 'order', 'cursor bytes', 'missing', 'unsupported', 'scope', 'global tail limit'], 'cancelMs':cancelled}))
