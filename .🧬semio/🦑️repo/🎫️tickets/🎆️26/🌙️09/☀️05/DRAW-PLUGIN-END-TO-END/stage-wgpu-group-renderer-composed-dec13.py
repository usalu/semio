"""🧩 Compose the guarded Draw group renderer and verify coordinator identities."""

from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
stages = ('wgpu-group-blend-packet-inline-dec13', 'wgpu-attachment-memory-dec13',
          'wgpu-prepared-group-builder-dec13', 'wgpu-group-attachment-presentation-dec13',
          'wgpu-group-host-authority-dec13', 'wgpu-offscreen-group-cut-reconciled-dec13')
inline_guards = json.loads((generated / 'wgpu-group-blend-current-guards-dec13.json').read_text())
bases = {}
outputs = {}
components = {}
replaced = []
for stage in stages:
    path = generated / (stage + '.zip')
    components[stage] = sha256(path.read_bytes()).hexdigest()
    with ZipFile(path) as archive:
        assert archive.testzip() is None
        members = archive.namelist()
        if 'stage.json' in members:
            scope = json.loads(archive.read('stage.json'))['bases']
            prefix = 'tree/'
        elif 'stage-guards.json' in members:
            scope = json.loads(archive.read('stage-guards.json'))
            prefix = ''
        else:
            assert stage == stages[0]
            scope = {name: inline_guards[name] for name in members}
            prefix = ''
        for key, base in scope.items():
            body = archive.read(prefix + key)
            if key in bases:
                assert bases[key] == base, (stage, key)
                assert stage == 'wgpu-group-host-authority-dec13' and '/🧠️gpu-context-and-meshes/' in key
                assert body != outputs[key]
                replaced.append(key)
            bases[key] = base
            outputs[key] = body
assert len(replaced) == 1
assert all(len(str(Path(p).resolve())) <= 256 for p in bases)
if len(sys.argv) > 1:
    captured = Path(sys.argv[1])
    with ZipFile(captured) as archive:
        assert archive.testzip() is None
        manifest = json.loads(archive.read('manifest.json'))
        assert set(bases) == set(manifest['live'])
        local_differences = []
        for key, value in bases.items():
            original = manifest['entries'].get(key)
            current = max(
                [entry for entry in manifest['matches'] if entry['path'] == key] + ([original] if original else []),
                key=lambda e: e['hlc'], default=None,
            )
            peer = current['sha256'] if current and current['operation'] == 'put' else None
            if peer:
                assert sha256(archive.read('peer/' + peer)).hexdigest() == peer
            assert value == peer, (key, value, peer)
            if peer != manifest['live'][key]:
                local_differences.append(key)
        print(json.dumps(dict(bases=len(bases), events=manifest['eventCount'],
                              matched=len(manifest['matches']), local_differences=local_differences), ensure_ascii=False))
else:
    manifest = dict(version=1, id='wgpu-group-renderer-composed-dec13', lane='agent',
                    title='Compose The Guarded Draw Group Renderer And Export Path', bases=bases,
                    components=components)
    entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
    entries.update(('tree/' + name, body) for name, body in outputs.items())
    path = generated / 'wgpu-group-renderer-composed-dec13.zip'
    with ZipFile(path, 'w', ZIP_DEFLATED) as archive:
        for name in sorted(entries):
            archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
    with ZipFile(path) as archive:
        assert archive.testzip() is None
    scope = dict(snapshot='1797043018788-000000-g1-server', paths=bases)
    (generated / 'wgpu-group-renderer-scope-dec13.json').write_text(json.dumps(scope, ensure_ascii=False))
    count = sum(key.endswith('.rs') for key in outputs)
    code = '\n'.join(f'mod stage_{idx} {{\n{code.decode()}\n}}'
                     for idx, (key, code) in enumerate(outputs.items()) if key.endswith('.rs'))
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                    '--edition=2024', '-Zparse-crate-root-only', '-'],
                   input=code, stdout=subprocess.DEVNULL, text=True, check=True)
    print(json.dumps(dict(stage=sha256(path.read_bytes()).hexdigest(), paths=len(bases), parsed=count),
                     ensure_ascii=False))
