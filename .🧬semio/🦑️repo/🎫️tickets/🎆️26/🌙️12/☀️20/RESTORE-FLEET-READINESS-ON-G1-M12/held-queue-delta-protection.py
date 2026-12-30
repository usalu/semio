"""🛡️ Pin the current Git-visible inbound conflicts in private custody."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated"/"queue-custody-0937"
VAULT=Path.home()/".local/share/semio/replica-recovery"
load=runpy.run_path(str(TICKET/"held-queue-working-delta.py"))
pinned=load["pinned"]
filter_rows=runpy.run_path(str(TICKET/"receive-admission.py"))["canonical"]
prior=json.loads(pinned(VAULT/"protected-receive-paths-1375.json",load["PROTECTED_SHA"]))
observed=json.loads(pinned(OBS/"queue-working-delta-1034.json","bc1aed984dec81b06c3a678beeb04d026a8485b111c5f87ba049dbe1e56d01ca"))
add=[row["path"] for row in observed if not row["alreadyDeferred"] and row["operation"]=="put"]
combined=sorted(prior+add)
if len(prior)!=1375 or len(add)!=1170 or len({path.casefold() for path in combined})!=2545 or not all(filter_rows(path) for path in combined):
    raise ValueError("unexpected canonical inbound conflict inventory")
raw=json.dumps(combined,ensure_ascii=False,separators=(",",":")).encode()
name="protected-receive-paths-2545.json"
info=VAULT.lstat()
if not stat.S_ISDIR(info.st_mode) or info.st_uid!=os.getuid() or info.st_mode&0o077:
    raise ValueError("unexpected private root")
directory=os.open(VAULT,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try:
    with os.fdopen(os.open(name,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=directory),"wb") as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    os.fsync(directory)
    with os.fdopen(os.open(name,os.O_RDONLY|os.O_NOFOLLOW,dir_fd=directory),"rb") as stream:
        assert stream.read()==raw
finally:
    os.close(directory)
print(json.dumps({"paths":len(combined),"sha256":hashlib.sha256(raw).hexdigest()}))
