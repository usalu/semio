"""🧾️ Stage the funded authored preorder on top of the guarded Draw selector."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(sys.argv[1])
generated = ticket / '🗑️generated'
input_archive = generated / 'draw-hidden-trace-selector-integrated-dec12.zip'
output = generated / 'draw-trace-funded-preorder-dec12.zip'
with zipfile.ZipFile(input_archive) as source:
    manifest = json.loads(source.read('stage.json'))
    entry, = [name for name in source.namelist() if name.endswith('/📖️preorder.rs') or name.endswith('preorder.rs')]
    manifest.update(id='draw-trace-funded-preorder-dec12', title='Fund Native Draw Authored Traversal')
    with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as stage:
        for name in source.namelist():
            if name == 'stage.json':
                data = json.dumps(manifest, ensure_ascii=False).encode()
            elif name == entry:
                data = (ticket / 'draw-trace-funded-preorder-dec12.rs').read_bytes()
            else:
                data = source.read(name)
            stage.writestr(name, data)
with zipfile.ZipFile(output) as stage:
    assert stage.testzip() is None
print(hashlib.sha256(output.read_bytes()).hexdigest())
