from pathlib import Path
import hashlib,io,json,os,stat,sys,tarfile,tempfile,tomllib
root=Path.cwd()
archive=Path.home()/".local/share/semio/source-recovery/en1993-peer-manifest-pairs-2026-12-12.tgz"
def sha(data):
    return hashlib.sha256(data).hexdigest()
if sha(archive.read_bytes()) != "ff7ca99931b5384ee00bcb23f8ad92e70625650e2bb6c0ed1a301eece7f60cf0":
    raise ValueError("The verified peer custody archive has changed")
base_root=root/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993"
with tarfile.open(archive,mode="r:gz") as opened:
    manifest=json.load(opened.extractfile("manifest.json"))
    entries=manifest["entries"]
    if manifest["origin"] != "g1-server" or len(entries)!=8 or len({entry["path"] for entry in entries})!=8:
        raise ValueError("Unexpected peer manifest scope")
    operations=[]
    for row in entries:
        target=root/row["path"]
        if not target.is_relative_to(base_root) or target.resolve() != target or target.name != "Cargo.toml":
            raise ValueError("Unexpected target "+row["path"])
        base=opened.extractfile(row["name"]+"/base.toml").read()
        peer=opened.extractfile(row["name"]+"/peer.toml").read()
        if sha(base)!=row["base"] or sha(peer)!=row["peer"]:
            raise ValueError("Custody entry changed "+row["name"])
        before=tomllib.loads(base.decode())
        after=tomllib.loads(peer.decode())
        if before.pop("dev-dependencies",None) is None or after.pop("dev-dependencies",None) is None or before!=after:
            raise ValueError("Non-test dependency changes "+row["name"])
        live=target.read_bytes()
        if live not in (base,peer):
            raise ValueError("Live manifest has a new preimage "+row["name"])
        operations.append((target,live,peer))
origin=Path("/Volumes/semio-store/v1/origins/g1-server")
head_file=origin/"head.json"
captured_head=head_file.read_bytes()
head=json.loads(captured_head)
first_segment=int(Path(manifest["segment"]).stem)
if head["segment"]<first_segment:
    raise ValueError("The coordinator head predates the custody archive")
wanted={row["path"]:row for row in entries}
latest={}
for segment in range(first_segment,head["segment"]+1):
    path=origin/"segments"/f"{segment:012d}.jsonl"
    content=path.read_bytes()
    if segment==head["segment"]:
        if len(content)<head["bytes"]:
            raise ValueError("The coordinator head points beyond its visible segment")
        content=content[:head["bytes"]]
    for line in content.splitlines():
        event=json.loads(line)
        if event.get("path") in wanted:
            latest[event["path"]]=event
for path,row in wanted.items():
    event=latest.get(path)
    if event is None or event["operation"]!="put" or event["sha256"]!=row["peer"] or event["hlc"]!=row["hlc"]:
        raise ValueError("The coordinator's latest manifest event has changed: "+path)
if head_file.read_bytes()!=captured_head:
    raise ValueError("The coordinator head advanced during manifest verification")
print("Verified coordinator head",head["segment"],head["hlc"])
scratch=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"/"🗑️generated"
if "--apply" in sys.argv:
    scratch.mkdir(exist_ok=True)
    for target,live,peer in operations:
        if live==peer:
            continue
        fd,tmp=tempfile.mkstemp(dir=scratch)
        try:
            with os.fdopen(fd,"wb") as file:
                file.write(peer)
            os.chmod(tmp,stat.S_IMODE(target.stat().st_mode))
            if head_file.read_bytes()!=captured_head:
                raise ValueError("The coordinator head advanced before publication")
            if target.read_bytes()!=live:
                raise ValueError("Live manifest changed before publish "+str(target))
            os.replace(tmp,target)
        finally:
            if os.path.exists(tmp):
                os.unlink(tmp)
    for target,_,peer in operations:
        if target.read_bytes()!=peer:
            raise ValueError("Live convergence verify failed "+str(target))
for target,live,peer in operations:
    print("peer" if target.read_bytes()==peer else "base", target.relative_to(root))
