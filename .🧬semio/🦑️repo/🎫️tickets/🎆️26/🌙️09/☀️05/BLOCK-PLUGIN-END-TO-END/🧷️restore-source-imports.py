from __future__ import annotations

import base64
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys


def parse_scan(log: Path) -> dict[str, list[str]]:
    """🔎 Read pairs of missing files and the current sources importing them."""
    pairs = {}
    for line in log.read_text().splitlines():
        target, separator, importers = line.partition(" <- ")
        if separator and target.startswith("🧰️framework/") and not target.endswith("/x.mjs"):
            pairs[target] = importers.split(", ")
    return pairs


def read_peer(peer: str, paths: list[str]) -> dict[str, bytes]:
    """📨 Read only paths allowed by the closed repository peer-read gate."""
    found = {}
    for offset in range(0, len(paths), 12):
        batch = paths[offset : offset + 12]
        try:
            result = subprocess.run(
                ["repo", "fleet", "mesh", "call", peer, "read", "--input=-", "--json"],
                input=json.dumps({"paths": batch}),
                capture_output=True,
                text=True,
                timeout=45,
                check=True,
            )
            response = json.loads(result.stdout)
            if response.get("ok") is not True:
                continue
            for row in response["result"]["rows"]:
                path = row["path"]
                if path not in batch or "base64" not in row:
                    continue
                data = base64.b64decode(row["base64"], validate=True)
                if len(data) == row["bytes"] and sha256(data).hexdigest() == row["sha256"]:
                    found[path] = data
        except (KeyError, ValueError, subprocess.SubprocessError) as error:
            print(f"{peer} read did not return verifiable rows: {type(error).__name__}")
    return found


def restore(log: Path, peers: list[str]) -> None:
    """🧷 Create missing files only when a peer also matches an importing source."""
    workspace = Path.cwd().resolve()
    pairs = {
        file: importers
        for file, importers in parse_scan(log).items()
        if not Path(file).exists()
    }
    inputs = {path: Path(path).read_bytes() for importers in pairs.values() for path in importers}
    paths = sorted(pairs.keys() | inputs.keys())
    if not paths:
        return
    with ThreadPoolExecutor(max_workers=min(3, len(peers))) as workers:
        peer_sources = dict(zip(peers, workers.map(lambda peer: read_peer(peer, paths), peers), strict=True))
    for file, importers in pairs.items():
        copies = {}
        for peer, sources in peer_sources.items():
            if file in sources and any(sources.get(importer) == inputs[importer] for importer in importers):
                copies[peer] = sources[file]
        distinct = set(copies.values())
        if len(distinct) != 1:
            print(f"Pending {file} ({len(distinct)} matching peer versions)")
            continue
        data = distinct.pop()
        target = Path(file)
        if target.is_symlink() or not target.parent.resolve().is_relative_to(workspace):
            raise RuntimeError(f"Refusing non-owned destination {file}")
        if not any(Path(importer).read_bytes() == inputs[importer] for importer in importers):
            print(f"Pending {file} (importing sources changed during peer read)")
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            with target.open("xb") as output:
                output.write(data)
        except FileExistsError:
            if target.is_symlink() or target.read_bytes() != data:
                raise RuntimeError(f"Another worker supplied different bytes for {file}")
        if target.read_bytes() != data:
            raise RuntimeError(f"Restored bytes changed for {file}")
        print(f"Recovered {file} from {', '.join(copies)} · {sha256(data).hexdigest()}")


if __name__ == "__main__":
    restore(Path(sys.argv[1]), sys.argv[2:])
