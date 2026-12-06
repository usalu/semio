"""🍎 Compare the registered Rust clone worker and system copier on a sealed repository subtree."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import stat
import sys
import subprocess
import tempfile
import time

ticket = Path(__file__).resolve().parent
workspace = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
routes = generated/"routes"
variant = sys.argv[1] if len(sys.argv)>1 else "debug"
subject = json.loads((routes/("directory-clone-"+variant+".json")).read_bytes())
binary = Path(subject["path"])
assert hashlib.sha256(binary.read_bytes()).hexdigest()==subject["sha256"]
cut = workspace/".cache/s/e8bcdda6eb91"
source = next(cut.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build"))
def inventory(root):
    rows = []
    for path in [root,*sorted(root.rglob("*"))]:
        st = path.lstat()
        if path.is_symlink(): data=os.readlink(path)
        elif stat.S_ISREG(st.st_mode):
            with path.open("rb") as stream: data=hashlib.file_digest(stream,"sha256").hexdigest()
        elif path.is_dir(): data=None
        else: raise ValueError(path)
        rows.append((path.relative_to(root).as_posix(),st.st_mode,data))
    return rows
expected = inventory(source)
rows = []
order = ["system","rust","rust","system"]
if len(sys.argv)>2 and sys.argv[2]=="repeat":
    order += ["rust","system","system","rust"]
for method in order:
    with tempfile.TemporaryDirectory(prefix="subtree-",dir=generated) as scratch:
        path = Path(scratch)/"tree"
        start = time.monotonic()
        if method=="system":
            subprocess.run(["/bin/cp","-cR",source,path],check=True)
        else:
            result = subprocess.run([binary,"--clone-source-snapshot-v1"],input=json.dumps({"source":str(source),"target":str(path)}),text=True,capture_output=True,check=True)
            assert json.loads(result.stdout)=={"cloned":True}
        elapsed = time.monotonic()-start
        assert inventory(path)==expected
        rows.append({"method":method,"seconds":elapsed})
        print(method,elapsed,flush=True)
proof={"binary":subject["sha256"],"source":json.loads((cut/".snapshot.json").read_bytes())["digest"],"subtree":str(source.relative_to(cut)),"entries":len(expected),"observations":rows}
(routes/("native-snapshot-subtree-benchmark-"+variant+".json")).write_text(json.dumps(proof,indent=2,ensure_ascii=False))
