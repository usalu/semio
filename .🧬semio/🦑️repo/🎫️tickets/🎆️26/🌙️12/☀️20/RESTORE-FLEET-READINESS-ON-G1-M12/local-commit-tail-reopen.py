"""🧪 Reopen the preserved local commit tail using only recovery objects."""

from hashlib import sha1,sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import zlib

TICKET=Path(__file__).resolve().parent
OLD=runpy.run_path(str(TICKET/"queue-private-ref-custody.py"))
BASE=OLD["VAULT"]
TAIL=BASE/"g1-m12-20261227-local-commit-tail-1219"
PACKS=BASE/"g1-m12-20261227-private-checkpoint-packs-1212"
EXPECTED="1a0cb326291bbea4470eb3198b8dced50bcf90227e22277edd725e37517a869d"
OUTPUT=TICKET/"🗑️generated/local-commit-tail-reopen"


def restore_objects(receipt):
    """🔐 Decode verified custody envelopes into an exclusive disposable object directory."""
    OUTPUT.mkdir(mode=0o700)
    found={"commit":set(),"tree":set()}
    for row in receipt["objects"]:
        oid,kind,size=row["oid"],row["type"],row["bytes"]
        raw=OLD["ref_bytes"](TAIL,oid,size+64)
        if (kind not in found or oid in found[kind] or
                len(raw)!=len(f"{kind} {size}".encode())+1+size or
                not raw.startswith(f"{kind} {size}".encode()+b"\0") or
                sha1(raw).hexdigest()!=oid or sha256(raw).hexdigest()!=row["sha256"]):
            raise ValueError("archive object failed independent verification")
        found[kind].add(oid)
        shard=OUTPUT/oid[:2]
        shard.mkdir(mode=0o700,exist_ok=True)
        OLD["write_private"](shard/oid[2:],zlib.compress(raw))
    if {kind:len(ids) for kind,ids in found.items()}!={"commit":19,"tree":19}:
        raise ValueError("incomplete custody range")
    return found


def reopen(receipt, ids):
    """🌿 Read the commit range through Git with only explicit recovery alternates."""
    env=dict(os.environ,GIT_OBJECT_DIRECTORY=str(OUTPUT),GIT_ALTERNATE_OBJECT_DIRECTORIES=str(PACKS/"objects"),
             GIT_NO_LAZY_FETCH="1",GIT_NO_REPLACE_OBJECTS="1",GIT_OPTIONAL_LOCKS="0",GIT_TERMINAL_PROMPT="0")
    prefix=["repo","tools","exec","--light","git","--"]
    def git(*args):
        return subprocess.run(prefix+list(args),env=env,capture_output=True,timeout=12,check=True).stdout
    before=git("rev-parse","HEAD","@{upstream}").decode().splitlines()
    if before!=[receipt["head"],receipt["upstream"]] or git("cat-file","-t",receipt["sharedParent"]).strip()!=b"commit":
        raise ValueError("live refs changed or preserved parent unavailable")
    line=git("rev-list","--reverse","--topo-order",receipt["sharedParent"]+".."+receipt["head"]).decode().splitlines()
    if len(line)!=19 or set(line)!=ids["commit"] or line[-1]!=receipt["head"]:
        raise ValueError("reopened commit chain differs from receipt")
    tree=git("rev-parse","--verify",receipt["head"]+"^{tree}").strip().decode()
    if tree not in ids["tree"] or git("cat-file","-t",tree).strip()!=b"tree":
        raise ValueError("HEAD root tree unavailable")
    if git("rev-parse","HEAD","@{upstream}").decode().splitlines()!=before:
        raise ValueError("live refs moved during reopen")
    print(json.dumps({"reopenedCommits":len(line),"verifiedRootTrees":len(ids["tree"]),"archivedParent":True,
                      "headRootReopened":True,"liveRefsMatched":True}))


def main():
    """📦 Validate independent receipt and reopen the saved range."""
    raw=OLD["ref_bytes"](TAIL,"manifest.json",32768)
    if sha256(raw).hexdigest()!=EXPECTED:
        raise ValueError("commit tail receipt differs")
    receipt=json.loads(raw)
    reopen(receipt,restore_objects(receipt))


if __name__=="__main__":
    main()
