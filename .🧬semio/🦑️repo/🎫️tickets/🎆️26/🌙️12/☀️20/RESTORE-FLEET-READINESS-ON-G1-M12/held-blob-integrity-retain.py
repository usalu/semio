"""🧾 Retain the completed held-queue content attestation outside generated output."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat

ticket=Path(__file__).parent
scanner=runpy.run_path(str(ticket/"held-blob-presence.py"))
expected=scanner["requirements"]()
batch_size=scanner["BATCH"]
observed=scanner["OBSERVATION"]/"blob-sha256"
vault=Path.home()/".local/share/semio/replica-recovery"
destination="held-queue-8997-verified-content.json"

batches=[]
for index,start in enumerate(range(0,len(expected),batch_size)):
    path=observed/f"{index:03d}.json"
    raw=path.read_bytes()
    rows=json.loads(raw)
    scope=expected[start:start+batch_size]
    scanner["checked_rows"](rows,scope,{"verified"})
    batches.append({"sha256":hashlib.sha256(raw).hexdigest(),"rows":len(scope)})

document={
    "version":1,"checkpointGeneration":8997,
    "checkpointSha256":"4c64d03871d4753dd08f2cd143a293a618bf399cd5f7e7fb758fc9e2ad882ec6",
    "queueInventorySha256":scanner["PUTS_SHA256"],"batches":batches,
    "operation":"observed-content-sha256","entries":expected,
}
raw=json.dumps(document,separators=(",",":")).encode()
prior=vault.lstat()
if not stat.S_ISDIR(prior.st_mode) or prior.st_uid!=os.getuid() or prior.st_mode&0o077:
    raise ValueError("unexpected private root")
directory=os.open(vault,os.O_NOFOLLOW|os.O_DIRECTORY)
try:
    with os.fdopen(os.open(destination,os.O_WRONLY|os.O_EXCL|os.O_CREAT|os.O_NOFOLLOW,0o600,dir_fd=directory),"wb") as stream:
        stream.write(raw);stream.flush();os.fsync(stream.fileno())
    os.fsync(directory)
    with os.fdopen(os.open(destination,os.O_RDONLY|os.O_NOFOLLOW,dir_fd=directory),"rb") as stream:
        if stream.read()!=raw:
            raise ValueError("private content receipt differs")
finally:
    os.close(directory)
print(json.dumps({"rows":len(expected),"bytes":sum(size for _,size in expected),"batches":len(batches),"receiptSha256":hashlib.sha256(raw).hexdigest()}))
