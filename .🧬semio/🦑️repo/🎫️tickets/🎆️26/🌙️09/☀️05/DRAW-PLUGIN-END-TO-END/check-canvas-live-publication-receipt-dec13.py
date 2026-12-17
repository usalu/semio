from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import sys
ticket=Path(__file__).parent
original=ticket/'check-canvas-source-succession-held-linked-dec13.py'
script=original.read_text().replace('check-canvas-source-succession-held-dec13.rs','check-canvas-live-publication-receipt-dec13.rs')
needle='''    files={root/n.removeprefix("tree/"):z.read(n).decode() for n in z.namelist() if n.startswith("tree/")}
'''
replacement=needle+'''
with ZipFile(out/"wgpu-canvas-live-publication-receipt-dec13.zip") as z:
    import json
    manifest=json.loads(z.read("stage.json"))
    for name in z.namelist():
        if name.startswith("tree/"):
            path=root/name.removeprefix("tree/")
            assert sha256(files[path].encode()).hexdigest()==manifest["dependencies"][name.removeprefix("tree/")]
            files[path]=z.read(name).decode()
'''
assert script.count(needle)==1;script=script.replace(needle,replacement)
sys.argv=[str(original),'wgpu-mounted-canvas-read-only-press-checked-candidate-dec13','--link-caller']
exec(compile(script,str(original),'exec'),{'__file__':str(original),'sha256':sha256})
