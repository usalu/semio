import json
import os
from pathlib import Path
import selectors
import statistics
import subprocess
import sys
import tempfile
import time

before, after, scratch = sys.argv[1:]
now = int(time.time() * 1000)
ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/FLEET-READ-CASE/"
with tempfile.TemporaryDirectory(prefix="fj-", dir=scratch) as root:
    root = Path(root)
    store = root / "store"
    state = root / ".cache"
    (state / "f").mkdir(parents=True)
    file = state / "f" / "backlog-observation.json"
    env = {k: v for k, v in os.environ.items()
           if k not in {"SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER", "SEMIO_MACHINE_STATE_DIRECTORY"}}
    env.update(SEMIO_LANGUAGE="en", SEMIO_FLEET_STORE_ROOT=str(store))

    def build(place, count, segments, edits=0, head_stamp=None):
        for index in range(count):
            origin = f"g1-m{index:02}"
            directory = place / "v1" / "origins" / origin / "segments"
            directory.mkdir(parents=True)
            for segment in range(segments):
                line = dict(version=1, hlc=f"{now}-000000-{origin}", operation="put",
                            sha256="d" * 64, bytes=4_000_000, executable=False, base=None)
                body = [json.dumps({**line, "path": f"src/nested/project/module-{item}.ts"})
                        for item in range(2500)]
                body.extend(json.dumps({**line, "path": f"{ticket}{origin}-{segment}.LOG"})
                            for _ in range(3))
                body.extend(json.dumps({**line, "path": f"{ticket}{'u'*140}{item}.LOG"})
                            for item in range(edits))
                path = directory / f"{segment:012}.jsonl"
                path.write_text("\n".join(body) + "\n")
                if head_stamp is not None:
                    os.utime(path, ns=(head_stamp, head_stamp))

    def native(bin, place, cache, at=now):
        started = time.monotonic()
        command = [bin, "--read-fleet", "backlog", str(place), str(at)]
        frames = [json.loads(row) for row in subprocess.check_output(
            command, input=str(root).encode() if cache else b"", env=env, timeout=20).splitlines()]
        assert frames.pop() == {"type": "complete", "complete": True}
        rows = {row["origin"]: row["events"] for row in frames}
        scanned = sum(row.get("scannedSegments", 0) for row in frames)
        reused = sum(row.get("reusedSegments", 0) for row in frames)
        return rows, scanned, reused, (time.monotonic() - started) * 1000

    def independently(place):
        output = {}
        origins = place / "v1" / "origins"
        for directory in sorted(origins.iterdir()):
            rows = []
            for part in sorted((directory / "segments").glob("*.jsonl")):
                for line in part.read_text().splitlines():
                    row = json.loads(line)
                    if row["path"].casefold().endswith(".log"):
                        rows.append(dict(path=row["path"], at=int(row["hlc"][:13]), bytes=row["bytes"]))
            output[directory.name] = rows
        return output

    build(store, 16, 3)
    expected = independently(store)
    assert native(before, store, False)[0] == expected
    cold = native(after, store, True)
    assert cold[:3] == (expected, 48, 0), cold[1:3]
    assert file.is_file()
    timings = {"before": [], "after": []}
    for iteration in range(6):
        order = ["before", "after"] if iteration % 2 == 0 else ["after", "before"]
        for label in order:
            sample = native(before if label == "before" else after, store, label == "after")
            assert sample[0] == expected
            if label == "after":
                assert sample[1:3] == (16, 32), sample[1:3]
            timings[label].append(sample[3])

    part = store / "v1" / "origins" / "g1-m00" / "segments" / "000000000000.jsonl"
    original = part.stat()
    contents = part.read_text()
    edited = contents.replace("g1-m00-0.LOG", "g1-m00-A.LOG")
    assert len(edited.encode()) == original.st_size
    part.write_text(edited)
    os.utime(part, ns=(original.st_atime_ns, original.st_mtime_ns))
    missing = part.with_name("000000000001.jsonl")
    missing.unlink()
    changed = native(after, store, True)
    assert changed[:3] == (independently(store), 17, 30), changed[1:3]
    assert native(after, store, True, now-1000)[1:3] == (47, 0)

    other = root / "other"
    build(other, 3, 2, 960)
    command = [after, "--read-fleet", "backlog", str(other), str(now)]
    with subprocess.Popen(command, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        child.stdin.write(str(root).encode())
        child.stdin.close()
        with selectors.DefaultSelector() as selector:
            selector.register(child.stdout, selectors.EVENT_READ)
            assert selector.select(10), "no initial progress"
            started = time.monotonic()
            child.kill()
            child.wait(3)
            cancel_ms = round((time.monotonic()-started)*1000)
    assert native(after, other, True)[0] == independently(other)
    print(json.dumps({"coldNativeMs": round(cold[3], 2), "warmNativeMediansMs": {
        label: round(statistics.median(samples), 2) for label, samples in timings.items()},
        "warmNativeCoverage": {"scanned": 16, "reused": 32},
        "editedOrMissing": {"scanned": changed[1], "reused": changed[2]},
        "cancelMs": cancel_ms}))
