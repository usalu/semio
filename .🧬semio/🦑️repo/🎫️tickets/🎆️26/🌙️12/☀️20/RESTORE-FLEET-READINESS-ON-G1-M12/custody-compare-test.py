import json, pathlib, subprocess, sys, tempfile

script = pathlib.Path(__file__).with_name('custody-compare.py')
meta = {'dev': 1, 'ino': 2, 'size': 3, 'mtime_ns': 4, 'ctime_ns': 5}
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp)
    source, visible = root / 'source', root / 'visible'
    source.mkdir()
    visible.mkdir()
    (source / 'complete.json').write_text('{}')
    (source / 'manifest.jsonl').write_text(json.dumps({'kind': 'file', 'path': 'a/file', 'metadata': meta}) + '\n')
    (visible / 'manifest.jsonl').write_text('\n'.join(json.dumps({'kind': 'file', 'path': name, 'metadata': meta}) for name in ('a/file', 'b/missing')) + '\n')
    result = subprocess.run([sys.executable, str(script), str(source), str(visible), str(root / 'report.md')], capture_output=True, text=True, check=True)
    counts = json.loads(result.stdout)
    assert counts['same_metadata'] == 1 and counts['missing'] == 1
    print('custody comparison fixture passed')
