from pathlib import Path
import hashlib,io,json,tarfile
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12")
rows=json.loads((root/"🗑️generated/paused-untracked-files.json").read_text())
items=[]
for row in rows:
    path=Path(row["path"])
    for _ in range(3):
        before=path.stat(); data=path.read_bytes(); after=path.stat()
        if (before.st_size,before.st_mtime_ns)==(after.st_size,after.st_mtime_ns) and len(data)==after.st_size: break
    else: raise RuntimeError(f"changed during preservation: {path}")
    items.append((str(path),hashlib.sha256(data).hexdigest(),data))
archive=root/"🗑️generated/pause-2337-untracked.tar.gz"
manifest={"version":1,"files":[{"path":path,"sha256":digest,"bytes":len(data)} for path,digest,data in items]}
with archive.open("xb") as output:
    with tarfile.open(fileobj=output,mode="w:gz") as tar:
        data=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(); info=tarfile.TarInfo("manifest.json"); info.size=len(data); tar.addfile(info,io.BytesIO(data))
        seen=set()
        for _,digest,data in items:
            if digest in seen: continue
            info=tarfile.TarInfo("blobs/"+digest); info.size=len(data); tar.addfile(info,io.BytesIO(data)); seen.add(digest)
with tarfile.open(archive,"r:gz") as tar:
    for _,digest,_ in items:
        assert hashlib.sha256(tar.extractfile("blobs/"+digest).read()).hexdigest()==digest
print("verified",len(items),"untracked files, archive sha256",hashlib.sha256(archive.read_bytes()).hexdigest())
