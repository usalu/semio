"""🧩️ Recover explicit files when both peers match the live caller and neither conflicts."""
import argparse
import base64
import hashlib
import importlib.util
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("--caller", required=True)
parser.add_argument("--source-caller")
parser.add_argument("paths", nargs="+")
args = parser.parse_args()
root = Path.cwd().resolve()
spec = importlib.util.spec_from_file_location("peer_split", Path(__file__).parent / "recover-peer-split.py")
peer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(peer)
for name in [args.caller, *([args.source_caller] if args.source_caller else []), *args.paths]:
    peer.safe_path(root, name)
names = [args.caller, *([args.source_caller] if args.source_caller else []), *args.paths]
first, second = [peer.rows_for(origin, names) for origin in ("g1-m10", "g1-m16")]
caller_hash = hashlib.sha256(Path(args.caller).read_bytes()).hexdigest()
if any(row[args.caller].get("sha256") != caller_hash for row in (first, second)):
    raise ValueError("Caller differs")
if args.source_caller:
    source_hash = hashlib.sha256(Path(args.source_caller).read_bytes()).hexdigest()
    if first[args.source_caller].get("sha256") != source_hash or (second[args.source_caller].get("sha256") != source_hash and second[args.source_caller].get("error") != "missing"):
        raise ValueError("Source caller differs")
verified = []
for name in args.paths:
    digest = first[name].get("sha256")
    other = second[name].get("sha256")
    if digest is None or (other is not None and other != digest) or (other is None and second[name].get("error") != "missing"):
        raise ValueError(f"Peer bytes conflict: {name}")
    data = base64.b64decode(first[name]["base64"], validate=True)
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
