#!/usr/bin/env python3
"""🍎 Allocate an isolated Darwin case-sensitive host volume for managed gateway verification."""
import json
import plistlib
import subprocess
import sys
import tempfile
from pathlib import Path


HDIUTIL = "/usr/bin/hdiutil"
G = Path(__file__).resolve().parent / "🗑️generated"
IMAGE = G / "gateway-test-state.sparseimage"
RECEIPT = G / "gateway-test-state-host.json"


def hdiutil(*args):
    return subprocess.check_output(
        [HDIUTIL, *args], stdin=subprocess.DEVNULL, timeout=90
    )


def mount():
    if sys.platform != "darwin" or IMAGE.exists() or RECEIPT.exists():
        raise SystemExit("a new Darwin gateway test state is required")
    hdiutil("create", "-size", "32g", "-type", "SPARSE", "-nospotlight",
            "-fs", "Case-sensitive APFS", "-volname", "semio-mcp-e2e", str(IMAGE))
    cache = Path.home() / "Library" / "Caches" / "semio"
    directory = Path(tempfile.mkdtemp(prefix="mcp-e2e-", dir=cache))
    attached = plistlib.loads(hdiutil("attach", "-plist", "-nobrowse", "-owners",
                                     "on", "-mountpoint", str(directory), str(IMAGE)))
    device, = [
        row["dev-entry"] for row in attached["system-entities"]
        if row.get("mount-point") == str(directory)
    ]
    if directory.stat().st_dev == directory.parent.stat().st_dev:
        raise SystemExit("the test host directory is not a mounted volume")
    with tempfile.TemporaryDirectory(dir=directory) as scratch:
        (Path(scratch) / "case-proof").touch()
        if (Path(scratch) / "CASE-PROOF").exists():
            raise SystemExit("the test host volume folds case")
    row = {"device": device, "directory": str(directory), "image": str(IMAGE)}
    with RECEIPT.open("x", encoding="utf-8") as file:
        json.dump(row, file)
        file.write("\n")
    print(row["directory"])


if __name__ == "__main__":
    mount()
