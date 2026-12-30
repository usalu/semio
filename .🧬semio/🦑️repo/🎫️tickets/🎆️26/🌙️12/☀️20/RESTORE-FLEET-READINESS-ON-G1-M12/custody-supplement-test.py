import json, pathlib, subprocess, sys, tempfile

script = pathlib.Path(__file__).with_name('custody-supplement.py')
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    base = pathlib.Path(temp)
    root = base / 'root'
    root.mkdir()
    (root / 'file').write_bytes(b'current')
    (root / 'directory').mkdir()
    report = base / 'report.md'
    report.write_text('- Source error: `file` changed\n- Source error: `directory` changed\n- Source error: `.cache/transient` changed\n')
    run = subprocess.run([sys.executable, str(script), str(root), str(report), str(base / 'selection'), str(base / 'output')], capture_output=True, text=True)
    assert run.returncode == 0, (run.stdout, run.stderr)
    assert json.loads((base / 'output' / 'manifest.jsonl').read_text())['path'] == 'file'
    assert len(json.loads((base / 'selection' / 'skipped.json').read_text())) == 1
    print('supplement fixture passed')
