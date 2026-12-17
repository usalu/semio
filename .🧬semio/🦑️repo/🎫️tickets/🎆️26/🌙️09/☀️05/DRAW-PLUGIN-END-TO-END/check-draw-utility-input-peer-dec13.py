"""🔏 Compare exact staged input guards against the scoped coordinator capture."""

from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZipFile

generated = Path(__file__).resolve().parent / '🗑️generated'
name, = sys.argv[1:]
assert name in ('draw-browser-utility-input-dec13', 'draw-shared-utility-input-dec13')
expected = json.loads((generated / (name + '-guards.json')).read_text())
capture = generated / (name + '-peer.zip')
with ZipFile(capture) as archive:
    evidence = json.loads(archive.read('manifest.json'))
    observed = dict(evidence['entries'])
    observed.update((event['path'], event) for event in sorted(evidence['matches'], key=lambda row: row['hlc']))
    out = {}
    for path, digest in sorted(expected.items()):
        row = observed.get(path, {})
        actual = row.get('sha256') if row.get('operation') == 'put' else None
        if actual != digest:
            out[path] = {'expected': digest, 'actual': actual}
        elif actual is not None:
            assert sha256(archive.read('peer/' + actual)).hexdigest() == actual
print(json.dumps(dict(guards=len(expected), events=evidence['eventCount'], mismatches=out,
                      sha256=sha256(capture.read_bytes()).hexdigest()), ensure_ascii=False))
assert not out
