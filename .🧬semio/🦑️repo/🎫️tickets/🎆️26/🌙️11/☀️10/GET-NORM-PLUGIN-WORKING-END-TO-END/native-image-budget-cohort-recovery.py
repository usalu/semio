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
process = root / "🧰️framework/🔨️modules/🏃️process"
suffix = Path("📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard")
source = process / suffix
facade = process / "📦️packages/🟦️typescript" / suffix
case = source / "🧪️tests/📏️volume"
schema = source / "🧬️schema/🔣️.json"
reg = [
    (source / "🟦️.ts", "ef598ccf767e143083f323556b07f5c34c0da6f5a825a778883f04c356461cf2", "08145a94d83be964677062f86104d81ecb81cc75f204e8e70c3b90448361edf1"),
    (facade / "🟦️.ts", "a4e9923cc5a19d72f2a586b0f77eae9b7591e35c0d4305a6a6b4d809377a75a3", "bfd519717155152dece2bd8a8ffd37f2802688753e277dc6277758396fc30a44"),
    (case / "🔣️.json", "37b697c625ddf3d5824718d6030560415f996be286eb9e11568ec96787e8adb1", "6c64bdb7cec947b67192a4647914f4bb07a3b15e163b3af64d894a933dea5ae7"),
    (case / "🟦️.ts", "96358a860f7a5ffc1c951e1fb5cb4656e5c0ac3393ba57037309c838e6254cac", "107ee0c3028c9108b4ad44f95e13c816a6e0142866dc9da1f6b4008728e1ce6b"),
]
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
assert sha256(schema.read_bytes()).hexdigest() == "79038cc60b3d87d9a55d20c7d043f45576d465b0656a6fc7afab9d2f4e9eba3b"
policy = json.loads(schema.read_bytes())["definitions"]["Protocol"]["const"]["volume"]
assert policy["swapReserve"] == {"ramMultipleBasisPoints": 20000, "maximumBytes": 64 * 2**30}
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
    archive = Path.home() / ".local/share/semio/source-recovery/native-image-budget-peer-cohort-2026-12-12-2321.tgz"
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
