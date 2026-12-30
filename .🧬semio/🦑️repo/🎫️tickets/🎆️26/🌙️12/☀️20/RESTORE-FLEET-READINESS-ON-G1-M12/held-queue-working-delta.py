"""🔍 Compare the held queue with the current Git-visible working delta."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import runpy
from unicodedata import normalize

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated"/"queue-custody-0937"
VAULT=Path.home()/".local/share/semio/replica-recovery"
QUEUE_SHA="72f677fcc0869dd4b8f3dd9cab6494194ecb947120039029fe788293bf672846"
INDEX_SHA="a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72"
PROTECTED_SHA="5e31ee2851d21e442cb3f653c45dec5735a541523c056085f2756e38ba12c25e"


def pinned(path,expected):
    """🧷 Check an input's bytes against its pinned recovery provenance."""
    raw=path.read_bytes()
    if hashlib.sha256(raw).hexdigest()!=expected:
        raise ValueError(f"{path.name} changed since custody")
    return raw


def select(queue,status,protected):
    """🔗 Find queued worktree paths touched by currently visible changes."""
    def folded(path):
        return normalize("NFC",path).casefold()

    def parents(path):
        return {path[:i] for i,character in enumerate(path) if character=="/"}

    names={folded(path) for _,path,old in status for path in (path,old) if path is not None}
    name_parents={parent for path in names for parent in parents(path)}
    protected_names={folded(path) for path in protected}
    protected_parents={parent for path in protected_names for parent in parents(path)}
    result=[]
    for row in queue:
        path=row["path"]
        key=folded(path)
        ancestors=parents(key)
        touches=key in names or key in name_parents or bool(ancestors & names)
        if not touches or any(part in (".git",".cache",".claude") for part in key.split("/")):
            continue
        already=key in protected_names or key in protected_parents or bool(ancestors & protected_names)
        result.append({"path":path,"operation":row["operation"][0],"alreadyDeferred":already})
    return result


def main():
    """📌 Capture a diagnostic list without updating refs, index or working files."""
    root=TICKET.parents[6]
    if root!=Path.cwd():
        raise ValueError("unexpected working root")
    protected=json.loads(pinned(VAULT/"protected-receive-paths-1375.json",PROTECTED_SHA))
    queue=list(map(json.loads,pinned(OBS/"rows.jsonl",QUEUE_SHA).splitlines()))
    if len(queue)!=42324 or len(protected)!=1375:
        raise ValueError("unexpected held queue or protected-path scope")
    index=root/".git/index"
    pinned(index,INDEX_SHA)
    reader=runpy.run_path(str(TICKET/"custody-visible.py"))["enumerate_status"]
    status=reader(root,OBS)
    pinned(index,INDEX_SHA)
    if not status:
        raise ValueError("missing expected working dirtiness observation")
    result=select(queue,status,protected)
    bounded=OBS/"queue-working-delta-1034.json"
    with bounded.open("x") as stream:
        json.dump(result,stream,ensure_ascii=False)
    print(json.dumps({"statusRows":len(status),"intersects":len(result),"alreadyDeferred":sum(row["alreadyDeferred"] for row in result),
        "additions":Counter(row["operation"] for row in result if not row["alreadyDeferred"])}))


if __name__=="__main__":
    main()
