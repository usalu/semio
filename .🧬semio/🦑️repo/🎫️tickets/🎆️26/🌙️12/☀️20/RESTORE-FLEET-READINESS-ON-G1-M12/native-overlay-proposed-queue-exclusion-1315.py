"""🛡️ Derive a candidate-specific queue exclusion without changing live holds."""
import hashlib,json,os,runpy,unicodedata
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
patch="ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868"
scope_sha="a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3"
projection_sha="643d95b75c0f9ca6bf9c4073612864b51d5d71575493e759827b9f197c087e60"
projection=json.loads(pinned(generated/"native-overlay-archive-projection-1310.json",projection_sha))
touches=[r for r in projection["paths"] if r["heldQueue"]]
pending=[r for r in touches if not r["excluded"]]
if len(touches)!=4 or len(pending)!=1:
    raise ValueError("unexpected patch scope")
row=pending[0]
name=row["path"]
pinned(generated/"native-worker-policy-refusal-1251.patch",patch)
vault=source["VAULT"]
scope=json.loads(pinned(vault/"protected-receive-paths-2545.json",scope_sha))
queue=[json.loads(line) for line in pinned(source["OBS"]/"rows.jsonl",source["QUEUE_SHA"]).splitlines()]

def normalized(path):
    """🌐 Use the held scope's case-folded NFC identity."""
    return unicodedata.normalize("NFC",path).casefold()

def matches(a,b):
    """🔗 Include parent and child collisions as well as exact names."""
    return a==b or a.startswith(b+"/") or b.startswith(a+"/")

key=normalized(name)
relevant=[event for event in queue if matches(key,normalized(event["path"]))]
if len(queue)!=42324 or len(scope)!=2545 or len(relevant)!=1 or any(matches(key,normalized(path)) for path in scope):
    raise ValueError("unexpected held inputs")
event=relevant[0]
if event["path"]!=name or event["operation"][0]!="put" or event["operation"]!=event["localOperation"]:
    raise ValueError("expected exact same-content held event")
_,sha,n,executable=event["operation"]
pre=pinned(Path(name),sha)
mode="100755" if Path(name).stat().st_mode&0o100 else "100644"
git_oid=hashlib.sha1(f"blob {len(pre)}\0".encode()+pre).hexdigest()
if n!=len(pre) or executable!=(mode=="100755") or [mode,git_oid]!=row["preimage"] or row["preimage"]==row["candidate"]:
    raise ValueError("native manifest preimage changed")
pinned(Path.cwd()/".git/index",source["INDEX_SHA"])
receipt={"version":1,"purpose":"native-candidate-proposed-queue-exclusion","nativeOverlaySha256":patch,
         "candidateProjectionSha256":projection_sha,"baseExclusionsSha256":scope_sha,"indexSha256":source["INDEX_SHA"],
         "queueSha256":source["QUEUE_SHA"],"liveAuthorization":False,"additions":[name],"heldEvent":event,"candidate":row["candidate"]}
out=vault/"g1-m12-native-overlay-proposed-queue-exclusion-1315.json"
flags=os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW
with os.fdopen(os.open(out,flags,0o600),"w",encoding="utf-8") as file:
    json.dump(receipt,file,ensure_ascii=False,separators=(",",":"))
    file.flush()
    os.fsync(file.fileno())
fd=os.open(vault,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try:
    os.fsync(fd)
finally:
    os.close(fd)
print(json.dumps({"touches":len(touches),"draftAdditions":1,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()}))
