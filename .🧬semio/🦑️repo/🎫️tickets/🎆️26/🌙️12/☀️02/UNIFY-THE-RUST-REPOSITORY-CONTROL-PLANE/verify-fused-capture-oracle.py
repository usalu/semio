"""🔏️ Independently hash every copied file and reconstruct the closed Source digest."""
from pathlib import Path
import hashlib
import json
import os
import stat
import sys

source, snapshot, manifest, schema = map(Path, sys.argv[1:5])
expected=sys.argv[5]
policy=json.loads(schema.read_bytes())["definitions"]["Protocol"]["const"]
document=json.loads(manifest.read_bytes())
assert document["version"]==1 and not document["open"]
entries=document["entries"]
def digest(path):
    hash=hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda:stream.read(65536),b""):
            hash.update(chunk)
    return hash.hexdigest()

aggregate=hashlib.sha256()
for path,(fingerprint,recorded) in sorted(entries.items(),key=lambda row:row[0].encode("utf-8")):
    left,right=source/path,snapshot/path
    assert left.is_file() and right.is_file() and not left.is_symlink() and not right.is_symlink(), path
    assert digest(left)==recorded==digest(right), path
    executable=os.name!="nt" and bool(right.lstat().st_mode&(stat.S_IXUSR|stat.S_IXGRP|stat.S_IXOTH))
    assert executable==(fingerprint.split(":")[3]=="x"), path
    value=recorded+(policy["executableMark"] if executable else "")
    aggregate.update(path.encode()+b"\0"+value.encode()+b"\n")
assert "sha256:"+aggregate.hexdigest()==expected
print(json.dumps({"verifiedFiles":len(entries),"digest":expected}))
