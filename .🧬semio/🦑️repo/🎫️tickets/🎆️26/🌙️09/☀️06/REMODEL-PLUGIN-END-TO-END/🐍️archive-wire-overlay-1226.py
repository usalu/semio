"""🧩 Prepare the reviewed archive wire changes against the pinned release; pass --apply to write."""
from pathlib import Path
import hashlib
import sys

live, pin = map(Path, sys.argv[1:3])
apply = sys.argv[3:] == ["--apply"]
if sys.argv[3:] not in ([], ["--apply"]):
    raise SystemExit("usage: script LIVE PIN [--apply]")
modules = Path("🧰️framework/🔨️modules")
channel = modules / "🧾️app-channel"
facet = Path("🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts")
leaf = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts")
entries = {
    modules / "🪢️wire-contracts/🟦️.ts": ("68240119edf1aafab7dc9660c83a29b843d4a376f92cdc07ad263e5c5f8338b7", "22ef6a4107ef4b582d6a56c25519e1e28a8dd52b4474c4bdd602638651fd8188"),
    channel / "🎛️command-codec/🟦️.ts": ("d773fa2b0958de7d6ee783bf069a25fcff1a6e551107cfb32db134e6d289d1b4", "48d9a41279ca0be61239fec2ed9ed54e4709a374d0515629595f501cb5beb924"),
    channel / "🎞️frame-codec/🟦️.ts": ("602e3fe54c6e4d74f99299dafa8395cba7b7241990315954b4ec23f8a31a5d57", "334ddc0d8683345285c2857185c56a575ec98f83a543c709106a43b6e49e2be1"),
    channel / "🗃️archive-load-host/🟦️.ts": ("7a7a5a9652ca2f146938c809bd7ee4d4b061ba0a1648418593e08dba7b067b32", "d2663e7763ef98bc952ae94396db1ecb0c57c0f2ac917e9aa1067f345fec511e"),
    facet: ("119d20a6df8d33b4e163a8762c056d45b14740618566f81bb71c07518a0ccb62", "c5f919d79ce68aa3476a07e431a4ec8a907c8eeffb17d1de3d8a28166599a52d"),
}
digest = lambda data: hashlib.sha256(data).hexdigest()
changes = {}
for path, (baseline, reviewed) in entries.items():
    data = (live / path).read_bytes()
    if digest(data) != reviewed:
        raise ValueError(f"live source changed: {path}")
    old = (pin / path).read_bytes()
    if digest(old) not in (baseline, reviewed):
        raise ValueError(f"pinned source changed: {path}")
    changes[path] = data

for path, baseline, result, start, end in (
    (channel / "🧳️archive-transfer/🟦️.ts", "59e877e6962adab16f8aa3ac4a3bc736389f0a624d548163796291185927fed2", "46a3a528ff3d01be9e3aedaf3be84def650946ed25ea7302b1fd1af016881a59", "  /** 🎟️ Settles an already admitted replacement", "  /** 🔀️ Merges a read-back"),
    (channel / "🟦️.ts", "dbeab780c3831f421cc2d9c4892908deb01459b88386153cbeb843c279cc23ce", "33281df9cc4fed2a88b78fb2a1d06a2d0a5c9b5bb211c4d8a97fc62db43565a1", "  /** 🎟️ Settles an already admitted archive replacement", "  /** 🔀️ Merges a read-back archive"),
):
    source = (live / path).read_text()
    addition = source[source.index(start):source.index(end)]
    old = (pin / path).read_bytes()
    text = old.decode()
    if addition not in text:
        if digest(old) != baseline or text.count(end) != 1:
            raise ValueError(f"pinned source changed: {path}")
        text = text.replace(end, addition + end)
    if digest(text.encode()) != result:
        raise ValueError(f"overlay result changed: {path}")
    changes[path] = text.encode()

data = (live / leaf).read_bytes()
if digest(data) != "3b47edd0f6c9b809e95a302d392fe7d5cf77ea3311004a833bf25f4997aecc10":
    raise ValueError(f"live leaf changed: {leaf}")
target = pin / leaf
if target.exists() and target.read_bytes() != data:
    raise ValueError(f"pinned leaf differs: {leaf}")
changes[leaf] = data
for path, data in changes.items():
    target = pin / path
    if not target.exists() or target.read_bytes() != data:
        print(("apply " if apply else "would apply ") + str(path))
        if apply:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
