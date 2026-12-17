from pathlib import Path
from hashlib import sha256
from io import BytesIO
import argparse
import json
import os
import tarfile
import tempfile

options = argparse.ArgumentParser()
options.add_argument("--apply", action="store_true")
args = options.parse_args()
root = Path.cwd()
reg = [(Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts'), '0f0847b7a815bb5b5ca11442cb9ae9cd80f8ec18e3ba991d3eaf8a2792208896', '7358ec2bd23f284725db93c399033028821af84d3a14bff4b1deeebc45d365c1'), (Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🧪️tests/🐍️.py'), 'f5b1ba4973f6fdc0930dd1780321f10567c8077893b488d4d7b8f3aad0bf3848', 'cf41d9ed7fc58ea74878a5c8709a720f68d94c17131dc8d64c80eb196ac2e15c'), (Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🧪️tests/🔣️.json'), '6ce7bdf799fe456fa9745355000aa5c01b63559a649da54a16a5984d59e7afe1', 'ab34d7aefe903ca6783505d1772a47812973891c3515e50132fd02774d1dcccb'), (Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🧪️tests/🟦️.ts'), 'fe85c5ed509646e4ec74a0f586349f7c0a8e47c018760ec66df294bed7bdf9a0', 'ede3d1dc325a13e4b0e0413a8f11c525fb2fcd1751af4a33925d469568223715'), (Path('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🧬️schema/🔣️.json'), '613a6af4d03298b4b3de5ee94d3f7c3279a197149b4e54e59d21602621119941', 'b2ad6e656bebf3766a1a809c31c1e7bf52e95a19762bfdc2f6da73d19319803f'), (Path('🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts'), 'e78badf39870a855ab23ded9a974a245d6336f143429fd769dcdf345edca6ef0', '4c7a151f7281e9273e52f9587ff9a90cdf23d40c19e0a4223161f2c2577993b1')]
reg = [(root / target, preimage, digest) for target, preimage, digest in reg]
store = Path("/Volumes/semio-store/v1")
coordinator = store / "origins/g1-server"
head_path = coordinator / "head.json"
captured = head_path.read_bytes()
head = json.loads(captured)
wanted = {str(r[0].relative_to(root)):r[2] for r in reg}
seen = {}
def ingest(body):
    for line in body.splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        if isinstance(row, dict) and row.get("path") in wanted:
            name = row["path"]
            if name not in seen or seen[name]["hlc"] < row["hlc"]:
                seen[name] = row

def read_segment(number, start=0, stop=None):
    path = coordinator / "segments" / f"{number:012d}.jsonl"
    with path.open("rb") as stream:
        stream.seek(start)
        body = stream.read() if stop is None else stream.read(stop-start)
    assert stop is None or len(body)==stop-start
    assert not body or body.endswith(b"\n")
    ingest(body)

for number in range(head["segment"]-10, head["segment"]+1):
    read_segment(number, stop=head["bytes"] if number==head["segment"] else None)

def refresh_head(captured, head):
    for _ in range(8):
        current = head_path.read_bytes()
        if current == captured:
            return captured,head
        newest = json.loads(current)
        assert newest["segment"]>=head["segment"]
        for number in range(head["segment"],newest["segment"]+1):
            start=head["bytes"] if number==head["segment"] else 0
            stop=newest["bytes"] if number==newest["segment"] else None
            assert stop is None or stop>=start
            read_segment(number,start,stop)
        captured,head=current,newest
    raise RuntimeError("Coordinator head advanced on every journal-tail check")

captured,head=refresh_head(captured,head)
def verify_selected_events():
    assert set(seen)==set(wanted)
    assert all(row["operation"]=="put" and row["sha256"]==wanted[name] for name,row in seen.items())
verify_selected_events()
data = []
for target, preimage, digest in reg:
    assert target.resolve() == target
    assert len(str(target).encode("utf-16-le")) // 2 <= 256
    current = target.read_bytes()
    assert sha256(current).hexdigest() in (preimage,digest), f"New live bytes at {target}"
    peer = (store / "blobs" / digest[:2] / digest).read_bytes()
    assert sha256(peer).hexdigest() == digest
    data.append((target,current,peer))
    print("Validated", target.relative_to(root), digest)
if args.apply:
    archive = Path.home() / ".local/share/semio/source-recovery/native-image-growth-peer-cohort-2026-12-12-2336.tgz"
    with archive.open("xb") as stream:
        os.fchmod(stream.fileno(),0o600)
        with tarfile.open(fileobj=stream,mode="w:gz") as t:
            for target,current,peer in data:
                for kind,body in (("live",current),("peer",peer)):
                    entry=tarfile.TarInfo(kind+"/"+str(target.relative_to(root)))
                    entry.size=len(body)
                    entry.mode=0o600
                    t.addfile(entry,BytesIO(body))
    with tarfile.open(archive,mode="r:gz") as t:
        for target,current,peer in data:
            for kind,body in (("live",current),("peer",peer)):
                assert t.extractfile(kind+"/"+str(target.relative_to(root))).read()==body
    print("Verified custody",archive.name,sha256(archive.read_bytes()).hexdigest())
    captured,head=refresh_head(captured,head)
    verify_selected_events()
    scratch=Path(__file__).resolve().parent/"🗑️generated"
    scratch.mkdir(exist_ok=True)
    for target,current,peer in data:
        if current == peer:
            continue
        with tempfile.NamedTemporaryFile(dir=scratch,delete=False) as stream:
            stream.write(peer)
            temp=Path(stream.name)
        try:
            temp.chmod(target.stat().st_mode & 0o777)
            assert target.read_bytes()==current
            os.replace(temp,target)
        finally:
            temp.unlink(missing_ok=True)
    assert all(target.read_bytes()==peer for target,_,peer in data)
    print("Peer cohort reconciled byte-for-byte")
