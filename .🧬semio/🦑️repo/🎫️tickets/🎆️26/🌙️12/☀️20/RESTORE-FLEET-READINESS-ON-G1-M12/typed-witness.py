"""🧾 Produce a bounded, typed scope witness from a retained snapshot observation."""

import hashlib
import json
from pathlib import Path
import re
import struct
import sys
import time

ORIGIN = re.compile(r'[a-z0-9][a-z0-9-]{0,39}\Z')
HLC = re.compile(r'[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}\Z')
SHA = re.compile(r'[a-f0-9]{64}\Z')
MAX = 2**53 - 1


def encode(value, deadline=None):
    """🔏 Encode a closed version-1 object in the documented length-framed format."""
    if set(value) != {'version', 'snapshotSha256', 'cursors', 'rows'} or type(value['version']) is not int or value['version'] != 1 or not SHA.fullmatch(value['snapshotSha256']):
        raise ValueError('invalid envelope')
    cursors, rows = value['cursors'], value['rows']
    if not isinstance(cursors, dict) or not 1 <= len(cursors) <= 128 or not isinstance(rows, dict) or not 1 <= len(rows) <= 1024:
        raise ValueError('scope bounds')
    out = bytearray(b'semio-scoped-typed-witness-v1\x00')
    def integer(number):
        if type(number) is not int or not 0 <= number <= MAX: raise ValueError('invalid integer')
        out.extend(struct.pack('>Q', number))
    def text(string):
        if not isinstance(string, str): raise ValueError('invalid string')
        raw = string.encode('utf-8', 'strict')
        if len(raw) > 65536: raise ValueError('string limit')
        out.extend(struct.pack('>I', len(raw))); out.extend(raw)
    text(value['snapshotSha256'])
    integer(len(cursors))
    for origin in sorted(cursors, key=lambda x: x.encode('utf-8', 'strict')):
        if deadline is not None and time.monotonic() > deadline: raise TimeoutError('witness deadline')
        cursor = cursors[origin]
        if not ORIGIN.fullmatch(origin) or not isinstance(cursor, dict) or set(cursor) != {'segment', 'bytes'}: raise ValueError('invalid cursor')
        text(origin); integer(cursor['segment']); integer(cursor['bytes'])
    integer(len(rows))
    for path in sorted(rows, key=lambda x: x.encode('utf-8', 'strict')):
        if deadline is not None and time.monotonic() > deadline: raise TimeoutError('witness deadline')
        if not path or path.startswith('/') or any(p in ('', '.', '..') for p in path.split('/')): raise ValueError('invalid path')
        text(path); row = rows[path]
        if row is None: out.extend(b'A'); continue
        if not isinstance(row, dict) or not HLC.fullmatch(row.get('hlc', '')): raise ValueError('invalid row')
        operation = row.get('operation'); out.extend({'put': b'P', 'delete': b'D', 'link': b'L'}.get(operation, b'?'))
        text(row['hlc'])
        if operation == 'put':
            if set(row) != {'hlc', 'operation', 'sha256', 'bytes', 'executable'} or not SHA.fullmatch(row['sha256']) or type(row['executable']) is not bool: raise ValueError('invalid put')
            text(row['sha256']); integer(row['bytes']); out.extend(b'1' if row['executable'] else b'0')
        elif operation == 'delete':
            if set(row) != {'hlc', 'operation'}: raise ValueError('invalid delete')
        elif operation == 'link':
            if set(row) != {'hlc', 'operation', 'target'}: raise ValueError('invalid link')
            text(row['target'])
        else: raise ValueError('invalid operation')
    return bytes(out)


def main(source, output):
    """📋 Bind only receipt claims, without reading the snapshot or live store."""
    deadline = time.monotonic() + 10
    data = Path(source).read_bytes()
    if len(data) > 2 * 1024 * 1024: raise ValueError('input too large')
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result: raise ValueError('duplicate JSON key')
            result[key] = value
        return result
    source_record = json.loads(data, object_pairs_hook=unique)
    value = {'version': 1, 'snapshotSha256': source_record['sha256'], 'cursors': source_record['metadata']['cursors'], 'rows': source_record['rows']}
    framed = encode(value, deadline)
    receipt = {'scope': 'unverified-historical-snapshot-claims', 'inputSha256': hashlib.sha256(data).hexdigest(), 'snapshotSha256': value['snapshotSha256'], 'cursorCount': len(value['cursors']), 'rowCount': len(value['rows']), 'encodingBytes': len(framed), 'witnessSha256': hashlib.sha256(framed).hexdigest(), 'witness': value}
    with Path(output).open('x') as stream: json.dump(receipt, stream, ensure_ascii=False)
    print(json.dumps({key: value for key, value in receipt.items() if key != 'witness'}))


if __name__ == '__main__': main(*sys.argv[1:])
