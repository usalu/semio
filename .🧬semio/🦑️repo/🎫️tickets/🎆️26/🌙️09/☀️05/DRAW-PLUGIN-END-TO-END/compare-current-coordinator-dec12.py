"""🔎 Compare staged Draw source with a coordinator snapshot without applying it."""

import hashlib
import json
import sys
from collections import Counter
from pathlib import Path


class SnapshotCursor:
    def __init__(self, stream):
        self.stream = stream
        self.buffer = ""
        self.position = 0
        self.decoder = json.JSONDecoder()

    def refill(self):
        incoming = self.stream.read(256 * 1024)
        self.buffer = self.buffer[self.position:] + incoming
        self.position = 0
        return bool(incoming)

    def require(self, value):
        while len(self.buffer) - self.position < len(value) and self.refill():
            pass
        if not self.buffer.startswith(value, self.position):
            raise ValueError(f"Unexpected snapshot framing around {self.buffer[self.position:self.position + 40]!r}")
        self.position += len(value)

    def read(self):
        while True:
            try:
                value, after = self.decoder.raw_decode(self.buffer, self.position)
            except json.JSONDecodeError:
                if not self.refill() or len(self.buffer) > 1024 * 1024:
                    raise
            else:
                self.position = after
                return value

    def next_character(self):
        if self.position == len(self.buffer):
            self.refill()
        return self.buffer[self.position:self.position + 1]


def snapshot_entries(snapshot, wanted):
    picked = {}
    count = 0
    with snapshot.open(encoding="utf-8") as stream:
        cursor = SnapshotCursor(stream)
        cursor.require('{"version":1,"hlc":')
        hlc = cursor.read()
        if hlc != snapshot.stem:
            raise ValueError("Snapshot filename and HLC disagree")
        cursor.require(',"manifest":{')
        while cursor.next_character() != "}":
            if count:
                cursor.require(",")
            path = cursor.read()
            cursor.require(":")
            entry = cursor.read()
            count += 1
            if path in wanted:
                if path in picked:
                    raise ValueError(f"Duplicate scoped snapshot path: {path}")
                if entry.get("operation") not in {"put", "delete"}:
                    raise ValueError(f"Unexpected scoped snapshot entry: {path}")
                picked[path] = entry
        cursor.require('},"cursors":')
        checkpoints = cursor.read()
        cursor.require("}")
        if cursor.next_character():
            raise ValueError("Trailing snapshot data")
    return hlc, count, checkpoints, picked


def digest(path):
    if path.is_file() and not path.is_symlink():
        return hashlib.sha256(path.read_bytes()).hexdigest()
    return None


import zipfile

root = Path(sys.argv[1])
store = Path(sys.argv[2])
out = Path(sys.argv[3])
scope = json.loads((root / '🗑️generated/performance-dec10/native-coordinator-cut-dec11.json').read_text())
extra_scope = json.loads((root / '🗑️generated/performance-dec10/fleet-coordinator-latest-journal-scope-dec11.json').read_text())
old_report = json.loads((root / '🗑️generated/performance-dec10/fleet-coordinator-latest-cut-dec11.json').read_text())
paths = {x['path'] for x in scope['items'] + scope['heldScope']['items'] + extra_scope['items']}
assert len(paths) == old_report['paths'] == 128
snapshots = [store / 'snapshots/g1-server' / (old_report['snapshotHlc'] + '.json'), store / 'snapshots/g1-server/1797043018788-000000-g1-server.json']
results = []
for snap in snapshots:
    before = snap.stat()
    hlc, count, cursors, entries = snapshot_entries(snap, paths)
    after = snap.stat()
    assert (before.st_ino, before.st_size, before.st_mtime_ns) == (after.st_ino, after.st_size, after.st_mtime_ns)
    results.append((hlc, count, cursors, entries))
old, new = results
for change in old_report['changes']:
    assert old[3].get(change['path']) == change['latest']
def identity(entry):
    if entry is None:
        return None
    if entry['operation'] == 'delete':
        return ('delete',)
    return ('put', entry['sha256'], entry['bytes'], entry.get('executable', False))
changes = [{'path': path, 'old': old[3].get(path), 'new': new[3].get(path)} for path in sorted(paths) if identity(old[3].get(path)) != identity(new[3].get(path))]
manifest = {'oldSnapshot':old[0], 'newSnapshot':new[0], 'oldEntries':old[1], 'newEntries':new[1], 'paths':len(paths), 'oldCursors':old[2], 'newCursors':new[2], 'changes':changes}
with zipfile.ZipFile(out, 'x', zipfile.ZIP_DEFLATED, compresslevel=3) as archive:
    saved = set()
    for change in changes:
        entry = change['new']
        if entry and entry['operation'] == 'put':
            digest = entry['sha256']
            source = store / 'blobs' / digest[:2] / digest
            content = source.read_bytes()
            assert len(content) == entry['bytes'] and hashlib.sha256(content).hexdigest() == digest
            if digest not in saved:
                archive.writestr(digest, content)
                saved.add(digest)
    archive.writestr('manifest.json', json.dumps(manifest, ensure_ascii=False, indent=2))
with zipfile.ZipFile(out) as archive:
    assert archive.testzip() is None
    for digest in saved:
        assert hashlib.sha256(archive.read(digest)).hexdigest() == digest
print(json.dumps({'snapshot':new[0], 'entries':new[1], 'paths':len(paths), 'changed':len(changes), 'blobs':len(saved), 'changes':changes}, ensure_ascii=False))
