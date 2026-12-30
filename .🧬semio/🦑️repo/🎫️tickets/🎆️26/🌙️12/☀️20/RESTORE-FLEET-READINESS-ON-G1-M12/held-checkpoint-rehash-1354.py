"""🔒 Rehash the current held checkpoint against fixed recovery anchors."""
import hashlib,json,os,signal,stat
from pathlib import Path

ticket=Path(__file__).parent
packet=Path.home()/".local/share/semio/replica-recovery/g1-m12-unsigned-cut-request-20261227-1117.json"
raw=packet.read_bytes()
if hashlib.sha256(raw).hexdigest()!="7b81e931420b2e4f22a94c35450e49d9fd9ba932afc05ee7867e80d23b9a4e93":
    raise ValueError("private diagnostic packet differs")
previous=json.loads(raw)
paths={k:Path(v) for k,v in {"index":".git/index","checkpoint":".cache/f/state.ckp","wal":".cache/f/state.wal",
       "sync":".cache/f/sync.json","marker":".cache/f/boot/rebaseline.json",
       "head":"/Volumes/semio-store/v1/origins/g1-m12/head.json","cut":".cache/f/replica-cut.json"}.items()}
stamp=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)

def digest(path,limit):
    """🔏 Hash a bounded stable physical inode."""
    h=hashlib.sha256()
    with os.fdopen(os.open(path,os.O_RDONLY|os.O_NOFOLLOW),"rb") as f:
        first=os.fstat(f.fileno())
        if not stat.S_ISREG(first.st_mode) or first.st_size>limit:
            raise ValueError("unexpected recovery anchor bounds")
        if limit<65537:
            value=f.read(limit+1)
            h.update(value)
            size=len(value)
        else:
            value=None
            size=0
            while block:=f.read(1024**2):
                size+=len(block)
                if size>limit:
                    raise ValueError("recovery anchor grew during hash")
                h.update(block)
        if size!=first.st_size or stamp(first)!=stamp(os.fstat(f.fileno())) or stamp(first)!=stamp(path.lstat()):
            raise ValueError("recovery anchor moved")
    return h.hexdigest(),value,stamp(first)

def expire(*_):
    """⏳ Bound this observer without disturbing the live owner."""
    raise TimeoutError("held checkpoint read exceeded budget")

signal.signal(signal.SIGALRM,expire)
signal.alarm(12)
before={name:digest(paths[name],4096) for name in ("sync","head","marker","wal")}
ck=digest(paths["checkpoint"],272*1024**2)
idx=digest(paths["index"],96*1024**2)
telemetry=digest(paths["cut"],65536)
after={name:digest(paths[name],4096) for name in before}
if before!=after or ck[2]!=stamp(paths["checkpoint"].lstat()) or idx[2]!=stamp(paths["index"].lstat()):
    raise ValueError("held anchor moved across observation")
expected=previous["local"]; held=previous["held"]
cut=json.loads(telemetry[1])
if previous["authorization"]!="none" or cut["origin"]!="g1-m12" or cut["cursors"]!=held["starts"] or len(cut["cursors"])!=23:
    raise ValueError("held cursor basis differs")
if (ck[0],idx[0],after["sync"][0],after["head"][0],after["marker"][0],after["wal"][1])!=(held["checkpointSha256"],expected["indexSha256"],expected["syncSha256"],expected["publishedHeadSha256"],expected["markerSha256"],b""):
    raise ValueError("current anchors differ from the private diagnostic predecessors")
signal.alarm(0)
out=ticket/"🗑️generated/held-checkpoint-rehash-1354.json"
result={"checkpointSha256":ck[0],"checkpointBytes":ck[2][2],"indexSha256":idx[0],"sync":json.loads(after["sync"][1]),
        "publishedHeadSha256":after["head"][0],"markerSha256":after["marker"][0],"walBytes":len(after["wal"][1]),"cursorCount":len(cut["cursors"]),
        "currentTelemetryWallMs":cut["wallMs"],"heldGeneration":held["generation"],"proposalAuthorization":"none"}
with out.open("x") as f:
    json.dump(result,f)
print({**result,"receiptSha256":hashlib.sha256(out.read_bytes()).hexdigest()})
