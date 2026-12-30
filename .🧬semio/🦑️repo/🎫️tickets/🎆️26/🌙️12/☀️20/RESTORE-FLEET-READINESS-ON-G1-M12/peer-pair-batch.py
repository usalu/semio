"""🧩 Review the exact peer schema/fixture pair without applying or uploading it."""

import hashlib
import json
import os
from pathlib import Path
import stat
import sys

HERE = Path(__file__).parent
RECEIPT_SHA = '8ebeac0c5e6a52b0bec9593ec1e3bb0932470ab0f0168f27185a2c3bcf2b93f3'
PREFIX = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🧪️tests/'
EXPECTED = {
    PREFIX+'dispatch-schema.json': ('c21b09dec91f6f321d67c414c988fbeb32cf9e80a9c3cb96a08dd0d0266ed500', '88c0eeb1310c6711706f51f68b8ee30b5a215214cc435a15620da7dec71ea51a', 572, '1798342129189-000000-g1-m10', 948009, '7e77e2c8cce3fe9fc3afc1d4ae160906005a54b1bfdab9d4f283820a8abdf36b'),
    PREFIX+'dispatch.json': ('3700c45c70d7929babe88ecab12b4b3e277d5bcaf58d26b405065cecca3c37b6', 'bef4ae1290d3bccf4a7b0313dc36d8bca14fb17f45167789390ea47cdddf8d5c', 1044, '1798342130045-000000-g1-m10', 948445, '9768e0b54196d35dd922249f8404ef627f0f2d13da80c9b480606d1d6d40c3fa'),
}


def rows_from_receipt(raw):
    """🧾 Check pinned receipt and exactly the two named event claims."""
    if hashlib.sha256(raw).hexdigest() != RECEIPT_SHA: raise ValueError('receipt digest changed')
    report = json.loads(raw)
    rows = []
    for path, (base, peer, size, hlc, offset, line_sha) in EXPECTED.items():
        matched = report['matches'].get(path)
        if not isinstance(matched, list) or len(matched) != 1: raise ValueError('missing or ambiguous pair member')
        item = matched[0]; event = item['event']
        if (item['origin'], item['segment'], item['offset'], item['line_sha256']) != ('g1-m10', 31, offset, line_sha): raise ValueError('journal position changed')
        if (event.get('version'), event.get('path'), event.get('operation'), event.get('kind'), event.get('base'), event.get('sha256'), event.get('bytes'), event.get('hlc'), event.get('executable')) != (1, path, 'put', 'file', base, peer, size, hlc, False): raise ValueError('event mismatch')
        if any(key in event for key in ('set', 'changeSet', 'change-set')): raise ValueError('unexpected remote set marker')
        rows.append({'path':path, 'baseSha256':base, 'peerSha256':peer, 'peerBytes':size, 'eventHlc':hlc, 'eventLineSha256':line_sha})
    return rows


def preimage(root, path):
    """🔎 Hash a small opened regular file, refusing final-link or observed mutation."""
    file = root / path
    if not hasattr(os, 'O_NOFOLLOW'): raise ValueError('final symlink protection unavailable')
    fd = os.open(file, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        before = os.fstat(fd)
        if not stat.S_ISREG(before.st_mode) or before.st_size > 65536: raise ValueError('unsupported local preimage')
        data = bytearray()
        while len(data) <= 65536:
            chunk = os.read(fd, min(16384, 65537-len(data)))
            if not chunk: break
            data.extend(chunk)
        after = os.fstat(fd); named = os.lstat(file)
        fields = lambda x: (x.st_dev,x.st_ino,x.st_size,x.st_mtime_ns,x.st_ctime_ns)
        if len(data)>65536 or fields(before)!=fields(after) or fields(before)!=fields(named): raise ValueError('preimage changed')
        return hashlib.sha256(data).hexdigest()
    finally: os.close(fd)


def propose(rows, observed, authority):
    """🚧 Fail closed without an independently authenticated common-cut verifier."""
    if len(rows) != 2 or {row['path'] for row in rows} != set(EXPECTED): raise ValueError('pair scope mismatch')
    for row in rows:
        base, peer, size, hlc, _, line_sha = EXPECTED[row['path']]
        if row != {'path':row['path'], 'baseSha256':base, 'peerSha256':peer, 'peerBytes':size, 'eventHlc':hlc, 'eventLineSha256':line_sha}: raise ValueError('pair content mismatch')
    if any(observed.get(row['path']) != row['baseSha256'] for row in rows): raise ValueError('preimage mismatch')
    if authority is None: return None
    cut = authority.verify_exact_pair(rows)
    if not isinstance(cut, str) or len(cut)!=64 or any(c not in '0123456789abcdef' for c in cut): raise ValueError('cut not authorized')
    return {'version':1,'kind':'review-only-pair-proposal','cutWitnessSha256':cut,'remoteSet':None,'rows':rows}


def main(receipt, root):
    """📋 Real diagnostic has no verifier and therefore cannot issue a proposal."""
    with Path(receipt).open('rb') as stream: raw = stream.read(1024*1024+1)
    if len(raw) > 1024*1024: raise ValueError('receipt too large')
    rows = rows_from_receipt(raw)
    observed = {row['path']:preimage(Path(root), row['path']) for row in rows}
    result = propose(rows, observed, None)
    assert result is None
    print(json.dumps({'status':'blocked','reason':'no-independent-accepted-cut-authority','rows':len(rows),'preimagesMatch':True,'remoteSet':None}))


if __name__ == '__main__': main(*sys.argv[1:])
