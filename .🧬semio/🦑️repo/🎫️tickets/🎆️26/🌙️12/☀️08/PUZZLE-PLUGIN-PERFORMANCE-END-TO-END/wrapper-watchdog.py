"""🐕 End `repo capacity run` wrappers of this ticket whose cargo already finished, until the sealed relay carries the vanished-child fix (see sched-report.md)."""

import os
import re
import signal
import sys
import time
from pathlib import Path

ticket = Path(__file__).resolve().parent
finished = re.compile(r"^(test result:|error: could not compile|error: test failed|error\[|\s+Compiling |\s+Running |\s+Finished )", re.M)
seen: dict[int, float] = {}


def wrappers():
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            command = (entry / "cmdline").read_bytes().split(b"\0")
            log = os.readlink(entry / "fd/1")
        except OSError:
            continue
        if len(command) > 2 and command[0].endswith(b"/repo") and command[1:3] == [b"capacity", b"run"] and log.startswith(str(ticket)):
            yield int(entry.name), Path(log)


def has_cargo(root: int) -> bool:
    children: dict[int, list[int]] = {}
    names: dict[int, str] = {}
    for entry in Path("/proc").iterdir():
        if entry.name.isdigit():
            try:
                stat = (entry / "stat").read_text()
            except OSError:
                continue
            names[int(entry.name)] = stat[stat.find("(") + 1:stat.rfind(")")]
            children.setdefault(int(stat[stat.rfind(")") + 2:].split()[1]), []).append(int(entry.name))
    stack = list(children.get(root, ()))
    while stack:
        pid = stack.pop()
        if names.get(pid) not in ("bun", "repo"):
            return True
        stack.extend(children.get(pid, ()))
    return False


def cargo_done(log: Path) -> bool:
    text = log.read_text(errors="replace")
    tail = text[text.rfind("\nattempt "):] if "\nattempt " in text else text
    return bool(finished.search(tail))


for _ in range(int(sys.argv[1]) if len(sys.argv) > 1 else 720):
    now = time.time()
    for pid, log in list(wrappers()):
        if not log.is_file():
            continue
        if cargo_done(log) and now - log.stat().st_mtime > 60 and not has_cargo(pid):
            if now - seen.setdefault(pid, now) > 60:
                print(f"{time.strftime('%T')} ending hung wrapper {pid} ({log.parent.name}/{log.name})", flush=True)
                os.kill(pid, signal.SIGTERM)
                seen.pop(pid)
        else:
            seen.pop(pid, None)
    time.sleep(20)
