import hashlib
import os
import struct
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

binary, area = map(Path, sys.argv[1:3])
mode = sys.argv[3] if len(sys.argv)>3 else "wit"
assert mode in {"wit","tex","python","go","coordinator","coordinator-emit"}
coordinator = mode.startswith("coordinator")
language = "wit" if coordinator else mode
log = area / f"units-{mode}-cancel.log"
stdout = area / f"units-{mode}-cancel.out"

def worker_of(parent):
    rows = {}
    listing = subprocess.check_output(["ps", "-eo", "pid=,ppid=,command="], text=True)
    for line in listing.splitlines():
        pieces = line.strip().split(maxsplit=2)
        if len(pieces) == 3:
            pid, previous, command = pieces
            rows[int(pid)] = (int(previous), command)
    for pid, (ancestor, command) in rows.items():
        if not command.endswith(" --plan-repo-units-v1"):
            continue
        while ancestor in rows:
            if ancestor == parent:
                return pid
            ancestor = rows[ancestor][0]
    return None

with tempfile.TemporaryDirectory(prefix="uw-cancel-", dir=area) as directory:
    root = Path(directory)
    if coordinator:
        git = root / ".git"
        (git / "objects").mkdir(parents=True)
        (git / "refs" / "heads").mkdir(parents=True)
        (git / "HEAD").write_text("ref: refs/heads/main" + chr(10))
        index = b"DIRC" + struct.pack(">II", 2, 0)
        (git / "index").write_bytes(index + hashlib.sha1(index).digest())
    if language == "go":
        (root / "go.mod").write_text("module example.com/cancel\n\ngo 1.25\n")
    filler = b"x" * ((7 if coordinator else 4) * 1024 * 1024)
    for index in range(16 if coordinator else 12):
        member = root / str(index)
        member.mkdir()
        with (member / ("main.py" if language == "python" else f"main.{language}")).open("wb") as file:
            if language == "wit":
                file.write(f"package sample:p{index}; /* ".encode())
                file.write(filler)
                file.write(b" */ world w {}")
            elif language == "python":
                file.write(b"# "+filler+b"\nimport os\n")
            elif language == "go":
                file.write(b"package sample\n/*"+filler+b"*/\n")
            else:
                file.write(br"\documentclass{article}" + bytes([10]))
                file.write(filler)
    env=dict(os.environ,SEMIO_LANGUAGE="de",SEMIO_REPO_PROFILE="1")
    with stdout.open("wb") as output, log.open("wb") as diagnostics:
        publication = root / ("bazel" if mode == "coordinator-emit" else "plan.json")
        route = ["emit","bazel","--out",publication] if mode == "coordinator-emit" else ["plan","--json","--file",publication]
        with subprocess.Popen([binary,"units",*route,f"--for={language}","--root",root],
                              env=env,stdout=output,stderr=diagnostics) as child:
            deadline = time.monotonic() + 90
            worker = None
            def active():
                nonlocal_worker = worker_of(child.pid)
                return "plane die WIT-Pakete" in log.read_text() if coordinator else nonlocal_worker
            while child.poll() is None and worker is None and time.monotonic() < deadline:
                worker = active() or None
                time.sleep(0.01)
            if worker is None or child.poll() is not None:
                if child.poll() is None:
                    child.send_signal(signal.SIGINT)
                    child.wait(timeout=15)
                raise SystemExit("Native unit actor never started")
            started = time.monotonic()
            child.send_signal(signal.SIGINT)
            status = child.wait(timeout=15)
    assert status == 130, (status, log.read_text())
    assert stdout.stat().st_size == 0
    assert not publication.exists()
    if not coordinator:
        finished = subprocess.run(["ps","-p",str(worker),"-o","command="],capture_output=True,text=True)
        assert "--plan-repo-units-v1" not in finished.stdout
    print(f"Native unit cancellation exited {status} in {(time.monotonic()-started)*1000:.0f} ms with zero stdout")
