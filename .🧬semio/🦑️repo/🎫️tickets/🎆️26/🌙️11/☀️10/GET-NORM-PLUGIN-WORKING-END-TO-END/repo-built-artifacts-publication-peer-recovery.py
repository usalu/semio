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
reg = [(Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts'), '30358d7896c11942b1d9ba8d4426df10b88d349bcc32a04543c36548652d0774', 'c6a96393bdceb722c89271d788a3804e77d5b2d1b274f1f949bde81ff8f9fc65'), (Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🧪️tests/🟦️.ts'), 'c80305ba9d04e96558cdecd6cae28e1b43f8a075c6eb68ea6fea255bb134d8e3', '5d6db4b7fefbf05f76dbfadd2a9f23f5d3d05b43adf8c56b5732a1b291271683')]
reg = [(root / target, preimage, digest) for target, preimage, digest in reg]
store = Path("/Volumes/semio-store/v1")
coordinator = store / "origins/g1-m03"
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
    if number == head["segment"] or (coordinator / "segments" / f"{number:012d}.jsonl").is_file():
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
    archive = Path.home() / ".local/share/semio/source-recovery/repo-built-artifacts-publication-peer-2026-12-13-0040.tgz"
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
    print("Built artifact publication provider and tests reconciled byte-for-byte")
