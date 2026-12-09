"""🧾️ Preserve installer Rust errors before its managed lane log retires."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import time


LANE = re.compile(rb"(?:lane |/u/l/)(q[0-9a-f]{6})(?![0-9a-f])")


ANSI = re.compile(rb"\x1b\[[0-9;]*m")
ERROR = re.compile(rb"^error(?:\[E[0-9]+\])?:")


def diagnostics(path, offset):
    with path.open("rb") as handle:
        handle.seek(offset)
        while line := handle.readline():
            previous = offset
            if not line.endswith(b"\n"):
                break
            offset = handle.tell()
            if b'"level":"error"' in line:
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("reason") == "compiler-message":
                    message = event["message"]
                    yield offset, message.get("rendered") or message["message"]
            elif ERROR.match(ANSI.sub(b"", line)):
                rendered = [line]
                for _ in range(32):
                    checkpoint = handle.tell()
                    continuation = handle.readline()
                    if not continuation.endswith(b"\n"):
                        yield previous, None
                        return
                    if not continuation.strip() or ERROR.match(ANSI.sub(b"", continuation)):
                        if continuation.strip():
                            handle.seek(checkpoint)
                        break
                    rendered.append(continuation)
                offset = handle.tell()
                yield offset, ANSI.sub(b"", b"".join(rendered)).decode("utf-8", errors="replace")
        yield offset, None


def capture(target, minutes):
    ready = Path(".cache/f/ready")
    lanes = Path(".cache/b/r/m/u/l")
    deadline = time.monotonic() + 60 * minutes
    run_id = None
    ready_offset = 0
    ready_tail = b""
    lane_names = set()
    offsets = {}
    seen = set()
    while time.monotonic() < deadline:
        try:
            record = json.loads((ready / "running.json").read_bytes())
            if record.get("stage") != "repo-mcp":
                time.sleep(1)
                continue
            pid = record["pid"]
            start = record["startedMs"] / 1000
            ready_log = ready / "repo-mcp.log"
            identity = (pid, start, ready_log.stat().st_ino)
            if identity != run_id:
                run_id, ready_offset, ready_tail = identity, 0, b""
                lane_names.clear()
                offsets.clear()
                seen.clear()
            with ready_log.open("rb") as handle:
                handle.seek(ready_offset)
                data = handle.read(512 * 1024)
                ready_offset += len(data)
                searchable = ready_tail + data
                lane_names.update(item.decode("ascii") for item in LANE.findall(searchable))
                ready_tail = searchable[-32:]
            for lane in sorted(lane_names):
                for path in (lanes / lane / "semio-cargo-logs").glob("cargo-artifacts-*.log"):
                    stat = path.stat()
                    if stat.st_mtime < start:
                        continue
                    for offset, message in diagnostics(path, offsets.get(path, 0)):
                        offsets[path] = offset
                        if message is None:
                            continue
                        key = hashlib.sha256(message.encode()).hexdigest()
                        if key in seen:
                            continue
                        seen.add(key)
                        with (target / f"native-ready-{pid}-errors.txt").open("a") as out:
                            out.write(message.rstrip() + "\n\n")
        except (FileNotFoundError, ProcessLookupError, json.JSONDecodeError):
            pass
        time.sleep(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("minutes", type=int)
    args = parser.parse_args()
    if not 1 <= args.minutes <= 60:
        parser.error("minutes must be in [1, 60]")
    capture(args.output, args.minutes)
