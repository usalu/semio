"""📚 Compare terminal journal bytes to an already authenticated checkpoint."""

import json
import os
from pathlib import Path
import runpy
import stat
import sys
import time

sys.dont_write_bytecode = True
helper = runpy.run_path(str(Path(__file__).parent / "checkpoint-head-extents.py"))

def identity(info):
    """🪪 Compare the named root with the open descriptor."""
    return info.st_dev, info.st_ino, info.st_mode, info.st_size, info.st_mtime_ns, info.st_ctime_ns

def main():
    """📍 Verify extents below a caller-selected trusted root."""
    raw = sys.stdin.buffer.read(256 * 1024 + 1)
    if len(raw) > 256 * 1024 or not hasattr(os, "O_NOFOLLOW") or not hasattr(os, "O_DIRECTORY"):
        raise ValueError("unavailable bounded journal verification")
    document = json.loads(raw)
    roster = list(document["heads"])
    root = Path(sys.argv[1])
    named = root.lstat()
    if not stat.S_ISDIR(named.st_mode):
        raise ValueError("root must be a physical directory")
    fd = os.open(root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        if identity(os.fstat(fd)) != identity(named):
            raise ValueError("root changed during open")
        evidence = helper["verify"](fd, document, roster, time.monotonic() + 20)
        expected = {"version":1,"verified":True,"origins":len(roster),"companions":len(document.get("companions",[])),"catchup":"catchup" in document}
        if evidence != expected or identity(root.lstat()) != identity(named):
            raise ValueError("journal extent verification did not close")
    finally:
        os.close(fd)
    print(json.dumps(evidence))

if __name__ == "__main__":
    main()
