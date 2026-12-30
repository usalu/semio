"""🧩️ Recover scoped browser owners when both callers match and the second peer has no conflicting bytes."""
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import importlib.util
import json
import os
from pathlib import Path

root = Path.cwd().resolve()
ticket = Path(__file__).parent
spec = importlib.util.spec_from_file_location("peer_split", ticket / "recover-peer-split.py")
peer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(peer)
log = (ticket / "🗑️generated/live-source-preflight-after-fleet-split.log").read_text(encoding="utf-8")
report = next(json.loads(line) for line in log.splitlines() if line.startswith('{"checked"') and '"problems"' in line)
terms = ["🖍️draw/", "🖱️ui/🧱️elements/🌳️Tree", "🖱️ui/🧱️elements/🧭️PanelTabBar",
         "🖱️ui/🧱️elements/🪟️Window", "🧬️contract/🧹️row-action", "♾️infinite/🌍️world"]
targets = {}
for item in report["problems"]:
    if any(term in item["file"] or term in item["specifier"] for term in terms):
        target = os.path.normpath(str(Path(item["file"]).parent / item["specifier"]))
        targets.setdefault(target, item["file"])

names = list(dict.fromkeys([item for pair in targets.items() for item in pair]))
with ThreadPoolExecutor(max_workers=2) as pool:
    receipts = list(pool.map(lambda origin: peer.rows_for(origin, names), ["g1-m10", "g1-m16"]))

def verify(pair):
    """🔎️ Require matching caller digests and nonconflicting target receipts."""
    target, caller = pair
    peer.safe_path(root, target)
    peer.safe_path(root, caller)
    first, second = receipts
    expected_caller = hashlib.sha256(Path(caller).read_bytes()).hexdigest()
    if any(rows[caller].get("sha256") != expected_caller for rows in (first, second)):
        raise ValueError(f"Caller differs: {caller}")
    expected = first[target].get("sha256")
    other = second[target].get("sha256")
    if expected is None or (other is not None and other != expected) or (other is None and second[target].get("error") != "missing"):
        raise ValueError(f"Source missing or conflicting: {target}")
    data = base64.b64decode(first[target]["base64"], validate=True)
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"Source digest mismatch: {target}")
    path = Path(target)
    if path.exists() and path.read_bytes() != data:
        raise ValueError(f"Destination differs: {target}")
    return path, expected, data

verified = list(map(verify, targets.items()))
for path, digest, data in verified:
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("xb") as file:
            file.write(data)
    except FileExistsError:
        if path.read_bytes() != data:
            raise
    print(f"{digest}  {path}")
