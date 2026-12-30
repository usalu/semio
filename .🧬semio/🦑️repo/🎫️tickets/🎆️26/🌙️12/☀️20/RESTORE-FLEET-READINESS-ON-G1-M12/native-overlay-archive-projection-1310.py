"""🩺️ Compare the native candidate's preimages with the archived branch."""
from collections import Counter
import hashlib,json,os,signal,subprocess,sys,threading,unicodedata
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
projector=ticket/"remote-tree-staged-projection-1308.py"
header=projector.read_text().split('\nsource["pinned"](idx,source["INDEX_SHA"])',1)[0]
scope={"__file__":str(projector)}
sys.argv.insert(1,str(ticket))
exec(compile(header,str(projector),"exec"),scope)
sys.argv.pop(1)
source=scope["source"]
pinned=source["pinned"]
patch=pinned(generated/"native-worker-policy-refusal-1251.patch","ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868")
names=tuple(line[6:] for line in patch.decode().splitlines() if line.startswith("--- a/"))
if len(names)!=len(set(names)) or len(names)!=17:
    raise ValueError(f"unexpected native patch path count {len(names)}")
helper=ticket/"native-worker-policy-rustfmt-check.py"
definition=helper.read_text().split("for name, data, digest, hunks in rendered:",1)[0]
lines=definition.splitlines(keepends=True)
for i,line in enumerate(lines):
    if line.startswith("targets="):
        lines[i]=f"targets={names!r}\n"
    if line.startswith("assert len(rendered)==2"):
        lines[i]=f"assert len(rendered)=={len(names)} and len({{r[0] for r in rendered}})=={len(names)}\n"
rendered={"__file__":str(helper)}
exec(compile("".join(lines),str(helper),"exec"),rendered)
report=json.loads(pinned(generated/"remote-tree-staged-projection-1308.json","95e5263689c5d277b3abbaeb1b2af78f242251cf0580fd34a022761a72fade3c"))
staged={row["path"]:row for row in report["records"]}
resolved={os.fsencode(name):tuple(staged[name]["archived"]) for name in names if name in staged}
with subprocess.Popen(scope["git"]+["cat-file","--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=scope["env"],start_new_session=True) as batch:
    timer=threading.Timer(60,lambda: os.killpg(batch.pid,signal.SIGKILL))
    timer.start()
    try:
        scope["batch"]=batch
        scope["project"](scope["remote_tree"],[(encoded,encoded) for encoded in map(os.fsencode,names) if encoded not in resolved],resolved)
        batch.stdin.close()
        if batch.wait(timeout=5)!=0:
            raise ValueError("private Git batch reader failed")
    finally:
        timer.cancel()
        if batch.poll() is None:
            os.killpg(batch.pid,signal.SIGKILL)
if len(resolved)!=len(names):
    raise ValueError("incomplete native archived projection")
normalize=lambda path:unicodedata.normalize("NFC",path).casefold()
queue=[normalize(json.loads(line)["path"]) for line in pinned(source["OBS"]/"rows.jsonl",source["QUEUE_SHA"]).splitlines()]
exclusions=[normalize(path) for path in json.loads(pinned(source["VAULT"]/"protected-receive-paths-2545.json","a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3"))]
if len(queue)!=42324 or len(exclusions)!=2545:
    raise ValueError("unexpected held path inventory")

def touched(path,paths):
    """🔗 Test exact, ancestor and descendant relationships."""
    return any(path==other or path.startswith(other+"/") or other.startswith(path+"/") for other in paths)

def oid(contents):
    """📚 Return the Git blob name for these exact bytes."""
    return hashlib.sha1(f"blob {len(contents)}\0".encode()+contents).hexdigest()

rows=[]
for name,edited,old_sha,_ in rendered["rendered"]:
    path=Path(name)
    live=path.read_bytes()
    if old_sha!=hashlib.sha256(live).hexdigest():
        raise ValueError("live patch preimage moved")
    mode="100755" if path.stat().st_mode&0o100 else "100644"
    archive=resolved[os.fsencode(name)]
    before=(mode,oid(live))
    after=(mode,oid(edited))
    row={"path":name,"archive":archive,"preimage":before,"candidate":after,"heldQueue":touched(normalize(name),queue),
         "excluded":touched(normalize(name),exclusions),"stagedIndexVariant":staged[name]["staged"] if name in staged else None}
    row["archiveStatus"]="same_preimage" if archive==before else "same_candidate" if archive==after else "archived_path_absent" if archive==scope["absent"] else "different"
    rows.append(row)
pinned(scope["hold"],source["INDEX_SHA"])
summary=dict(Counter(row["archiveStatus"] for row in rows))
summary.update(heldQueue=sum(row["heldQueue"] for row in rows),heldAndExcluded=sum(row["heldQueue"] and row["excluded"] for row in rows),
               stagedVariant=sum(row["stagedIndexVariant"] is not None for row in rows))
out=generated/"native-overlay-archive-projection-1310.json"
with out.open("x") as f:
    json.dump({"summary":summary,"paths":rows},f,ensure_ascii=False)
print({**summary,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
