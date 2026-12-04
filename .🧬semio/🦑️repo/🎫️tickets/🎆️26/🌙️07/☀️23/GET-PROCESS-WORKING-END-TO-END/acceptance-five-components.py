"""🧩 Coordinate source-bound proofs and publication identities for all Process components."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"


def components():
    rows = json.loads((TICKET / "process-acceptance-components.json").read_text())
    ids = [row["pluginId"] for row in rows]
    if len(ids) != 5 or len(set(ids)) != 5 or ids[:2] != ["process", "process-extension-robotic"]:
        raise ValueError("Invalid Process component inventory")
    return rows


def main():
    mode, tag = sys.argv[1:]
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,40}", tag):
        raise ValueError("Invalid source tag")
    rows = components()
    if mode == "list":
        print("\n".join(row["pluginId"] for row in rows))
        return
    receipt = GENERATED / f"acceptance-source-{tag}.json"
    snapshot = Path(json.loads(receipt.read_text())["snapshotRoot"])
    if mode == "proof":
        target = GENERATED / f"native-{tag}" / "target/wasm32-wasip2/wasm-prototype"
        for row in rows:
            stem = row["packageName"].replace("-", "_")
            artifact = target / f"{stem}.wasm"
            subprocess.run([sys.executable, str(TICKET / "dependency-proof.py"),
                "--artifact", str(artifact), "--depfile", str(target / f"{stem}.d"),
                "--manifest", f"{snapshot}.manifest.json", "--receipt", str(receipt),
                "--marker", f"{artifact}.build-start", "--snapshot", str(snapshot), "--live", str(ROOT),
                "--cwd", str(snapshot / row["workspace"]),
                "--output", str(GENERATED / f"{tag}-{row['pluginId']}-dependencies.json")], check=True)
        return
    if mode == "verify":
        for row in rows:
            identity = subprocess.check_output([os.environ["BUN_BINARY"], str(TICKET / "publish-hub.ts"),
                row["pluginId"], "--verify", "--with-provenance"], text=True).strip()
            expected = (GENERATED / f"{tag}-{row['pluginId']}-identity.value").read_text().strip()
            if not re.fullmatch(r"[0-9a-f]{64} [0-9a-f]{64}", identity) or identity != expected:
                raise ValueError(f"Publication identity changed: {row['pluginId']}")
        return
    raise ValueError("Expected list, proof, or verify")


if __name__ == "__main__":
    main()
