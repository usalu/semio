import hashlib, importlib.util, json, pathlib, struct, subprocess, sys, tempfile

sys.dont_write_bytecode = True
script = pathlib.Path(__file__).with_name('checkpoint-target.py')
spec = importlib.util.spec_from_file_location('extract', script)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
cases = json.loads(script.with_name('checkpoint-target-cases.json').read_text())
target = cases['target']
digest = bytes.fromhex('12' * 32)
path_hash = 2166136261
for byte in target.encode():
    path_hash = ((path_hash ^ byte) * 16777619) & 0xffffffff
parts = {
    'meta': struct.pack('<dddd', 1, 0, 1, 0), 'origins': b'g1-test', 'memo:cursors': b'{"g1-test":{"segment":2,"bytes":31}}', 'fold': hashlib.sha256((target + '\0put\0' + digest.hex()).encode()).digest(),
    'book.starts': struct.pack('<d', 0), 'book.lengths': struct.pack('<H', len(target.encode())), 'book.hashes': struct.pack('<I', path_hash), 'book.pages': target.encode(),
    'files.flags': b'\x3b', 'files.ms': struct.pack('<d', 1700000000000), 'files.counter': struct.pack('<I', 2), 'files.origin': struct.pack('<H', 0), 'files.bytes': struct.pack('<d', 7), 'files.sha': digest,
    'files.mtime': struct.pack('<d', 1), 'files.seen': struct.pack('<d', 2), 'files.targets': b'',
    'queue.ids': struct.pack('<i', 0), 'queue.flags': b'\x03', 'queue.ms': struct.pack('<d', 1700000000001), 'queue.counter': struct.pack('<I', 3), 'queue.origin': struct.pack('<H', 0), 'queue.bytes': struct.pack('<d', 8), 'queue.sha': bytes.fromhex('34' * 32), 'queue.targets': b'',
}
directory = b''.join(name.encode().ljust(24, b'\0') + struct.pack('<Q', len(data)) for name, data in parts.items())
payload = directory + b''.join(parts.values())
header = bytearray(96)
struct.pack_into('<8sIIIIIIQ', header, 0, b'SEMIOSNP', 1, 9, 1, 1, 1, len(parts), len(payload))
header[40:72] = hashlib.sha256(payload).digest()
header[72:80] = hashlib.sha256(header[:72]).digest()[:8]
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    checkpoint = pathlib.Path(temp) / 'state.ckp'
    checkpoint.write_bytes(header + payload)
    result = module.extract(checkpoint, target)
    assert result['checkpoint']['generation'] == cases['generation']
    assert result['cursors'] == cases['cursors']
    assert all(result['files'][key] == value for key, value in cases['files'].items())
    assert all(result['queue'][key] == value for key, value in cases['queue'].items())
    oracle_path = pathlib.Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🧪️tests/🐍️.py')
    run = subprocess.run(['repo', 'tools', 'exec', '--light', 'python', '--', str(oracle_path), 'checkpoint', str(checkpoint)], capture_output=True, text=True, check=True)
    oracle = next(json.loads(line) for line in run.stdout.splitlines() if line.startswith('{'))
    assert oracle['header']['generation'] == result['checkpoint']['generation']
    for family, expected in (('files', cases['files']), ('queue', cases['queue'])):
        assert all(oracle[family][0][key] == value for key, value in expected.items())
    actual = pathlib.Path(temp) / 'actual.json'
    actual.write_text(json.dumps({'generation': result['checkpoint']['generation'], 'cursors': result['cursors'], 'files': result['files'], 'queue': result['queue']}))
    subprocess.run(['repo', 'tools', 'exec', '--light', 'node', '--', str(script.with_name('checkpoint-target-ajv.cjs')), str(script.with_name('checkpoint-target-cases.json')), str(actual)], capture_output=True, text=True, check=True)
    assert module.extract(checkpoint, cases['absentSubstring'])['path_id'] is None
    batch = module.extract_many(checkpoint, [target, cases['absentSubstring']])
    assert batch['rows'][target]['files'] == result['files'] and batch['rows'][target]['queue'] == result['queue']
    assert batch['rows'][cases['absentSubstring']]['path_id'] is None
    bad = bytearray(checkpoint.read_bytes())
    bad[-1] ^= 1
    checkpoint.write_bytes(bad)
    try:
        module.extract(checkpoint, target)
    except ValueError:
        pass
    else:
        raise AssertionError('corrupt payload accepted')
    print('checkpoint target fixture passed')
