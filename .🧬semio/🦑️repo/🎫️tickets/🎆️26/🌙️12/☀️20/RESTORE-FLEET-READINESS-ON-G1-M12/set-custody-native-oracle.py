"""🧪 Validate no-replace set custody operations against macOS filesystem behavior."""

import os
from pathlib import Path
import runpy
import tempfile

TICKET = Path(__file__).parent
ORACLE = runpy.run_path(str(TICKET / "set-exchange-fault.py"))


def absent_only(action):
    """🔒 Require the occupied destination to survive a create-only operation."""
    try:
        action()
    except FileExistsError:
        return
    raise AssertionError("occupied destination was not refused")


def main():
    """📋 Check occupied stages, post-exchange undo failure and late file arrival."""
    with tempfile.TemporaryDirectory(prefix="sc-", dir=TICKET / "🗑️generated") as name:
        work = Path(name)
        intent, staged, target = work / "intent", work / ".staged", work / "target"
        intent.mkdir()
        target.write_bytes(b"old local bytes")
        staged.write_bytes(b"earlier owned stage")
        absent_only(lambda: staged.open("xb"))
        assert staged.read_bytes() == b"earlier owned stage"
        assert target.read_bytes() == b"old local bytes"

        fresh = work / ".fresh"
        with fresh.open("xb") as stream:
            stream.write(b"peer bytes")
        ORACLE["exchange"](fresh, target)
        occupied = intent / "occupied"
        occupied.write_bytes(b"other custody")
        absent_only(lambda: os.link(fresh, occupied))
        absent_only(intent.mkdir)
        assert fresh.read_bytes() == b"old local bytes"
        assert occupied.read_bytes() == b"other custody"
        assert target.read_bytes() == b"peer bytes"

        desired = work / "desired"
        with desired.open("xb") as stream:
            stream.write(b"peer changes")
        backup = intent / "prior"
        target.rename(backup)
        with target.open("xb") as stream:
            stream.write(b"late worktree edit")
        absent_only(lambda: os.link(desired, target))
        assert target.read_bytes() == b"late worktree edit"
        assert backup.read_bytes() == b"peer bytes"
        assert desired.read_bytes() == b"peer changes"
    print("three custody fault cases preserved every version")


if __name__ == "__main__":
    main()
