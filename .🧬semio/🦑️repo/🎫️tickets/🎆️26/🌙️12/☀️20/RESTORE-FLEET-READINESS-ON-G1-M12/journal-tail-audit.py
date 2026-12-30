"""🧭 Inspect published journal tails for exact paths without opening a replica."""

import hashlib
import json
import os
from pathlib import Path
import re
import signal
import sys
import time

ORIGIN = re.compile(r"[a-z0-9][a-z0-9-]{0,39}")
STAMP = re.compile(r"[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}")
SHA = re.compile(r"[a-f0-9]{64}")
BYTE_LIMIT = 64 * 1024**2
SEGMENT_LIMIT = 96
LINE_LIMIT = 65536
MATCH_LIMIT = 512


def cursor(record):
    """📍 Verify the native segment and byte fields needed for a bounded read."""
    segment, offset = record["segment"], record["bytes"]
    if any(type(n) is not int or not 0 <= n < 2**64 for n in (segment, offset)):
        raise ValueError("invalid cursor")
    return segment, offset


def heads(origins, selected=None):
    """📖 Read canonical origin heads rather than the advisory flat-head index."""
    result = {}
    folders = sorted(origins.iterdir()) if not selected else [origins / name for name in sorted(selected)]
    for folder in folders:
        if not ORIGIN.fullmatch(folder.name) or not folder.is_dir():
            continue
        try:
            with (folder / "head.json").open("rb") as stream:
                data = stream.read(4097)
        except FileNotFoundError:
            result[folder.name] = (None, None)
            continue
        if len(data) > 4096:
            raise ValueError("oversized head")
        record = json.loads(data)
        if set(record) != {"version", "segment", "bytes", "events", "hlc"}:
            raise ValueError("unexpected head fields")
        if record["version"] != 1 or not STAMP.fullmatch(record["hlc"]):
            raise ValueError("invalid head")
        cursor(record)
        result[folder.name] = (record, hashlib.sha256(data).hexdigest())
    return result


def identity(info):
    """🪪 Compare the open segment with its pathname and detect replacement."""
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def scan(origins, starts, targets, selected=None, *, match_limit=MATCH_LIMIT):
    """🔎 Read cut-bounded raw entries and retain only exact requested paths."""
    if type(match_limit) is not int or not 1<=match_limit<=4096:
        raise ValueError("invalid match budget")
    if selected and any(not ORIGIN.fullmatch(name) for name in selected):
        raise ValueError("invalid origin selection")
    if selected:
        starts = {name: starts[name] for name in selected if name in starts}
    before = heads(origins, selected)
    if not any(head for head, _ in before.values()):
        raise ValueError("no readable heads")
    not_advertised = sorted(set(starts) - set(before) | {origin for origin, (head, _) in before.items() if head is None})
    rows = {path: [] for path in targets}
    bytes_read = segments = events = matches = 0
    for origin, (head, _) in before.items():
        if head is None:
            continue
        start, first_offset = cursor(starts.get(origin, {"segment": 0, "bytes": 0}))
        last, last_offset = cursor(head)
        if (start, first_offset) > (last, last_offset):
            raise ValueError(f"{origin}: head precedes its checkpoint cursor")
        if (start, first_offset) == (last, last_offset):
            continue
        segments += last - start + 1
        if segments > SEGMENT_LIMIT:
            raise ValueError("segment budget exceeded")
        for segment in range(start, last + 1):
            path = origins / origin / "segments" / f"{segment:012}.jsonl"
            lower = first_offset if segment == start else 0
            upper = last_offset if segment == last else path.stat().st_size
            if not lower <= upper or bytes_read + upper - lower > BYTE_LIMIT:
                raise ValueError(f"{origin}: byte budget or cursor boundary")
            with path.open("rb") as stream:
                opened = identity(os.fstat(stream.fileno()))
                if upper > opened[2]:
                    raise ValueError(f"{origin}: segment shorter than cut")
                if lower:
                    stream.seek(lower - 1)
                    if stream.read(1) != b"\n":
                        raise ValueError(f"{origin}: cursor splits a line")
                offset = lower
                while offset < upper:
                    line = stream.readline(min(LINE_LIMIT + 1, upper - offset))
                    if not line.endswith(b"\n") or len(line) > LINE_LIMIT:
                        raise ValueError(f"{origin}: incomplete or oversized event line")
                    if line != b"\n":
                        item = json.loads(line)
                        name, operation = item["path"], item["operation"]
                        if item["version"] != 1 or not isinstance(name, str) or not STAMP.fullmatch(item["hlc"]) or operation not in {"put", "delete", "link"}:
                            raise ValueError(f"{origin}: unsupported event")
                        if operation == "put" and not SHA.fullmatch(item["sha256"]):
                            raise ValueError(f"{origin}: invalid put digest")
                        events += 1
                        if name in rows:
                            matches += 1
                            if matches > match_limit:
                                raise ValueError("match budget exceeded")
                            rows[name].append({"origin": origin, "segment": segment, "offset": offset, "line_sha256": hashlib.sha256(line).hexdigest(), "event": item})
                    offset += len(line)
                if opened != identity(os.fstat(stream.fileno())) or opened != identity(path.stat()):
                    raise ValueError(f"{origin}: segment changed during read")
            bytes_read += upper - lower
    after = heads(origins, selected)
    changed = sorted(origin for origin in set(before)|set(after) if before.get(origin)!=after.get(origin))
    stable = not changed
    return {"stable_double_read": stable, "changed_origins": changed, "selected_origins": sorted(selected or before), "origins_without_heads": not_advertised, "bytes": bytes_read, "segments": segments, "events": events, "ends": before, "matches": {path: found for path, found in rows.items() if found}}


def expire(*_):
    """⏱️ Bound the permitted short query."""
    raise TimeoutError("journal read deadline")


def main(source, store, *selected):
    """📋 Label the result as a journal window, never a folded winner."""
    start = time.monotonic()
    if not hasattr(signal, "SIGALRM"):
        raise RuntimeError("run inside an externally bounded reader on this host")
    signal.signal(signal.SIGALRM, expire)
    signal.alarm(12)
    try:
        observation = json.loads(Path(source).read_bytes())["observation"]
        if not observation["wal"]["unchanged"] or (observation["wal"]["after"] or {}).get("size", 0):
            raise ValueError("checkpoint tail origin requires an unchanged empty WAL")
        result = scan(Path(store) / "v1" / "origins", observation["cursors"], set(observation["rows"]), set(selected))
    finally:
        signal.alarm(0)
    print(json.dumps({"scope": "raw-published-journal-window", "generation": observation["checkpoint"]["generation"], "elapsed_seconds": round(time.monotonic() - start, 3), **result}, ensure_ascii=False))


if __name__ == "__main__":
    main(*sys.argv[1:])
