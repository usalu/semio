import json, pathlib, subprocess, sys, tempfile

script = pathlib.Path(__file__).with_name('custody-current.py')
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    old = pathlib.Path(temp) / 'old'
    output = pathlib.Path(temp) / 'current'
    root.mkdir()
    old.mkdir()
    (root / 'file').write_bytes(b'current')
    (old / 'verification.jsonl').write_text(json.dumps({'path': 'file', 'ok': False}) + '\n')
    run = subprocess.run([sys.executable, str(script), str(root), str(old), str(output)], capture_output=True, text=True)
    assert run.returncode == 0, (run.stdout, run.stderr)
    row = json.loads((output / 'manifest.jsonl').read_text())
    assert row['path'] == 'file' and row['source_sha256'] == row['clone_sha256']
    print('current-variant fixture passed')

with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    old = pathlib.Path(temp) / 'old'
    output = pathlib.Path(temp) / 'current'
    root.mkdir()
    old.mkdir()
    (root / 'file').write_bytes(b'current')
    (old / 'verification.jsonl').write_text(''.join(json.dumps({'path': name, 'ok': False}) + '\n' for name in ('missing', 'file')))
    run = subprocess.run([sys.executable, str(script), str(root), str(old), str(output)], capture_output=True, text=True)
    assert run.returncode == 1, (run.stdout, run.stderr)
    rows = [json.loads(line) for line in (output / 'manifest.jsonl').read_text().splitlines()]
    assert any(row.get('path') == 'missing' and 'error' in row for row in rows)
    assert any(row.get('path') == 'file' and row.get('stable') for row in rows)
    print('partial-variant fixture passed')
