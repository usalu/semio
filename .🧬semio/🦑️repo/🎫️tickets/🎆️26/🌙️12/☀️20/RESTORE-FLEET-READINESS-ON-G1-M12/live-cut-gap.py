"""🧭 Observe live cursor debt without opening or advancing the local replica."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import signal
import time

TICKET = Path(__file__).parent
HELPER = runpy.run_path(str(TICKET / "snapshot-tail-coverage.py"))
TAIL = HELPER["tail"]
CACHE = Path(".cache/f")
ORIGINS = Path("/Volumes/semio-store/v1/origins")
ORIGIN = "g1-m12"


def local():
    """📌 Check bounded, stable live cursor telemetry and sync intent."""
    file = CACHE / "replica-cut.json"
    with file.open("rb") as stream:
        before = TAIL.identity(os.fstat(stream.fileno()))
        raw = stream.read(65537)
        after = TAIL.identity(os.fstat(stream.fileno()))
        if len(raw) != after[2] or len(raw) > 65536 or before != after:
            raise ValueError("unstable live cut")
    row = json.loads(raw)
    if row["version"] != 1 or row["origin"] != ORIGIN or type(row["wallMs"]) is not int:
        raise ValueError("wrong live cut origin or version")
    cursors = row["cursors"]
    if len(cursors) > 128 or any(not TAIL.ORIGIN.fullmatch(name) for name in cursors):
        raise ValueError("unusable local cursor inventory")
    for value in cursors.values():
        TAIL.cursor(value)
    return row, hashlib.sha256(raw).hexdigest(), json.loads((CACHE / "sync.json").read_bytes())


def describe(cursors, heads):
    """🔍 Compare published and observed positions without assigning source authority."""
    rows = {}
    for name in sorted(set(cursors) | set(heads)):
        cursor = TAIL.cursor(cursors[name]) if name in cursors else None
        record, digest = heads.get(name, (None, None))
        head = TAIL.cursor(record) if record is not None else None
        if head is None:
            state = "published-head-absent"
        elif cursor is None:
            state = "local-cursor-absent"
        elif cursor < head:
            state = "behind"
        elif cursor > head:
            state = "ahead"
        else:
            state = "equal"
        rows[name] = {"cursor": cursor, "head": head, "headSha256": digest, "state": state}
    return rows


def main():
    """🧾 Verify a bounded observation and preserve a private diagnostic receipt."""
    signal.signal(signal.SIGALRM, TAIL.expire)
    signal.alarm(20)
    try:
        prior, _, sync = local()
        names = HELPER["inventory"](ORIGINS)
        if not names:
            raise ValueError("empty published origin inventory")
        first = TAIL.heads(ORIGINS, names)
        second = TAIL.heads(ORIGINS, names)
        later, sha, sync_again = local()
        age = time.time_ns() // 1_000_000 - later["wallMs"]
        stable = names == HELPER["inventory"](ORIGINS) and first == second and prior["cursors"] == later["cursors"] and sync == sync_again
        rows = describe(later["cursors"], second)
        counts = Counter(row["state"] for name, row in rows.items() if name != ORIGIN)
        result = {"scope": "live-cursor-observation", "localCutSha256": sha, "localAgeMs": age, "stable": stable,
                  "sync": sync_again, "peerStates": counts, "rows": rows}
        with (TICKET / "🗑️generated" / "live-cut-gap-0657.json").open("x") as output:
            json.dump(result, output)
        print(json.dumps({key: value for key, value in result.items() if key != "rows"}))
        print(json.dumps({name: row for name, row in rows.items() if name in (ORIGIN, "g1-server") or row["state"] not in ("behind", "equal")}))
    finally:
        signal.alarm(0)


if __name__ == "__main__":
    main()
