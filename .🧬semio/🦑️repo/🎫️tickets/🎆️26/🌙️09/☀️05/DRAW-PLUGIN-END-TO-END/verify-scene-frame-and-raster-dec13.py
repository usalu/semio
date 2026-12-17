"""🔎 Verify guarded mounted scene and raster source against coordinator captures."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZipFile

generated = Path(__file__).resolve().parent / '🗑️generated'
ids = ('wgpu-retained-scene-frame', 'wgpu-frame-raster-admission')
scopes = {}
for ident in ids:
    with ZipFile(generated / (ident + '-dec13.zip')) as archive:
        assert archive.testzip() is None
        for key, base in json.loads(archive.read('stage.json'))['bases'].items():
            assert key not in scopes
            scopes[key] = base
if len(sys.argv) == 1:
    scope = {'snapshot': '1797043018788-000000-g1-server', 'paths': scopes}
    (generated / 'wgpu-scene-frame-and-raster-scope-dec13.json').write_text(json.dumps(scope, ensure_ascii=False))
else:
    with ZipFile(Path(sys.argv[1])) as capture:
        assert capture.testzip() is None
        state = json.loads(capture.read('manifest.json'))
        assert set(scopes) == set(state['live'])
        local_different = []
        for path, base in scopes.items():
            entry = max((candidate for candidate in state['matches'] if candidate['path'] == path),
                        key=lambda candidate: candidate['hlc'], default=state['entries'].get(path))
            peer = entry['sha256'] if entry and entry['operation'] == 'put' else None
            if peer:
                assert sha256(capture.read('peer/' + peer)).hexdigest() == peer
            assert base == peer, (path, base, peer)
            if state['live'][path] != peer:
                local_different.append(path)
        print(json.dumps({'bases': len(scopes), 'journalEvents': state['eventCount'],
                          'scopedEvents': len(state['matches']), 'localDifferences': local_different},
                         ensure_ascii=False))
