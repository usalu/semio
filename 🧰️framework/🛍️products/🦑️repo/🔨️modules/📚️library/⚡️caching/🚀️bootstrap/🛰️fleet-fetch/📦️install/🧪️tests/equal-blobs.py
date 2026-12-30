"""🔮️ Independent reader of pack blobs (Python tarfile): prints every member with its kind, mode, time, owner, owner name and content digest."""
import hashlib,json,sys,tarfile
seen={}
for path in sys.argv[1:]:
    with tarfile.open(path,"r:gz") as archive:
        for member in archive:
            body=hashlib.sha256(archive.extractfile(member).read()).hexdigest() if member.isfile() else ""
            kind="file" if member.isfile() else "dir" if member.isdir() else "other"
            seen[member.name.rstrip("/")]=[kind,member.mode,int(member.mtime),member.uid,member.gid,member.uname+member.gname,body]
print(json.dumps(seen))
