"""🧩️ Recover two transitive Draw dependencies from their verified caller generation."""
import base64
import hashlib
import importlib.util
from pathlib import Path

root = Path.cwd().resolve()
ticket = Path(__file__).parent
spec = importlib.util.spec_from_file_location("peer_split", ticket / "recover-peer-split.py")
peer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(peer)
caller = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🟦️.ts"
targets = ["🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts",
           "🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts"]
names = [caller, *targets]
rows = [peer.rows_for(origin, names) for origin in ("g1-m10", "g1-m16", "g1-m11", "g1-m22")]
for name in names:
    peer.safe_path(root, name)
expected = hashlib.sha256(Path(caller).read_bytes()).hexdigest()
if rows[0][caller].get("sha256") != expected or any(row[caller].get("sha256") not in (None, expected) for row in rows[1:]):
    raise ValueError("Caller differs")
verified = []
for name in targets:
    digest = rows[0][name].get("sha256")
    if digest is None or any(row[name].get("sha256") not in (None, digest) or (row[name].get("sha256") is None and row[name].get("error") != "missing") for row in rows[1:]):
        raise ValueError(f"Peer bytes conflict: {name}")
    data = base64.b64decode(rows[0][name]["base64"], validate=True)
    if hashlib.sha256(data).hexdigest() != digest or (Path(name).exists() and Path(name).read_bytes() != data):
        raise ValueError(f"Bytes differ: {name}")
    verified.append((Path(name), digest, data))
for path, digest, data in verified:
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("xb") as file:
            file.write(data)
    except FileExistsError:
        if path.read_bytes() != data:
            raise
    print(f"{digest}  {path}")
