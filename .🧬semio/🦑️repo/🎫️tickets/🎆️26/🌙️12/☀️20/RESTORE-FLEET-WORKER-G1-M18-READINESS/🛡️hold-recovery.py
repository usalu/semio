from pathlib import Path
import os
import signal
import threading
import time

try:
    import resource
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    resource.setrlimit(resource.RLIMIT_NOFILE, (min(hard, max(soft, 4096)), hard))
except (ImportError, OSError, ValueError):
    pass

root = Path(os.environ.get("SEMIO_WORKSPACE_ROOT", os.getcwd())) / ".cache/f/lost"
stop = threading.Event()
handles = {}
for name in ("SIGINT", "SIGTERM"):
    if hasattr(signal, name):
        signal.signal(getattr(signal, name), lambda *_: stop.set())
try:
    while not stop.is_set():
        entries = {entry.name: entry for entry in os.scandir(root) if entry.is_dir(follow_symlinks=False)}
        for name in set(handles) - set(entries):
            os.close(handles.pop(name))
        failed = []
        for name, entry in entries.items():
            if name in handles:
                continue
            try:
                handles[name] = os.open(entry.path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
            except OSError as error:
                failed.append(f"{name}: {error}")
        print(f"Recovery directories held: {len(handles)}; failures: {len(failed)}", flush=True)
        for error in failed:
            print(error, flush=True)
        stop.wait(30)
finally:
    for handle in handles.values():
        os.close(handle)
