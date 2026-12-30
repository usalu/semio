"""🔗 Look for the two exact historical edit variants in scoped peer reads."""

import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess

HERE = Path(__file__).parent
REF = runpy.run_path(str(HERE / "held-edit-last-custody.py"))
SCHEMA = REF["SCHEMA"]
EXPECTED = {"Cargo.lock": "c4dca7a97b4ab7192bef4949c6baaff5fd340c910dd2e5cb8384e97e87ae0dc2",
            SCHEMA: "2f5767543955755732579a01ca4f0caf9722419cd03fb35613f5ec1fad6f1bf4"}
PEERS = ("g1-server", "g1-m01", "g1-m04")


def read(peer):
    """📥 Fetch only named paths, verifying the shared gate's exact byte and digest claims."""
    request = json.dumps({"paths": list(EXPECTED)}, ensure_ascii=False)
    try:
        job = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=-", "--json", "--language=en"],
                             input=request, capture_output=True, text=True, timeout=24, check=True)
        record = next(json.loads(line) for line in job.stdout.splitlines() if line.startswith("{"))
        if not record["ok"] or not isinstance(record["result"]["rows"], list):
            raise ValueError("the gate did not return scoped rows")
    except (OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError) as error:
        return peer, {"error": type(error).__name__}, {}
    rows = {}
    matches = {}
    for row in record["result"]["rows"]:
        name = row["path"]
        if name not in EXPECTED or name in rows:
            raise ValueError("unexpected returned path scope")
        if "base64" not in row:
            rows[name] = {"available": False}
            continue
        data = base64.b64decode(row["base64"], validate=True)
        digest = hashlib.sha256(data).hexdigest()
        if len(data) != row["bytes"] or len(data) > 1024**2 or digest != row["sha256"]:
            raise ValueError("the gate's SHA-256 or byte count is inconsistent")
        rows[name] = {"available": True, "sha256": digest, "bytes": len(data), "exactHistorical": digest == EXPECTED[name]}
        if digest == EXPECTED[name]:
            matches[digest] = data
    return peer, rows, matches


def main():
    """🧾 Save any exact match privately and report observation scope separately."""
    with ThreadPoolExecutor(len(PEERS)) as pool:
        observed = list(pool.map(read, PEERS))
    candidates = {}
    diagnostics = {}
    for peer, rows, recovered in observed:
        diagnostics[peer] = rows
        for digest, data in recovered.items():
            candidates.setdefault(digest, (peer, data))
    saved = []
    if candidates:
        os.umask(0o077)
        folder = REF["RECOVERY"] / "g1-m12-20261227-held-ledger-peer-0632"
        folder.mkdir(mode=0o700)
        for digest, (peer, data) in candidates.items():
            REF["PREFIX"]["archive"](data, digest, folder)
            saved.append({"digest": digest, "peer": peer, "bytes": len(data)})
        REF["PREFIX"]["CAS"]["sync_directory"](folder)
        REF["PREFIX"]["CAS"]["sync_directory"](REF["RECOVERY"])
    output = {"observations": diagnostics, "saved": saved}
    with (HERE / "🗑️generated" / "held-edit-last-peer-0632.json").open("x", encoding="utf-8") as file:
        json.dump(output, file, ensure_ascii=False, indent=1)
    print(json.dumps({"peers": len(diagnostics), "identifiedBytes": sum(
        1 for rows in diagnostics.values() for row in rows.values() if isinstance(row, dict) and row.get("available")),
        "exactSaved": len(saved)}))


if __name__ == "__main__":
    main()
