import json, pathlib, subprocess, sys, tempfile

script = pathlib.Path(__file__).with_name('custody-lost-delta.py')
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    base = pathlib.Path(temp)
    root, baseline, output = base / 'root', base / 'baseline', base / 'output'
    lost = root / '.cache/f/lost'
    lost.mkdir(parents=True)
    baseline.mkdir()
    old = lost / 'old'
    old.write_bytes(b'old')
    s = old.lstat()
    meta = {'dev': s.st_dev, 'ino': s.st_ino, 'size': s.st_size, 'mtime_ns': s.st_mtime_ns, 'ctime_ns': s.st_ctime_ns}
    (baseline / 'manifest.jsonl').write_text(json.dumps({'kind': 'file', 'path': '.cache/f/lost/old', 'metadata': meta}) + '\n')
    (lost / 'new').write_bytes(b'new')
    result = subprocess.run([sys.executable, str(script), str(root), str(baseline), str(output)], capture_output=True, text=True)
    assert result.returncode == 0, (result.stdout, result.stderr)
    rows = [json.loads(line) for line in (output / 'manifest.jsonl').read_text().splitlines()]
    assert len(rows) == 1 and rows[0]['path'] == '.cache/f/lost/new' and rows[0]['stable']
    print('lost delta fixture passed')
