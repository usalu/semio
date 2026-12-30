import json, os, pathlib, subprocess, sys, tempfile

sys.dont_write_bytecode = True
script = pathlib.Path(__file__).with_name('custody.py')
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    output = root / 'generated' / 'custody'
    root.mkdir()
    (root / 'dir').mkdir()
    (root / 'dir' / 'file').write_bytes(b'custody test\n')
    os.link(root / 'dir' / 'file', root / 'hardlink')
    os.symlink('dir/file', root / 'link')
    output.parent.mkdir()
    result = subprocess.run([sys.executable, str(script), str(root), str(output)], capture_output=True, text=True)
    assert result.returncode == 0, (result.stdout, result.stderr)
    entries = [json.loads(line) for line in (output / 'manifest.jsonl').read_text().splitlines()]
    files = {row['path']: row for row in entries if row.get('kind') == 'file'}
    assert files['dir/file']['id'] == files['hardlink']['id']
    assert next(row for row in entries if row.get('path') == 'link')['target'] == 'dir/file'
    assert any(row.get('reason') == 'output' for row in entries)
    assert (output / 'complete.json').exists()
    print('custody fixture passed')

import importlib.util
spec = importlib.util.spec_from_file_location('custody', script)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    root.mkdir()
    source = root / 'file'
    source.write_bytes(b'before')
    output = root / 'out'
    original = module.clone
    def racing_clone(a, b):
        original(a, b)
        source.write_bytes(b'changed')
    module.clone = racing_clone
    assert module.main(root, output) == 1
    assert (output / 'incomplete.json').exists()
    assert not (output / 'complete.json').exists()
    print('race fixture passed')

with tempfile.TemporaryDirectory(dir=script.parent / '🗑️generated') as temp:
    root = pathlib.Path(temp) / 'root'
    root.mkdir()
    (root / '.git').mkdir()
    (root / '.git' / 'object').write_bytes(b'git')
    (root / 'source').write_bytes(b'source')
    (root / '.cache').mkdir()
    (root / '.cache' / 'cached').write_bytes(b'cache')
    output = pathlib.Path(temp) / 'external'
    result = subprocess.run([sys.executable, str(script), str(root), str(output), 'source'], capture_output=True, text=True)
    assert result.returncode == 0, (result.stdout, result.stderr)
    rows = [json.loads(line) for line in (output / 'manifest.jsonl').read_text().splitlines()]
    assert any(r.get('path') == '.git' and r.get('reason') == 'separate-git-custody' for r in rows)
    assert any(r.get('path') == 'source' and r.get('kind') == 'file' for r in rows)
    assert next(i for i, r in enumerate(rows) if r.get('path') == 'source' and r.get('kind') == 'file') < next(i for i, r in enumerate(rows) if r.get('path') == '.cache' and r.get('kind') == 'directory')
    print('source-only fixture passed')
