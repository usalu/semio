"""🔁 Attribute a failed browser case to warden suspension of its own process tree and archive the attempt."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import threading


def journal_path():
    override = os.environ.get("BROWSER_WARDEN_JOURNAL")
    if override: return Path(override)
    return Path.home() / "Library/Caches/semio/host-capacity/warden/alarms.jsonl" if sys.platform == "darwin" else None


def process_table():
    if os.name == "nt": return {}
    try: rows = subprocess.run(["ps", "-A", "-o", "pid=,ppid="], capture_output=True, text=True, check=False).stdout.split("\n")
    except (OSError, TypeError): return {}
    table = {}
    for row in rows:
        parts = row.split()
        if len(parts) == 2 and all(part.isdigit() for part in parts): table[int(parts[0])] = int(parts[1])
    return table


def tree(roots, table):
    found = set(roots)
    grew = True
    while grew:
        grew = False
        for pid, parent in table.items():
            if parent in found and pid not in found:
                found.add(pid)
                grew = True
    return found


class TreeSampler:
    """👁️ Collects every pid that ever belonged to the roots' trees while a case runs."""

    def __init__(self, roots, interval=1.0):
        self.roots, self.interval, self.pids = set(roots), interval, set()
        self.stop = threading.Event()
        self.thread = threading.Thread(target=self.run, daemon=True)

    def run(self):
        while not self.stop.is_set():
            self.pids |= tree(self.roots, process_table())
            self.stop.wait(self.interval)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        self.thread.join()


def suspension_evidence(pids, start_ms, end_ms, path=None):
    path = path or journal_path()
    if path is None or not path.is_file(): return []
    found = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        try: event = json.loads(line)
        except ValueError: continue
        if event.get("action") == "suspend" and start_ms <= event.get("atMs", -1) <= end_ms and event.get("pid") in pids:
            found.append({key: event.get(key) for key in ("atMs", "level", "action", "reason", "pid", "kind")})
    return found


def archive_attempt(generated, tag, number):
    folder = generated / f"{tag}-attempt-{number}"
    folder.mkdir()
    for path in sorted(generated.iterdir()):
        name = path.name
        if path == folder or name == f"{tag}.claim": continue
        if name.startswith((f"{tag}.", f"{tag}-")) and not name.startswith(f"{tag}-attempt-"):
            shutil.move(str(path), str(folder / name))
    return folder
