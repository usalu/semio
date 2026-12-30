"""🧮 Measure bounded physical journal coverage for the held replica's observed cursors."""
import json
import os
from pathlib import Path
import re
import runpy
import signal
import stat

OBS = runpy.run_path(str(Path(__file__).with_name("live-cut-gap.py")))
ORIGINS = OBS["ORIGINS"]
TAIL = OBS["TAIL"]
SEGMENT = re.compile(r"(\d{12})\.jsonl", re.ASCII)


def window(directory, row):
    """🔢 Compare numbered extent metadata without reading journal payloads."""
    if row["state"] != "behind":
        return {"state": row["state"]}
    start, offset = row["cursor"]
    end, length = row["head"]
    segments = directory / "segments"
    fd = os.open(segments, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        initial = TAIL.identity(os.fstat(fd))
        sizes = {}
        companions = {}
        with os.scandir(fd) as entries:
            for index, entry in enumerate(entries):
                name = entry.name
                match = SEGMENT.fullmatch(name.removeprefix("._"))
                if index >= 128 or not match:
                    raise ValueError(f"{directory.name}: invalid or oversized segment inventory")
                info = entry.stat(follow_symlinks=False)
                if not stat.S_ISREG(info.st_mode):
                    raise ValueError(f"{directory.name}: journal directory entry is not a regular file")
                entries_by_kind = companions if name.startswith("._") else sizes
                entries_by_kind[int(match[1])] = info.st_size
        if companions.keys() - sizes.keys():
            raise ValueError(f"{directory.name}: unpaired companion entry")
        if initial != TAIL.identity(os.fstat(fd)) or initial != TAIL.identity(segments.stat(follow_symlinks=False)):
            raise ValueError(f"{directory.name}: segment inventory changed")
    finally:
        os.close(fd)
    available = [n for n in sizes if start <= n <= end]
    missing = end - start + 1 - len(available)
    extent = "bounded"
    if start not in sizes:
        extent = "cursor-floor-unproven"
    elif missing or sizes.get(end, -1) != length or sizes.get(start, 0) < offset or any(n > end for n in sizes):
        extent = "extent-mismatch"
    return {"state": extent, "retained": len(sizes), "companionFiles": len(companions), "companionBytes": sum(companions.values()), "retainedFloor": min(sizes, default=None), "retainedBytes": sum(sizes.values()), "largestRetainedBytes": max(sizes.values(), default=0), "observedWindowFiles": len(available), "observedWindowBytes": sum(sizes[n] for n in available), "observedWindowMissing": missing, "cursor": [start, offset], "head": [end, length]}


def main():
    """📏 Measure live sizing needs and refuse a visibly shifted endpoint."""
    signal.signal(signal.SIGALRM, TAIL.expire)
    signal.alarm(12)
    try:
        local, _, switch = OBS["local"]()
        names = OBS["HELPER"]["inventory"](ORIGINS)
        before = TAIL.heads(ORIGINS, names)
        windows = {name: window(ORIGINS / name, row) for name, row in OBS["describe"](local["cursors"], before).items()}
        latest, digest, latest_switch = OBS["local"]()
        if before != TAIL.heads(ORIGINS, names) or names != OBS["HELPER"]["inventory"](ORIGINS) or latest["cursors"] != local["cursors"] or switch != latest_switch:
            raise ValueError("published or local endpoint moved during read")
        print(json.dumps({"sync": latest_switch, "localCursorDigest": digest, "windows": windows}))
    finally:
        signal.alarm(0)


if __name__ == "__main__":
    main()
