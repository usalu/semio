"""📚 Find committed-tail descendant objects outside current recovery custody."""

import hashlib
import json
import mmap
from pathlib import Path
import runpy

TICKET=Path(__file__).resolve().parent
A=runpy.run_path(str(TICKET/"private-checkpoint-delta.py"))
D=runpy.run_path(str(TICKET/"private-checkpoint-git-census.py"))
P=runpy.run_path(str(TICKET/"private-checkpoint-pack-plan.py"))
OLD=A["OLD"]
TAIL=OLD["VAULT"]/"g1-m12-20261227-local-commit-tail-1219"
PACKS=OLD["VAULT"]/"g1-m12-20261227-private-checkpoint-packs-1212"
TAIL_SHA="1a0cb326291bbea4470eb3198b8dced50bcf90227e22277edd725e37517a869d"
PACKS_SHA="84bc4558009407b46c8d421d69834cdfbd45badfb8132ceb223b73cdccc9f5c0"


def receipt(root,expected):
    """🔏 Read the exact verified custody manifest."""
    raw=OLD["ref_bytes"](root,"manifest.json",32768)
    if hashlib.sha256(raw).hexdigest()!=expected:
        raise ValueError("private archive receipt changed")
    return json.loads(raw)


def count_uncovered(tail,packs):
    """🧩 Subtract the packs already cloned and the exact individual archive copies."""
    roots=sorted(row["oid"].encode() for row in tail["objects"] if row["type"]=="tree")
    copied={bytes.fromhex(row["oid"]) for row in tail["objects"]}
    roots_seen={}
    for i,root in enumerate(roots,1):
        objects,_=D["delta"](root)
        for oid,kind in objects.items():
            prior=roots_seen.setdefault(bytes.fromhex(oid.decode()),kind)
            if prior!=kind:
                raise ValueError("object has conflicting types across commits")
        print(json.dumps({"completedRoots":i,"totalRoots":len(roots),"uniqueObjects":len(roots_seen)}),flush=True)
    links=[oid.hex() for oid,kind in roots_seen.items() if kind==b"gitlink"]
    remaining={oid for oid,kind in roots_seen.items() if kind!=b"gitlink" and oid not in copied}
    for row in packs["files"]:
        if not row["name"].endswith(".idx"):
            continue
        path=PACKS/"objects/pack"/row["name"]
        if P["identity"](path.lstat())!=row["cloneIdentity"]:
            raise ValueError("private pack index clone changed")
        with P["regular"](path) as source, mmap.mmap(source.fileno(),0,access=mmap.ACCESS_READ) as index:
            remaining.difference_update(P["match"](index,remaining))
        if P["identity"](path.lstat())!=row["cloneIdentity"]:
            raise ValueError("private pack index clone changed while read")
    return roots_seen,remaining,links


def main():
    """🧾 Produce an exact read-only list of remaining committed-object custody."""
    head=A["git"]("rev-parse","HEAD").strip()
    if head!=A["HEAD"]:
        raise ValueError("local committed head differs")
    tail=receipt(TAIL,TAIL_SHA)
    packs=receipt(PACKS,PACKS_SHA)
    seen,remaining,links=count_uncovered(tail,packs)
    present,loose=P["pack_coverage"](remaining)
    if A["git"]("rev-parse","HEAD").strip()!=head:
        raise ValueError("local HEAD moved during the census")
    plan={"version":1,"tailReceiptSha256":TAIL_SHA,"currentArchiveReceiptSha256":PACKS_SHA,"head":head.decode(),
          "base":A["BASE_COMMIT"].decode(),"changedObjects":len(seen),"externalGitlinks":links,
          "uncoveredObjects":len(remaining),"newPackSources":present,
          "notIndexed":[{"oid":oid.hex(),"kind":seen[oid].decode()} for oid in sorted(loose)]}
    out=TICKET/"🗑️generated/local-commit-tail-pack-gap-1223.json"
    with out.open("x",encoding="utf-8") as file:
        json.dump(plan,file,separators=(",",":"))
    print(json.dumps({"head":head.decode(),"changedObjects":len(seen),"uncovered":len(remaining),
                      "newPacks":len(present),"newPackLogicalBytes":sum(x["packIdentity"][2] for x in present),
                      "newPackCoverage":[len(x["objects"]) for x in present],"notIndexed":len(loose),
                      "links":len(links),"receiptSha256":hashlib.sha256(out.read_bytes()).hexdigest()}))


if __name__=="__main__":
    main()
