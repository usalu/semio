"""🧷 Compare queued puts with the exact contents in the preserved staged index."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryFile

ROOT=Path(__file__).parent/"🗑️generated/queue-custody-0937"
GIT=["repo","tools","exec","--light","git","--","cat-file"]
ENV={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_NO_LAZY_FETCH":"1","GIT_NO_REPLACE_OBJECTS":"1"}


def hashes(objects):
    """🔐 Stream exact Git blobs and verify identity before comparing their contents."""
    if not objects:
        return {}
    query=b"\n".join(objects)+b"\n"
    descriptions=subprocess.run(GIT+["--batch-check=%(objectname) %(objecttype) %(objectsize)"],env=ENV,input=query,check=True,stdout=subprocess.PIPE,timeout=18).stdout.splitlines()
    if len(descriptions)!=len(objects):
        raise ValueError("incomplete staged object inventory")
    sizes={}
    for oid,line in zip(objects,descriptions,strict=True):
        name,kind,count=line.split()
        if name!=oid or kind!=b"blob":
            raise ValueError("staged object type or identity")
        sizes[oid]=int(count)
    if sum(sizes.values())>128*1024*1024:
        raise ValueError("staged overlap byte budget")
    result={}
    with TemporaryFile(dir=ROOT) as request:
        request.write(query)
        request.seek(0)
        child=subprocess.Popen(GIT+["--batch"],env=ENV,stdin=request,stdout=subprocess.PIPE)
        try:
            for oid in objects:
                name,kind,count=child.stdout.readline(128).split()
                size=sizes[oid]
                if name!=oid or kind!=b"blob" or int(count)!=size:
                    raise ValueError("staged object response mismatch")
                git_hash=hashlib.sha1(b"blob "+count+b"\0")
                content=hashlib.sha256()
                remaining=size
                while remaining:
                    chunk=child.stdout.read(min(65536,remaining))
                    if not chunk:
                        raise ValueError("short staged blob")
                    git_hash.update(chunk)
                    content.update(chunk)
                    remaining-=len(chunk)
                if child.stdout.read(1)!=b"\n" or git_hash.hexdigest().encode()!=oid:
                    raise ValueError("staged blob checksum")
                result[oid.decode()]=content.hexdigest()
            if child.wait(timeout=12)!=0:
                raise ValueError("staged blob reader exit")
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=12)
    return result


def main():
    """📋 Preserve the distinction between compatible and conflicting staged paths."""
    with (ROOT/"staged-overlaps.jsonl").open() as stream:
        rows=list(map(json.loads,stream))
    modes={"100644","100755"}
    wanted=list(dict.fromkeys(row["stagedOid"].encode() for row in rows if row["operation"][0]=="put" and row["stagedMode"] in modes))
    staged=hashes(wanted)
    counts=Counter()
    for row in rows:
        mode,operation=row["stagedMode"],row["operation"]
        if mode=="000000":
            state="same-delete" if operation[0]=="delete" else "queued-put-on-staged-delete"
        elif operation[0]=="delete":
            state="queued-delete-on-staged-file"
        elif mode not in modes:
            state="staged-type-differs"
        elif staged[row["stagedOid"]]!=operation[1]:
            state="staged-content-differs"
        elif (mode=="100755")!=operation[3]:
            state="staged-executable-differs"
        else:
            state="same-file-content-and-mode"
        counts[state]+=1
    print(json.dumps({"comparedRows":len(rows),"verifiedStagedBlobs":len(staged),"dispositions":dict(counts)}))


if __name__=="__main__":
    main()
