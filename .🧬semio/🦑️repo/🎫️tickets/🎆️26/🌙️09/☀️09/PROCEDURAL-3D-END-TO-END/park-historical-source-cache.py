"""🗃️ Park a prior compiler cache after comparing its complete archive with the inactive source."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tarfile

ticket = Path(__file__).resolve().parent
generated = ticket/"🗑️generated"
scratch = Path((generated/"native-test-scratch.path").read_text()).resolve(strict=True)
assert (scratch/".owner").read_text()==str(generated)
base=Path.cwd()/".cache/g3d-native"
root=base/"s"
archive=scratch/"historical-source-cache.tar.gz"
receipt=generated/"historical-source-cache-parked.json"
def digest(f):
    h=hashlib.sha256()
    for chunk in iter(lambda:f.read(1<<20),b""):h.update(chunk)
    return h.digest()
if sys.argv[1:] == ["--restore"]:
    assert receipt.is_file() and not root.exists()
    with archive.open("rb") as f: assert digest(f).hex()==json.loads(receipt.read_text())["sha256"]
    subprocess.run(["tar", "-xzf", str(archive), "-C", str(base)], check=True)
    receipt.unlink()
    print("Restored prior native source cache",flush=True)
    sys.exit()
assert root.is_dir() and not root.is_symlink() and (root/"Cargo.toml").is_symlink()
assert not receipt.exists()
seen=set()
with tarfile.open(archive,"r|gz") as source:
    for member in source:
        name=Path(member.name)
        if name.name.startswith("._") and not (base/name).exists():
            assert member.isfile() and source.extractfile(member).read(4) == bytes.fromhex("00051607")
            continue
        assert not name.is_absolute() and name.parts[0]=="s" and ".." not in name.parts
        p=base/name
        st=p.lstat()
        if member.isdir():assert stat.S_ISDIR(st.st_mode)
        elif member.issym():assert os.readlink(p)==member.linkname
        elif member.islnk():assert os.path.samefile(p,base/member.linkname)
        elif member.isfile():
            with p.open("rb") as f:assert st.st_size==member.size and digest(f)==digest(source.extractfile(member))
        else:raise AssertionError(member.name)
        seen.add(name.as_posix())
actual={"s"}
latest=0
for directory, dirs, files in os.walk(root):
    for entry in files+dirs:
        p=Path(directory)/entry
        actual.add(p.relative_to(base).as_posix())
        latest=max(latest,p.lstat().st_mtime_ns)
assert seen==actual,(seen-actual,actual-seen)
assert latest < (generated/"requester-native-build-3.log").stat().st_mtime_ns
retired=base/"s.verified-procedural3d-park"
assert not retired.exists()
with archive.open("rb") as f: archive_sha=digest(f).hex()
root.rename(retired)
receipt.write_text(json.dumps({"archive":str(archive),"members":len(seen),"original":str(root),"sha256":archive_sha}))
shutil.rmtree(retired)
print("Verified and parked",len(seen),"prior native source cache entries",flush=True)
