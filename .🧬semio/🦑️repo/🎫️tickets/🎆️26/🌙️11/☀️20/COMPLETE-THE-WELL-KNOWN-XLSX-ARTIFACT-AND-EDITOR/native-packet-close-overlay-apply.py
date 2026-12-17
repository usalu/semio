from pathlib import Path
import hashlib
import json
import os

root = Path(__file__).parent / "🗑️generated"
stage = root / "ingress-payload-close"
leaf = root / "packet-close-quote"
assembly = root / "packet-close-overlay"
assembly.mkdir(exist_ok=True)
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
product = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
native = product / "📋️native"
packet = product / "📋️packet"

def data(name):
    return json.loads((stage / (name + ".json")).read_text())

def digest(value):
    return hashlib.sha256(value).hexdigest()

def live_digest(path):
    return digest(path.read_bytes()) if path.is_file() else None

plan = []
def add(destination, candidate, before, after):
    plan.append((destination, candidate, before, after))

for row in json.loads((leaf / "manifest.json").read_text()):
    add(Path(row["source"]).relative_to(overlay), leaf / row["name"], row["preimage_sha256"], row["candidate_sha256"])
for row in data("packet-leaves"):
    add(native / row["file"], stage / row["file"], row["preimage"], row["candidate"])
for row in data("packet-parents"):
    name = row["file"]
    if name == "borrowed-packet.rs":
        candidate = next(row for row in data("coordinator") if row["file"] == "borrowed-packet-coordinator.rs")
        assert candidate["preimage"] == row["candidate"]
        add(native / "🦀️.rs", stage / candidate["file"], row["preimage"], candidate["candidate"])
    elif name == "action-packet.rs":
        add(native / "action_packet.rs", stage / name, row["preimage"], row["candidate"])
    else:
        add(packet / name, stage / name, row["preimage"], row["candidate"])
for row in data("coordinator"):
    if row["file"] not in ["borrowed-packet-coordinator.rs", "coordinator-close.rs"]:
        add(packet / row["file"], stage / row["file"], row["preimage"], row["candidate"])
joined = data("coordinator-close-complete")
add(product / joined["path"], stage / "coordinator-close-complete.rs", joined["preimage"], joined["candidate"])
smoke = data("packet-close-smoke")
add(native / smoke["path"], stage / "packet-close-smoke.rs", smoke["preimage"], smoke["candidate"])
producer = data("producer")
add(product / producer["path"], stage / "close_producer.rs", producer["candidate"], producer["candidate"])

verified = []
assert len({path for path,_,_,_ in plan}) == len(plan)
for relative, candidate, before_digest, after_digest in plan:
    dest = overlay / relative
    assert len(str(dest).encode("utf-16-le")) // 2 <= 256
    assert dest.is_file() and not dest.is_symlink() and dest.stat().st_nlink == 1
    assert not relative.exists() or not dest.samefile(relative)
    before, after = dest.read_bytes(), candidate.read_bytes()
    assert (digest(before), digest(after)) == (before_digest, after_digest), (dest, digest(before), digest(after))
    verified.append((relative, dest, before, after, live_digest(relative)))

written = []
for index, (relative, dest, before, after, live) in enumerate(verified):
    assert dest.read_bytes() == before and live_digest(relative) == live
    if before != after:
        with (assembly / f"{index:02}.preimage").open("xb") as file:
            file.write(before)
        staged = dest.with_name(".close-stage")
        with staged.open("xb") as file:
            file.write(after)
        assert dest.read_bytes() == before
        os.replace(staged, dest)
    assert dest.read_bytes() == after and live_digest(relative) == live
    written.append({"path": str(relative), "preimage": digest(before), "candidate": digest(after), "live": live})
(assembly / "applied.json").write_text(json.dumps(written, ensure_ascii=False, indent=2) + "\n")
print(f"Verified {len(written)} overlay files and their shared replica states")
