"""Retire named superseded stage prototypes after verifying their hash and process custody."""
from pathlib import Path
import hashlib,json,shutil,stat,subprocess
import sys

g=Path(__file__).parent/"🗑️generated"
base=g/"cs"
assert base.resolve()==base
keep=base/"stage-lock-6f58d57c9364/repo"
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()
assert digest(keep)=="6f58d57c9364ebc63ccc8ef156eb4e2326a8c41d5e73a31d0a7a2fcf00d745e8"
before=shutil.disk_usage(base).free
for prefix in ["ebabee3e8403","7833116e30ca","5836cdbaa6eb","faec891e0dd1"]:
    p=base/("stage-lock-"+prefix)/"repo"
    if not p.exists():continue
    facts=p.lstat()
    assert p.resolve()==p and facts.st_nlink==1 and stat.S_ISREG(facts.st_mode)
    sha=digest(p)
    assert sha.startswith(prefix)
    opened=subprocess.run(["/usr/sbin/lsof","-t","--",p],capture_output=True,timeout=12)
    live=subprocess.check_output(["ps","-axo","command="],text=True)
    if opened.returncode!=1 or opened.stdout or opened.stderr or str(p) in live:continue
    same=p.stat()
    if (same.st_ino,same.st_ctime_ns)!=(facts.st_ino,facts.st_ctime_ns):continue
    p.unlink()
    print(json.dumps({"retired":str(p.relative_to(g)),"sha256":sha,"allocated":facts.st_blocks*512}),flush=True)
print(json.dumps({"before":before,"after":shutil.disk_usage(base).free,"preserved":digest(keep)}))
