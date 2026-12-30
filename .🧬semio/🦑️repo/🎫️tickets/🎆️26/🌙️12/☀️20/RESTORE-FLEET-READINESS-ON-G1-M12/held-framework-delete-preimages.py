"""🕵️ Observe held framework tombstones against anchored current working preimages."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import time

TICKET = Path(__file__).parent
OBS = TICKET / "🗑️generated" / "queue-custody-0937"
PROTECTED = Path.home() / ".local/share/semio/replica-recovery/g1-m12-20261227-working-overlaps-0947/held-overlap-protected-paths.json"
PROTECTED_SHA256 = "50370a31cd071b95c9e4a98ab60a58df0a44f7f4f73bdb06881dbbd8649e56df"
ROWS_SHA256 = "72f677fcc0869dd4b8f3dd9cab6494194ecb947120039029fe788293bf672846"
LOCAL_INDEX_SHA256 = "a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72"


def pinned(path, digest, maximum):
    """🔐 Read a bounded input and require its pinned digest."""
    with path.open("rb") as stream:
        raw = stream.read(maximum+1)
    if len(raw)>maximum or hashlib.sha256(raw).hexdigest()!=digest:
        raise ValueError(f"unverified {path.name}")
    return raw


def classify(working, register):
    """🧮 Describe working state relative to the held register without assigning authority."""
    if working is None:
        return "sampled-absent"
    if working["operation"] == "link":
        return "link-present"
    if register == ["put",working["sha256"],working["bytes"],working["executable"]]:
        return "file-matches-held-register"
    return "file-differs-from-held-register"


def main():
    """📖 Audit deletes already in the held checkpoint without applying them."""
    model = runpy.run_path(str(TICKET / "working-preimage.py"))
    paths = json.loads(pinned(PROTECTED,PROTECTED_SHA256,1024*1024))
    if len(paths)!=906:
        raise ValueError("unexpected held exclusion inventory")
    excluded = {path.casefold() for path in paths}
    parents = {path[:index] for path in excluded for index,ch in enumerate(path) if ch=="/"}
    rows = [row for row in map(json.loads,pinned(OBS/"rows.jsonl",ROWS_SHA256,20*1024*1024).splitlines())
            if row["operation"]==["delete"] and row["path"].startswith("🧰️framework/")]
    if len(rows)!=123:
        raise ValueError("unexpected framework tombstone scope")
    repo = TICKET.parents[6]
    if repo != Path.cwd():
        raise ValueError("unexpected source root")
    pinned(repo/".git/index",LOCAL_INDEX_SHA256,512*1024*1024)
    root = os.open(repo,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    outcomes = []
    deadline = time.monotonic()+25
    try:
        for row in rows:
            path = row["path"]
            folded = path.casefold()
            blocked = folded in excluded or folded in parents or any(folded[:index] in excluded for index,ch in enumerate(folded) if ch=="/")
            value = None
            if blocked:
                status = "protected"
            elif not model["safe_path"](path) or any(part.startswith("._") for part in path.split("/")):
                status = "excluded-path"
            else:
                try:
                    value = model["read"](root,path,deadline)
                    status = classify(value,row.get("localOperation"))
                except TimeoutError:
                    raise
                except (OSError,ValueError):
                    status = "unknown-preimage"
            outcomes.append({"path":path,"status":status,"working":value,"register":row.get("localOperation")})
    finally:
        os.close(root)
    pinned(repo/".git/index",LOCAL_INDEX_SHA256,512*1024*1024)
    with (OBS/"framework-delete-preimages-1016.json").open("x") as stream:
        json.dump(outcomes,stream,ensure_ascii=False)
    print(json.dumps({"observations":len(outcomes),"status":Counter(row["status"] for row in outcomes)}))


if __name__=="__main__":
    main()
