"""🧷 Compare proposed publication-hold source touch points with the observed peer tree."""

import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys

root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
modules = (
    "🟦️.ts",
    "🧱️engine-base/🦀️.rs",
    "⚙️engine/🦀️.rs",
    "🔄️engine-refresh/🛬️follow/🦀️.rs",
    "🔄️engine-refresh/📮️publish/🦀️.rs",
    "🔄️engine-refresh/🏛️reassert/🦀️.rs",
    "🔄️engine-refresh/🌿️stage/🦀️.rs",
    "🏃️daemon/🦀️.rs",
)

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("peer_receipt", Path(__file__).with_name("peer-42-compare.py"))
peer_receipt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(peer_receipt)


def local_receipt(path):
    """📚 Hash the exact source bytes from a stable read."""
    before = path.stat()
    data = path.read_bytes()
    after = path.stat()
    fields = ("st_dev", "st_ino", "st_size", "st_mtime_ns", "st_ctime_ns")
    if any(getattr(before, field) != getattr(after, field) for field in fields):
        raise ValueError(f"{path}: local observation changed")
    return hashlib.sha256(data).hexdigest()


def peer_rows(paths):
    """🔗 Ask the allowlisted peer mesh for exact paths, without retaining its bytes."""
    request = json.dumps({"paths": paths}, ensure_ascii=False)
    run = subprocess.run(
        ["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=" + request, "--json"],
        capture_output=True, text=True, timeout=30, check=True,
    )
    answer = next(json.loads(line) for line in run.stdout.splitlines() if line.startswith("{"))
    if not answer["ok"]:
        raise ValueError("peer read refused")
    rows = {row["path"]: row for row in answer["result"]["rows"]}
    if set(rows) - set(paths):
        raise ValueError("peer returned an unrequested path")
    return rows


def main(arguments):
    """🧭 Report scope-limited digests and leave every source file in place."""
    if arguments not in ([], ["--local"]):
        raise ValueError("use --local to omit peer reads")
    paths = [(root / module).as_posix() for module in modules]
    for offset in range(0, len(paths), 4):
        batch = paths[offset:offset + 4]
        rows = {} if arguments else peer_rows(batch)
        for path in batch:
            local = local_receipt(Path(path))
            peer = peer_receipt.checked(rows[path]) if path in rows and "base64" in rows[path] else None
            print(json.dumps({"path": path, "local": local, "peer": peer, "equal": None if peer is None else local == peer}, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
