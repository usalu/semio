"""🔬 Compare peer policies to the executable observed in the installed reader."""

import base64
import concurrent.futures
import json
from pathlib import Path
import runpy
import subprocess

HERE = Path(__file__).parent
OBSERVED = Path.home() / ".local/share/semio/repo/g/aecb80d797ec04c1a12b6fe30a1f6a39ba5ee54fc820090d7bc3dd3caa009a7b/repo"
OBSERVED_SHA256 = "1a3ad2ef30effd5d4d728a0f5fd1a7a09bb99c0cad89cc725ff04c8a1cae60b6"
PAIR = runpy.run_path(str(HERE / "fleet-cli-policy-pair.py"))


def read(origin, paths):
    """🔗 Read only the two authored policy paths, with no external file copies."""
    request = json.dumps({"paths": paths}, ensure_ascii=False)
    result = subprocess.run(
        ["repo", "fleet", "mesh", "call", origin, "read", "--input=-", "--json", "--language=en"],
        input=request, capture_output=True, text=True, timeout=24, check=True,
    )
    response = next(json.loads(line) for line in result.stdout.splitlines() if line.startswith("{"))
    rows = response["result"]["rows"]
    if not response["ok"] or len(rows) != len(paths) or {row["path"] for row in rows} != set(paths):
        raise ValueError(f"{origin}: unexpected reply scope")
    decoded = {row["path"]: base64.b64decode(row["base64"], validate=True) for row in rows}
    if any(not 20 < len(content) < 384 * 1024 for content in decoded.values()):
        raise ValueError(f"{origin}: policy outside the evidence bound")
    return decoded


def main():
    """🧩 Establish exact policy bytes when present, and leave absent matches open."""
    paths = {name: str(path) for name, path in PAIR["POLICIES"].items()}
    peers = ("g1-server", "g1-m01")
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        rows = list(pool.map(lambda origin: read(origin, list(paths.values())), peers))
    if rows[0] != rows[1]:
        raise ValueError("peer policies disagree")
    policies = {name: rows[0][path] for name, path in paths.items()}
    roster = json.loads(policies["roster"]).get("policy", {}).get("roster", {})
    worker_read = json.loads(policies["workerRead"]).get("definitions", {}).get("WorkerReadPolicy", {}).get("const", {})
    receipt = PAIR["inspect"](OBSERVED, policies)
    if receipt.get("sha256") != OBSERVED_SHA256:
        raise ValueError("installed executable has changed")
    import hashlib
    print(json.dumps({"peers": peers, "binary": receipt,
                      "peerPolicySha256": {name: hashlib.sha256(data).hexdigest() for name, data in policies.items()},
                      "peerRosterDeadline": roster.get("deadlineMilliseconds"),
                      "peerWorkerReadKeys": sorted(worker_read)}))


if __name__ == "__main__":
    main()
