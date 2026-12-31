from pathlib import Path
import hashlib
import json
import os
import re
import sys
import tempfile

base=Path(sys.argv[1])
generated=Path(sys.argv[2])
paths=[Path(value) for value in sys.argv[3:]]
pins=[
    ("1b5f47cd17dcfff70f72eb1cd21679d9a7a2e6fcbcb9d385781fd5eddb5d4d70",2959),
    ("b4b45df280a68a51697d13cd4da3e3b42eddb105fc0f272b368e7801fd6d7d54",430),
]
assert len(paths)==len(pins)
def digest(data):
    return hashlib.sha256(data).hexdigest()
prepared=[]
for path,(expected,size) in zip(paths,pins):
    blob=base/"blobs"/expected[:2]/expected
    data=blob.read_bytes()
    assert len(data)==size and digest(data)==expected, path
    assert path.parent.is_dir() and len(str(path.resolve()).encode("utf-16-le"))//2<=256, path
    if path.suffix==".json":
        json.loads(data)
    if os.path.lexists(path):
        assert not path.is_symlink() and path.is_file() and digest(path.read_bytes())==expected, path
    prepared.append((path,expected,data))
for relative in re.findall(r'from ["\'](\.{1,2}/[^"\']+)["\']',prepared[0][2].decode("utf-8")):
    assert (paths[0].parent/relative).is_file(), relative
generated.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="cavity-authority-",dir=generated) as scratch:
    for index,(path,expected,data) in enumerate(prepared):
        if not os.path.lexists(path):
            staging=Path(scratch)/str(index)
            with staging.open("xb") as file:
                file.write(data)
                file.flush()
                os.fsync(file.fileno())
            try:
                os.link(staging,path)
            except FileExistsError:
                pass
        assert not path.is_symlink() and path.is_file() and digest(path.read_bytes())==expected, path
        print(expected,path)
