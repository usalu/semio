"""🖱️ Read effective Canvas2D input metadata at the press that owns it."""

import hashlib
import json
from pathlib import Path
import zipfile

generated = Path(__file__).resolve().parent / '🗑️generated'
digest = lambda body: hashlib.sha256(body).hexdigest()
archive = generated / 'draw-canvas-frame-validation-parity-dec13.zip'
assert digest(archive.read_bytes()) == '467b6ef1f957215d65987561ffa6d475701db7dc0cfbbf93df4d225d8786e9f2'
with zipfile.ZipFile(archive) as source:
    path, = [name for name in source.namelist() if '/📐️Canvas2dHost/🗂️layers-session/' in name]
    baseline = source.read(path).decode()

def replace(body, old, new):
    """🎯 Require an exact guarded source anchor for every change."""
    if old not in body:
        old, new = (text.replace("\n", "\r\n") for text in (old, new))
    assert body.count(old) == 1, old
    return body.replace(old, new)

body = baseline
body = replace(body, '  private activeUtility = "selectDirect";\n', '')
body = replace(body, '  private leftDragPans = false;\n  private releaseAfterMove = false;\n', '')
body = replace(body, '  private rightDragPans = false;\n', '')
body = replace(body, '''    const meta = records.find((record) => record.role === "meta");
    if (meta?.utility) this.activeUtility = meta.utility;
    if (meta) {
      this.leftDragPans = meta.leftDragPans === true;
      this.rightDragPans = meta.rightDragPans === true;
      this.releaseAfterMove = meta.releaseAfterMove === true;
      this.localDrag = meta.localDrag ?? null;
      this.localSelect = meta.localSelect === true;
    }
''', '')
body = replace(body, '''    const rightPans = button === 2 && this.rightDragPans;
    if (button === 1 || rightPans || this.activeUtility === "transformMove") {''', '''    const meta = this.parseLayers().find((record) => record?.role === "meta");
    this.localDrag = meta?.localDrag ?? null;
    this.localSelect = meta?.localSelect === true;
    const rightPans = button === 2 && meta?.rightDragPans === true;
    if (button === 1 || rightPans || meta?.utility === "transformMove") {''')
body = replace(body, 'button === 0 && this.leftDragPans &&', 'button === 0 && meta?.leftDragPans === true &&')
data = dict(path=path.removeprefix('tree/'), base=digest(baseline.encode()), sha=digest(body.encode()), body=body)
(generated / 'browser-canvas-utility-input-dec13.json').write_text(json.dumps(data, ensure_ascii=False))
print(data['path'], data['base'], data['sha'])
