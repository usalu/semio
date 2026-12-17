"""📦 Combine selector and Boolean scratch changes with exact local base guards."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(__file__).resolve().parent
scene, candidate_name, expected = sys.argv[1:]
scene = Path(scene)
generated = ticket / '🗑️generated'
selector = generated / 'draw-credited-compiler-dec12.zip'
candidate = (ticket / candidate_name).read_bytes()
boolean = scene / '🔀️booleans/🦀️.rs'

def digest(value):
    """🔐 Check a complete source body with SHA-256."""
    return hashlib.sha256(value).hexdigest()

assert digest(selector.read_bytes()) == '74e0c8c2d2b1f2968e78fc703d325027ad77e2b1d237cf6381621287480802cd'
assert digest(candidate) == expected
base = digest(boolean.read_bytes())
assert base == 'b7bb5b57f0b217a2f2cc2c3202cc8293b845e353759196d951f2693de18d8124'
target = generated / f'draw-selector-boolean-scratch-{expected[:12]}.zip'

with zipfile.ZipFile(selector) as original, zipfile.ZipFile(target, 'x', zipfile.ZIP_DEFLATED) as stage:
    manifest = json.loads(original.read('stage.json'))
    assert str(boolean) not in manifest['bases']
    manifest['bases'][str(boolean)] = base
    manifest['id'] = 'draw-selector-boolean-scratch-dec12'
    manifest['title'] = 'Fund Draw Selector and Boolean Result Storage'
    stage.writestr('stage.json', json.dumps(manifest, ensure_ascii=False))
    for entry in original.infolist():
        if entry.filename != 'stage.json':
            stage.writestr(entry, original.read(entry.filename))
    stage.writestr('tree/' + str(boolean), candidate)

with zipfile.ZipFile(target) as stage:
    assert stage.testzip() is None
print(target.name, digest(target.read_bytes()))
