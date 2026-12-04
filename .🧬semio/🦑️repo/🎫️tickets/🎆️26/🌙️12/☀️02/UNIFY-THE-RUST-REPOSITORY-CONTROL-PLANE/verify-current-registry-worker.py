"""🧪 Exercise the current catalogue worker protocol through the frozen native CLI."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / 'Cargo.toml').is_file())
schema = workspace / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json'
policy = json.loads(schema.read_bytes())['definitions']['Policy']['const']
worker = Path(sys.argv[1]).resolve(strict=True)
generated = ticket / '🗑️generated'

with tempfile.TemporaryDirectory(prefix='registry-wire-', dir=generated) as scratch:
    root = Path(scratch).resolve()
    registry = root / '📋️build-owners.json'
    registry.write_text('{"version":1,"owners":[],"catalogProviders":[]}', encoding='utf-8')
    request = {
        'version': policy['version'], 'subject': 'projects', 'presentation': 'names',
        'backend': 'directory', 'workspace': str(root), 'image': str(root / 'missing.img'),
        'namespace': str(root / 'missing-leases'), 'capacityBytes': 1.0, 'filesystemBytes': 1.0,
        'artifactBytes': 1.0, 'implementation': {'mode':'retained','rows':[['stamp', 'render', 'local/1']]},
    }
    graph = schema.parents[3]
    stamp_schema = graph / '📥️inference/🔖️stamps/🧬️schema/🔣️.json'
    stamp_bytes = stamp_schema.read_bytes()
    receipt_ids = json.loads(stamp_bytes)['definitions']['Protocol']['const']['derived']
    observed = json.loads((ticket / 'native-capture-observed.json').read_bytes())
    captured = {'mode':'captured','schemaSha256':hashlib.sha256(stamp_bytes).hexdigest(),
                'sources':[[row['path'],row['fact']['sha256']] for row in observed['raw']],
                'derived':[[name,observed['cases'][0]['active'][name]] for name in receipt_ids]}
    assert len(json.dumps({**request,'implementation':captured},ensure_ascii=False).encode()) > policy['maximumRetainedInputBytes']
    rows = [
        ('schema-valid request at unproven Store', request, 75),
        ('different workspace from actual cwd', {**request, 'workspace': str(root / 'foreign')}, 75),
        ('fractional bytes', {**request, 'artifactBytes': 1.25}, 2),
        ('unproven caller digest', {**request, 'identity': 'a' * 64}, 2),
        ('invalid implementation digest', {**request, 'implementation': {'mode':'retained','rows':[['digest', 'x', 'g' * 64]]}}, 2),
        ('unknown fact kind', {**request, 'implementation': {'mode':'retained','rows':[['foreign', 'x', 'a' * 64]]}}, 2),
        ('full actual captured roster at unproven Store', {**request,'implementation':captured}, 75),
        ('different compiled protocol', {**request,'implementation':{**captured,'schemaSha256':'f'*64}}, 75),
        ('derived receipts omitted', {**request,'implementation':{**captured,'derived':[]}}, 2),
        ('duplicate derived receipt', {**request,'implementation':{**captured,'derived':captured['derived']+captured['derived'][:1]}}, 2),
        ('unbound derived receipt', {**request,'implementation':{**captured,'derived':[['foreign',None]]}}, 2),
        ('invalid captured path', {**request,'implementation':{**captured,'sources':[['../x','a'*64]]}}, 2),
        ('retained message is independently bounded', {**request,'implementation':{'mode':'retained','rows':[['stamp','x','t'*8192]]}}, 2),
        ('obsolete version', {**request, 'version': policy['version'] - 1}, 2),
        ('duplicate request field', '{"version":0,' + json.dumps(request)[1:], 2),
        ('missing closing object', json.dumps(request)[:-1], 2),
        ('oversized input', ' ' * (policy['maximumInputBytes'] + 1), 2),
    ]
    for name, value, status in rows:
        wire = value if isinstance(value, str) else json.dumps(value,ensure_ascii=False)
        result = subprocess.run([worker, policy['argument']], cwd=root, input=wire.encode(),
                                capture_output=True, timeout=15, check=False)
        assert (result.returncode, result.stdout, result.stderr) == (status, b'', b''), (name, result)
        print(f'{status} {name}')
digest = hashlib.sha256()
with worker.open('rb') as binary:
    for chunk in iter(lambda: binary.read(1_048_576), b''):
        digest.update(chunk)
print(digest.hexdigest())
