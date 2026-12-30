"""🔐 Exercise scratch-file handoff under concurrent recreation and open-handle writes."""

import json
import os
from pathlib import Path
import tempfile

TICKET = Path(__file__).parent
ORIGINAL = b"pre-marker local bytes\n"
PEER = b"peer folded bytes\n"
RECREATED = b"local writer recreated target\n"
TAIL = b"local writer saved through its existing descriptor\n"


def install_if_absent(staged, target):
    """🔗 Attempt atomic creation and preserve an independently recreated target."""
    try:
        os.link(staged, target)
    except FileExistsError:
        return False
    staged.unlink()
    return True


def exercise(root, recreate):
    """🧪 Keep the inode actually displaced and verify subsequent writes to it."""
    target = root / "target.txt"
    stage = root / "staged-peer.txt"
    custody = root / "custody"
    custody.mkdir()
    displaced = custody / target.name
    target.write_bytes(ORIGINAL)
    stage.write_bytes(PEER)
    with target.open("ab", buffering=0) as writer:
        initial = target.stat().st_ino
        target.rename(displaced)
        if recreate:
            with target.open("xb") as racing:
                racing.write(RECREATED)
        installed = install_if_absent(stage, target)
        writer.write(TAIL)
        os.fsync(writer.fileno())
    assert displaced.stat().st_ino == initial
    assert displaced.read_bytes() == ORIGINAL + TAIL
    assert installed is not recreate
    assert target.read_bytes() == (RECREATED if recreate else PEER)
    assert stage.exists() is recreate
    return {"racingTargetPreserved": recreate, "peerInstalled": installed, "retainedOldHandleWrite": True}


def main():
    """📋 Report observable dispositions without claiming crash durability."""
    results = []
    for recreate in (False, True):
        with tempfile.TemporaryDirectory(prefix="retained-inode-", dir=TICKET / "🗑️generated") as root:
            results.append(exercise(Path(root), recreate))
    print(json.dumps(results))


if __name__ == "__main__":
    main()
