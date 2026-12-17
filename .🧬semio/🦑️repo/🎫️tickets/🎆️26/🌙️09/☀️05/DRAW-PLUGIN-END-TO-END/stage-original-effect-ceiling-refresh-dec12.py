"""🎟️ Reapply the tested Work ceiling law to both captured context variants."""
import difflib
import hashlib
import json
from pathlib import Path
import zipfile

ticket=Path(__file__).parent
capture=ticket/"🗑️generated/draw-close-fresh-peer-dec12.zip"
with zipfile.ZipFile(capture) as archive:
    manifest=json.loads(archive.read("manifest.json"))
    path=next(p for p in manifest["live"] if "/⏱️context/" in p)
    local_order=sorted(manifest["live"])
    local=archive.read(f"live/{local_order.index(path)}")
    peer=archive.read("peer/0c43d6abff70dbaebeb0c0d8abb173eaee1204d011311213fdf5dee6478e43f0")
assert hashlib.sha256(local).hexdigest()==manifest["live"][path]=="8b849f2445eb0578772705e0d68746fc33ba870f081222884e41348b92d6d5bf"
assert hashlib.sha256(peer).hexdigest()=="0c43d6abff70dbaebeb0c0d8abb173eaee1204d011311213fdf5dee6478e43f0"
old="let fuel=self.fuel_remaining;let maximum=fuel;let retirement=self.original_retirement;"
new="let fuel=self.fuel_remaining();let maximum=fuel;let retirement=self.original_retirement;"
for label, raw in (("captured-peer", peer), ("captured-local", local)):
    baseline=raw.decode()
    assert baseline.count(old)==1
    candidate=baseline.replace(old,new,1)
    delta=difflib.unified_diff(baseline.splitlines(keepends=True),candidate.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}")
    with (ticket/f"original-effect-ceiling-{label}-dec12.DRAFT.patch").open("x") as stream:
        stream.writelines(delta)
    print(label, hashlib.sha256(candidate.encode()).hexdigest())
