"""👁️ Compares native Watch frames and child lifetime against a Python scope oracle."""
import json
from pathlib import Path
from queue import Empty, Queue
import statistics
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unicodedata


before, after, scratch, cases = map(Path, sys.argv[1:5])
rows = json.loads(cases.read_bytes())["rows"]


def oracle(scope, path):
    normalized = unicodedata.normalize("NFC", path.replace("\\", "/"))
    inside = lambda roots: any(normalized.startswith(root + "/") for root in roots)
    return inside(scope["selected"]) or scope["includeGlobal"] and not inside(scope["projectRoots"])


def encode(scope):
    content = bytes([scope["includeGlobal"]]) + "\n".join(
        "\0".join(scope[name]) for name in ("selected", "projectRoots")
    ).encode("ascii")
    return struct.pack(">I", len(content)) + content


def observe(binary, root, paths, scope=None):
    started = time.monotonic_ns()
    command = [binary, "watch" if scope is None else "watch-scoped", "--root", root, "--latency-ms", "25"]
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        frames = Queue()
        def pump():
            try:
                for line in child.stdout:
                    frames.put((time.monotonic_ns(), json.loads(line), len(line)))
            finally:
                frames.put((-1, {}, 0))
        threading.Thread(target=pump, daemon=True).start()
        if scope is not None:
            child.stdin.write(encode(scope))
            child.stdin.flush()
        ready,frame,_ = frames.get(timeout=5)
        assert frame["t"] == "ready" and frame["root"] == str(root)
        received,first_times,byte_count = set(),{},0
        begin = time.monotonic_ns()
        selected_at = begin
        try:
            for path in paths:
                if path == paths[-1]:
                    selected_at = time.monotonic_ns()
                (root / path).write_text(str(begin))
            while True:
                try:
                    at, frame, size = frames.get(timeout=0.25)
                except Empty:
                    break
                assert frame.get("t") == "batch", frame
                byte_count += size
                for _,_,name in frame["c"]:
                    received.add(name)
                    first_times.setdefault(name, at)
        finally:
            stop = time.monotonic_ns()
            child.stdin.close()
            assert child.wait(timeout=3) == 0
        measured = {
            "readyMs": (ready - started) / 1e6,
            "selectedEventMs": (first_times.get(paths[-1], selected_at) - selected_at) / 1e6,
            "stopMs": (time.monotonic_ns() - stop) / 1e6,
            "eventBytes": byte_count,
        }
        return received,measured


with tempfile.TemporaryDirectory(prefix="scope-",dir=scratch) as empty:
    root = Path(empty).resolve()
    for row in rows:
        paths = row["paths"]
        scope = row["scope"]
        assert [p for p in paths if oracle(scope, p)] == row["selected"]
        for path in sorted(paths, key=lambda value: value.count("/"), reverse=True):
            output = root / path
            if output.is_dir() or any(other.startswith(path + "/") for other in paths):
                continue
            output.parent.mkdir(parents=True, exist_ok=True)
            output.write_text("before")
        files = [p for p in paths if (root / p).is_file()]
        observed,_ = observe(after,root,files,scope)
        normalized = {unicodedata.normalize("NFC", path) for path in observed}
        assert normalized.intersection(files) == set(row["emitted"]).intersection(files), observed
        assert {p for p in normalized.intersection(files) if oracle(scope,p)} == set(row["selected"]).intersection(files)

    bad_frames = [struct.pack(">I",4194305),struct.pack(">I",2)+b"\x02\n",struct.pack(">I",3)+b"\x00\xff\n",encode({"includeGlobal":False,"selected":["a","a"],"projectRoots":[]})]
    for packet in bad_frames:
        result = subprocess.run([after,"watch-scoped","--root",root],input=packet,capture_output=True,timeout=3)
        assert result.returncode == 2 and json.loads(result.stdout)["code"] == "scope"

    paths = [f"noise/file-{i:04}.txt" for i in range(512)]+["selected/probe.txt"]
    for path in paths:
        output = root / path
        output.parent.mkdir(parents=True,exist_ok=True)
        output.write_text("before")
    raw = {"before":[],"after":[]}
    for pair in range(7):
        baseline = (before,"before",None)
        candidate = (after,"after",{"selected":["selected"],"projectRoots":[],"includeGlobal":False})
        for binary,label,scope in ([baseline,candidate] if pair%2==0 else [candidate,baseline]):
            events,metric = observe(binary,root,paths,scope)
            intended = set(paths if scope is None else paths[-1:])
            assert events.intersection(paths) == intended, (label,len(events))
            raw[label].append(metric)
    print(json.dumps({label:{key:statistics.median(m[key] for m in ticks) for key in ticks[0]} for label,ticks in raw.items()}))
