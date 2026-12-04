import importlib.util
import json
from pathlib import Path
from types import SimpleNamespace

base = Path(__file__).parent
spec = importlib.util.spec_from_file_location('proof', base / 'dependency-proof.py')
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)
fixture = json.loads((base / 'dependency-proof-cases.json').read_text())
tmp = base / '🗑️generated' / 'dependency-proof-fixture'
snapshot, live = tmp / 'snapshot', tmp / 'live'
(snapshot / 'folder').mkdir(parents=True, exist_ok=True)
live.mkdir(parents=True, exist_ok=True)
source = snapshot / 'folder' / 'file name.rs'
(snapshot / 'folder' / 'extra.rs').write_text('extra')
(tmp / 'other.rs').write_text('external')
(live / 'live.rs').write_text(fixture['source'])
(live / 'file name.rs').write_text(fixture['source'])
(live / 'sub').mkdir(exist_ok=True)
(snapshot / 'file name.rs').write_text(fixture['source'])
dirlink = snapshot / 'dirlink'
dirlink.unlink(missing_ok=True)
dirlink.symlink_to(live / 'sub', target_is_directory=True)
alias = snapshot / 'alias.rs'
alias.unlink(missing_ok=True)
alias.symlink_to(live / 'live.rs')
artifact, depfile, marker, receipt, manifest = (tmp / name for name in ('artifact.wasm', 'artifact.d', 'artifact.wasm.build-start', 'receipt.json', 'manifest.json'))
artifact.write_bytes(b'wasm fixture')
marker.write_text('sha256:fixture\n')
receipt.write_text(json.dumps({'consistent': True, 'files': 3, 'digest': 'sha256:fixture', 'snapshotRoot': str(snapshot.resolve())}))
manifest.write_text(json.dumps({'version': 1, 'open': False, 'entries': {'folder/file name.rs': ['', fixture['sourceSha256']], 'file name.rs': ['', fixture['sourceSha256']], 'alias.rs': ['', fixture['sourceSha256']]}}))
args = SimpleNamespace(artifact=artifact, depfile=depfile, marker=marker, receipt=receipt, manifest=manifest, snapshot=snapshot, live=live, cwd=snapshot, generated=[], toolchain=[])
for case in fixture['cases']:
    source.write_text(case.get('mutation', fixture['source']))
    depfile.write_text(str(artifact.resolve()).replace(' ', '\\ ') + ': ' + case['dependency'] + '\nignored: unrelated\n')
    result = proof.prove(args)
    assert result['ok'] == case['ok'], (case['name'], result['errors'])
    if case.get('alias'):
        assert len(result['liveAliases']) == 1
    print(case['name'], 'passed')
source.write_text(fixture['source'])
depfile.write_text('other.wasm: folder/file\\ name.rs\n')
assert not proof.prove(args)['ok']
depfile.write_text(str(artifact.resolve()).replace(' ', '\\ ') + ': folder/file\\ name.rs\n')
marker.write_text('sha256:wrong\n')
assert not proof.prove(args)['ok']
print('artifact target and receipt marker mismatch passed')
