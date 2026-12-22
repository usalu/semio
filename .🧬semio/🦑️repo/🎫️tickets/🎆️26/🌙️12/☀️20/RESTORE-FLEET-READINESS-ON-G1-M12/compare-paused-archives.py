from pathlib import Path
import hashlib,json,tarfile
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated")
for name in ["pause-2337-preservation.tar.gz","pause-2337-tracked.tar.gz","pause-2337-untracked.tar.gz"]:
    with tarfile.open(root/name,"r:gz") as tar: rows=json.load(tar.extractfile("manifest.json"))["files"]
    changed=[]
    for row in rows:
        path=Path(row["path"])
        try: digest=hashlib.sha256(path.read_bytes()).hexdigest()
        except OSError: digest=None
        if digest!=row["sha256"]: changed.append(row["path"])
    print(name,"rows",len(rows),"changed",len(changed))
    for path in changed: print("changed",path)
