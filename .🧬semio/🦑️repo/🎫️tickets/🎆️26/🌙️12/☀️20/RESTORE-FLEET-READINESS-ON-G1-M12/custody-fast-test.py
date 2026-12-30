import json, os, pathlib, subprocess, sys, tempfile

script = pathlib.Path(__file__).with_name('custody-fast.py')
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    (root / '.git' / 'objects').mkdir(parents=True)
    (root / '.cache' / 'f' / 'lost').mkdir(parents=True)
    (root / '.git' / 'index').write_bytes(b'staged')
    (root / '.git' / 'objects' / 'object').write_bytes(b'object')
    (root / '.cache' / 'f' / 'lost' / 'item').write_bytes(b'lost')
    os.symlink('index', root / '.git' / 'link')
    output = pathlib.Path(temp) / 'out'
    result = subprocess.run([sys.executable, str(script), str(root), str(output)], capture_output=True, text=True)
    assert result.returncode == 0, (result.stdout, result.stderr)
    rows = [json.loads(line) for line in (output / 'manifest.jsonl').read_text().splitlines()]
    for path in ('.git/index', '.git/objects/object', '.cache/f/lost/item', '.git/link'):
        assert any(row.get('path') == path for row in rows), path
    verifier = script.with_name('custody-fast-verify.py')
    verified = subprocess.run([sys.executable, str(verifier), str(root), str(output)], capture_output=True, text=True)
    assert verified.returncode == 0, (verified.stdout, verified.stderr)
    assert json.loads((output / 'verification-result.json').read_text())['checked'] == 3
    shard = subprocess.run([sys.executable, str(script.with_name('custody-shard.py')), str(root), str(output)], capture_output=True, text=True)
    assert shard.returncode == 0, (shard.stdout, shard.stderr)
    assert json.loads((output / 'verification-tracked-shard-result.json').read_text())['checked'] == 3
    print('bounded clone and verification fixture passed')
