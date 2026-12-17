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
reg = [(Path('🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧬️schema/🟦️projection/🧬️schema/🔣️.json'), '8c678e7fbfd0f4a41bf476ca197b56eac29ec2419e7f87a8cb9846d8900e0b68', 'd2e1fb9e6e3e69007634a28459776d42d13ba32bc336fbcbd17f9f209ad4d351'), (Path('🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧪️tests/🧫️fixtures/🧾️typed/🔣️.json'), 'ca5ad20d144ef889799b735309012659529ebf1657748025c3e8861b98e90b82', '2d2f18712e32e51c44afdb9ea5e3dcaf0c93f44ad2c879ce290eac4f464f5460')]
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

for number in range(head["segment"]-14, head["segment"]+1):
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
    archive = Path.home() / ".local/share/semio/source-recovery/repo-input-presentation-projection-peer-2026-12-13-0035.tgz"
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
    print("Input presentation projection and neutral corpus reconciled byte-for-byte")
