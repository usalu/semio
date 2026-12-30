"""🛡️ Check archived staged conflicts against the existing held receive exclusions."""
from collections import Counter
import hashlib,json,runpy,sys,unicodedata
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
obs=Path(sys.argv[2])
comparison=json.loads(pinned(obs,sys.argv[3]))
queue=[json.loads(line)["path"] for line in pinned(source["OBS"]/"rows.jsonl",source["QUEUE_SHA"]).splitlines()]
excluded=json.loads(pinned(source["VAULT"]/"protected-receive-paths-2545.json","a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3"))
if len(queue)!=42324 or len(excluded)!=2545 or len(comparison["records"])!=6573:
    raise ValueError("unexpected held or comparison scope")
normalize=lambda path:unicodedata.normalize("NFC",path).casefold()

def prefixes(path):
    """🧭 Return the exact normalized path's physical-name ancestors."""
    return {path[:i] for i,char in enumerate(path) if char=="/"}

def touches(named,ancestors,name):
    """🔗 Test exact, ancestor and descendant relationships."""
    return name in named or name in ancestors or bool(prefixes(name)&named)

conflicts={normalize(row["path"]) for row in comparison["records"] if row["outcome"]=="differs_from_both"}
conflict_parents={prefix for path in conflicts for prefix in prefixes(path)}
exclusions={normalize(path) for path in excluded}
exclude_parents={prefix for path in exclusions for prefix in prefixes(path)}
touches_queue=[path for path in queue if touches(conflicts,conflict_parents,normalize(path))]
uncovered=[path for path in touches_queue if not touches(exclusions,exclude_parents,normalize(path))]
summary={"archivedConflicts":len(conflicts),"heldQueueTouches":len(touches_queue),"alreadyExcluded":len(touches_queue)-len(uncovered),"uncovered":len(uncovered)}
out=ticket/"🗑️generated"/(Path(sys.argv[4]).name if len(sys.argv)>4 else "remote-stage-conflict-coverage-1304.json")
with out.open("x") as f:
    json.dump({**summary,"conflictQueuePaths":touches_queue,"uncovered":uncovered},f,ensure_ascii=False)
print({**summary,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
