"""🔎 Check staged renderer syntax, composition boundaries, and coordinator bases."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
stages = ('wgpu-attachment-memory-dec13', 'wgpu-group-cut-frame-ingress-reconciled-dec13',
          'wgpu-prepared-group-builder-dec13', 'wgpu-group-attachment-presentation-dec13')
bases = {}
for stage in stages:
    with ZipFile(generated / (stage + '.zip')) as archive:
        manifest = 'stage-guards.json' if 'stage-guards.json' in archive.namelist() else 'stage.json'
        spec = json.loads(archive.read(manifest))
        entries = spec.get('bases', spec)
        for key, value in entries.items():
            assert key not in bases or bases[key] == value
            bases[key] = value
        if stage == stages[-1] and len(sys.argv) == 1:
            source = '\n'.join(f'mod stage_{index} {{\n{archive.read("tree/" + key).decode()}\n}}'
                               for index, key in enumerate(entries))
            result = subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
                input=source, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
            assert result.returncode == 0, result.stderr
            print(f'{len(entries)} staged presentation Rust files parsed', flush=True)
if len(sys.argv) > 1:
    with ZipFile(Path(sys.argv[1])) as archive:
        manifest = json.loads(archive.read('manifest.json'))
        assert set(bases) == set(manifest['live'])
        local_differences = []
        snapshots = manifest['entries']
        for key, value in bases.items():
            entry = max((i for i in manifest['matches'] if i['path'] == key),
                        key=lambda e: e['hlc'], default=snapshots.get(key))
            peer = entry.get('sha256') if entry and entry['operation'] == 'put' else None
            assert value == peer, (key, value, peer)
            if peer:
                assert sha256(archive.read('peer/' + peer)).hexdigest() == peer
            if peer != manifest['live'][key]:
                local_differences.append(key)
        print(json.dumps(dict(bases=len(bases), events=manifest['eventCount'],
                              local_differences=local_differences), ensure_ascii=False))
else:
    (generated / 'wgpu-group-presentation-scope-dec13.json').write_text(json.dumps(
        dict(snapshot='1797043018788-000000-g1-server', paths=bases), ensure_ascii=False))
