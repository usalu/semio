"""🚦 Run the neutral event-log ownership cases against real process actors."""
import hashlib
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading
import time

VECTORS = json.loads(Path(sys.argv[1]).read_text())
SUFFIX = VECTORS["lockSuffix"]
WAIT = "phase " + VECTORS["waitStep"]
SIZE = str(VECTORS["payloadBytes"])
LIVE = []
DECODER = json.JSONDecoder()


class Actor:
    def __init__(self, binary, operation, path, ident="", size="0", pause=""):
        self.child = subprocess.Popen(
            [binary, operation, path, ident, size, pause], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )
        self.lines = queue.Queue()
        self.start = time.monotonic()
        LIVE.append(self.child)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.child.stdout:
            self.lines.put(line.rstrip("\n"))
        self.lines.put(None)

    def next(self):
        return self.lines.get(timeout=8)

    def awaiting(self, expected):
        actual = self.next()
        assert actual == expected, (expected, actual)
        assert self.child.poll() is None

    def send(self, value="continue"):
        self.child.stdin.write(value + "\n")
        self.child.stdin.flush()

    def done(self, expected=None, code=0):
        line = self.next()
        assert expected is None or line == expected, (expected, line)
        assert self.child.wait(timeout=8) == code, (line, self.child.stderr.read())
        return line

    def crash(self):
        self.child.kill()
        assert self.child.wait(timeout=4) != 0


def data_oracle(path, ids):
    records = path.read_text().splitlines()
    assert len(records) == len(ids), (len(records), len(ids))
    for sequence, (line, expected) in enumerate(zip(records, ids), start=1):
        obj = json.loads(line)
        assert (obj["sequence"], obj["id"], obj["kind"]) == (sequence, expected, "fixture")
        offset = line.index('"data":') + len('"data":')
        _, end = DECODER.raw_decode(line, offset)
        prefix = "\0".join(("semio.event/1", str(sequence), expected, "fixture", ""))
        assert hashlib.sha256((prefix + line[offset:end]).encode()).hexdigest() == obj["checksum"]
    assert not Path(str(path) + ".stage").exists()
    assert not Path(str(path) + ".stage.next").exists()


def path_for(root, name):
    return root / name / "log.jsonl"


def initial(binary, path):
    Actor(binary, "append", path, "before").done("ok before")


def pair(root, first, second, first_phase):
    expected = VECTORS["scenarios"]
    path = path_for(root, "reader")
    initial(second, path)
    writer = Actor(first, "append", path, "pending", SIZE, first_phase)
    writer.awaiting("phase " + first_phase)
    stage = Path(str(path) + ".stage")
    held = (stage.read_bytes(), path.read_bytes())
    reader = Actor(second, "replay", path, pause=VECTORS["waitStep"])
    reader.awaiting(WAIT)
    assert (stage.read_bytes(), path.read_bytes()) == held
    reader.send()
    writer.send()
    writer.done("ok pending")
    reader.done("ok " + ",".join(expected["liveReader"]))
    data_oracle(path, expected["liveReader"])

    path = path_for(root, "writers")
    initial(second, path)
    writer = Actor(first, "append", path, "pending", SIZE, first_phase)
    writer.awaiting("phase " + first_phase)
    next_writer = Actor(second, "append", path, "after", pause=VECTORS["waitStep"])
    next_writer.awaiting(WAIT)
    next_writer.send()
    writer.send()
    writer.done("ok pending")
    next_writer.done("ok after")
    data_oracle(path, expected["secondWriter"])

    path = path_for(root, "cancel")
    initial(second, path)
    writer = Actor(first, "append", path, "pending", SIZE, first_phase)
    writer.awaiting("phase " + first_phase)
    stage = Path(str(path) + ".stage")
    held = (stage.read_bytes(), path.read_bytes())
    waiter = Actor(second, "noop", path, pause=VECTORS["waitStep"])
    waiter.awaiting(WAIT)
    stop = time.monotonic()
    waiter.send("cancel")
    waiter.done("cancelled", 130)
    delay = time.monotonic() - stop
    assert (stage.read_bytes(), path.read_bytes()) == held
    writer.send()
    writer.done("ok pending")
    data_oracle(path, expected["cancelWaiter"])
    print(f"wait cancellation {delay * 1000:.2f} ms", flush=True)


def crash_recovery(root, first, second):
    for name in ("crashedWriter", "crashedFirst"):
        path = path_for(root, name)
        if name == "crashedWriter":
            initial(second, path)
        writer = Actor(first, "append", path, "pending", SIZE, "writing")
        writer.awaiting("phase writing")
        lock = Path(str(path) + SUFFIX)
        identity = lock.stat()
        writer.crash()
        if name == "crashedFirst":
            reader = Actor(second, "replay", path)
            assert reader.done(code=1).startswith("error ")
            assert not path.exists()
        Actor(second, "append", path, "after").done("ok after")
        assert os.path.samestat(identity, lock.stat())
        data_oracle(path, VECTORS["scenarios"][name])


def noop(root, binary):
    path = path_for(root, "no-file")
    Actor(binary, "noop", path).done("ok ")
    assert not path.parent.exists()
    assert Actor(binary, "replay", path).done(code=1).startswith("error ")
    assert not path.parent.exists()
    path.parent.mkdir()
    next_file = Path(str(path) + ".stage.next")
    next_file.write_bytes(b"unfinished stage publication")
    Actor(binary, "noop", path).done("ok ")
    assert sorted(p.name for p in path.parent.iterdir()) == [path.name + SUFFIX]


def aliases(root, first, second):
    path = path_for(root, "hardlink")
    initial(first, path)
    original = path.read_bytes()
    alias = path.with_name("alias.jsonl")
    os.link(path, alias)
    try:
        assert Actor(second, "append", alias, "pending").done(code=1).startswith("error ")
        assert path.read_bytes() == alias.read_bytes() == original
    finally:
        alias.unlink()
    data_oracle(path, ["before"])
    if os.name == "nt":
        return
    alias = root / "parent-alias"
    alias.symlink_to(path.parent, target_is_directory=True)
    writer = Actor(first, "append", path, "pending", SIZE, "staged")
    writer.awaiting("phase staged")
    reader = Actor(second, "replay", alias / path.name, pause=VECTORS["waitStep"])
    reader.awaiting(WAIT)
    reader.send()
    writer.send()
    writer.done("ok pending")
    reader.done("ok before,pending")
    assert os.path.samestat(Path(str(path) + SUFFIX).stat(), (alias / (path.name + SUFFIX)).stat())
    data_oracle(path, ["before", "pending"])


def aliased_lock(root, first, second, *, red_expected=False):
    path = path_for(root, "hardlink-lock")
    initial(first, path)
    writer = Actor(first, "append", path, "pending", SIZE, "staged")
    writer.awaiting("phase staged")
    alias = path.with_name("alias.jsonl")
    alias_lock = Path(str(alias) + SUFFIX)
    os.link(Path(str(path) + SUFFIX), alias_lock)
    try:
        rival = Actor(second, "append", alias, "after", pause=VECTORS["waitStep"])
        if red_expected:
            rival.awaiting(WAIT)
            rival.send("cancel")
            rival.done("cancelled", 130)
            print("Go predecessor reproduced: an aliased lock waited on an unrelated live owner")
        else:
            assert rival.done(code=1).startswith("error ")
            assert not alias.exists()
    finally:
        alias_lock.unlink()
    writer.send()
    writer.done("ok pending")
    data_oracle(path, ["before", "pending"])


def red(root, binary):
    path = path_for(root, "predecessor")
    initial(binary, path)
    writer = Actor(binary, "append", path, "pending", SIZE, "writing")
    writer.awaiting("phase writing")
    reader = Actor(binary, "replay", path)
    reader.done("ok before")
    assert not Path(str(path) + ".stage").exists()
    writer.send()
    writer.done("ok pending")
    try:
        data_oracle(path, VECTORS["scenarios"]["liveReader"])
    except (AssertionError, ValueError):
        print("predecessor reproduced: replay rolled back a live writer and the log became invalid")
    else:
        raise AssertionError("the real predecessor unexpectedly preserved writer ownership")


def main():
    scratch, rust, *rest = sys.argv[2:]
    with tempfile.TemporaryDirectory(prefix="evl-", dir=scratch) as name:
        root = Path(name)
        try:
            if rest == ["--red"]:
                red(root, rust)
                return
            if len(rest) == 2 and rest[1] == "--alias-red":
                aliased_lock(root, rust, rest[0], red_expected=True)
                return
            pair(root / "rr", rust, rust, "writing")
            crash_recovery(root / "rr", rust, rust)
            noop(root / "rr", rust)
            aliases(root / "rr", rust, rust)
            aliased_lock(root / "rr", rust, rust)
            print("Rust/Rust reader, writer, cancellation, crash, missing and orphan recovery passed")
            if rest:
                go, = rest
                pair(root / "rg", rust, go, "writing")
                pair(root / "gr", go, rust, "staged")
                crash_recovery(root / "rg", rust, go)
                noop(root / "rg", go)
                aliases(root / "rg", rust, go)
                aliases(root / "gr", go, rust)
                aliased_lock(root / "rg", rust, go)
                aliased_lock(root / "gr", go, rust)
                print("Rust/Go and Go/Rust share live ownership and recover either log")
        finally:
            for proc in LIVE:
                if proc.poll() is None:
                    proc.kill()
                proc.wait(timeout=4)


if __name__ == "__main__":
    main()
