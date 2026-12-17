"""🔎 Verify the layered primitive source guards and parse each staged module."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from zipfile import ZipFile

generated = Path(__file__).resolve().parent / '🗑️generated'
with ZipFile(generated / 'wgpu-retained-primitive-backing-peer-dec13.zip') as archive:
    assert archive.testzip() is None
    capture = json.loads(archive.read('manifest.json'))
    records = {key: value.copy() for key, value in capture['entries'].items()}
    for event in capture['matches']:
        key = event['path']
        if key not in records or records[key]['hlc'] < event['hlc']:
            records[key] = event
    for entry in records.values():
        if entry['operation'] == 'put':
            dig = entry['sha256']
            assert sha256(archive.read('peer/' + dig)).hexdigest() == dig
archive_path = generated / 'wgpu-retained-primitive-backing-dec13.zip'
with ZipFile(archive_path) as archive:
    assert archive.testzip() is None
    bases = json.loads(archive.read('stage.json'))['bases']
    assert set(bases) == set(capture['live'])
    peer = {key: record['sha256'] for key, record in records.items() if record['operation'] == 'put'}
    assert all(value == capture['live'][key] == peer.get(key) for key, value in bases.items())
    code = '\n'.join(f'mod stage_{idx} {{\n{archive.read("tree/" + key).decode()}\n}}'
                     for idx, key in enumerate(bases))
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '-Zparse-crate-root-only', '-'],
               input=code, stdout=subprocess.DEVNULL, text=True, check=True)
print(json.dumps(dict(stage=sha256(archive_path.read_bytes()).hexdigest(),
                      parsed=len(bases), events=capture['eventCount'])))
