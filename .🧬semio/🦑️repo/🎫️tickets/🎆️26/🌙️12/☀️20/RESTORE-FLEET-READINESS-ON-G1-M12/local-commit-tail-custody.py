"""🌿 Preserve committed local Git history after the private checkpoint base."""

import hashlib
import json
import os
from pathlib import Path
import runpy

TICKET=Path(__file__).resolve().parent
A=runpy.run_path(str(TICKET/"private-checkpoint-delta.py"))
OLD=A["OLD"]
GIT=A["git"]
BASE=A["BASE_COMMIT"]
HEAD=A["HEAD"]
UPSTREAM=b"0787ec953e7b2e3d99b740f61f9e43a8c574fe84"
DEST=OLD["VAULT"]/"g1-m12-20261227-local-commit-tail-1219"


def refs():
    """📌 Check the two observed local refs without updating them."""
    if GIT("rev-parse","HEAD","@{upstream}").splitlines()!=[HEAD,UPSTREAM]:
        raise ValueError("the observed work-in-progress refs moved")
    return GIT("symbolic-ref","HEAD").strip().decode()


def graph():
    """🔖 Read the complete committed ancestry range and its root trees."""
    ids=GIT("rev-list","--reverse",BASE.decode()+".."+HEAD.decode()).splitlines()
    if len(ids)!=19 or len(set(ids))!=19 or ids[-1]!=HEAD:
        raise ValueError("committed ancestry range changed")
    commits=A["inspect"](ids)
    if any(kind!=b"commit" for kind,size in commits.values()):
        raise ValueError("noncommit in committed ancestry range")
    bodies=A["bodies"](commits,2*1024*1024)
    roots=set()
    prior={BASE}
    for oid in ids:
        fields=[line.partition(b" ")[::2] for line in bodies[oid].split(b"\n\n",1)[0].splitlines()]
        parents={value for name,value in fields if name==b"parent"}
        trees={value for name,value in fields if name==b"tree"}
        if not parents or not parents<=prior or len(trees)!=1:
            raise ValueError("committed range is not closed against its captured parent")
        roots.update(trees)
        prior.add(oid)
    metadata=A["inspect"](sorted(roots))
    if any(kind!=b"tree" for kind,size in metadata.values()):
        raise ValueError("commit root is not a tree")
    return commits|metadata,bodies|A["bodies"](metadata,4*1024*1024),len(roots)


def main():
    """🔒 Write exclusive private copies and a durable readback receipt."""
    branch=refs()
    metadata,bodies,trees=graph()
    if refs()!=branch:
        raise ValueError("the local branch moved during ancestry observation")
    DEST.mkdir(mode=0o700)
    rows=[]
    for oid,(kind,size) in sorted(metadata.items()):
        key=oid.decode()
        raw=kind+b" "+str(size).encode()+b"\0"+bodies[oid]
        if hashlib.sha1(raw).hexdigest()!=key:
            raise ValueError("object does not match canonical Git framing")
        OLD["write_private"](DEST/key,raw)
        rows.append({"oid":key,"type":kind.decode(),"bytes":size,"sha256":hashlib.sha256(raw).hexdigest()})
    receipt={"version":1,"branch":branch,"head":HEAD.decode(),"upstream":UPSTREAM.decode(),"sharedParent":BASE.decode(),"objects":rows}
    raw=json.dumps(receipt,separators=(",",":"),ensure_ascii=False).encode()
    OLD["write_private"](DEST/"manifest.json",raw)
    for path in (DEST,OLD["VAULT"]):
        fd=os.open(path,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
    if refs()!=branch:
        raise ValueError("local branch changed after custody was written")
    print(json.dumps({"directory":str(DEST),"commits":19,"rootTrees":trees,"payloadBytes":sum(row["bytes"] for row in rows),
                      "receiptSha256":hashlib.sha256(raw).hexdigest()}))


if __name__=="__main__":
    main()
