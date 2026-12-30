"""🔎 Stream a claimed replica snapshot and capture only scoped rows as evidence."""

import codecs
import hashlib
import io
import json
import os
from pathlib import Path
import signal
import sys

CHUNK = 512 * 1024
MAX_SNAPSHOT = 384 * 1024 * 1024
PROGRESS_STEP = 32 * 1024 * 1024
TICKET = Path(__file__).parent
SNAPSHOT = Path("/Volumes/semio-store/v1/snapshots/g1-server/1798339279667-000000-g1-m22.json")


class Reader:
    def __init__(self, stream, progress, maximum=MAX_SNAPSHOT):
        self.stream = stream
        self.progress = progress
        self.maximum = maximum
        self.text = ""
        self.position = 0
        self.bytes = 0
        self.digest = hashlib.sha256()
        self.decoder = codecs.getincrementaldecoder("utf-8")()
        self.json = json.JSONDecoder()
        self.ended = False

    def fill(self):
        """📥 Read one bounded block and hash every original byte consumed."""
        if self.ended:
            return False
        previous = self.bytes
        data = self.stream.read(min(CHUNK, self.maximum - self.bytes + 1))
        self.bytes += len(data)
        if self.bytes > self.maximum:
            raise ValueError("snapshot byte ceiling exceeded")
        if self.bytes // PROGRESS_STEP > previous // PROGRESS_STEP:
            self.progress(self.bytes)
        self.digest.update(data)
        self.ended = not data
        unread = self.text[self.position:]
        if len(unread) > CHUNK:
            raise ValueError("snapshot token exceeded the bounded decode buffer")
        self.text = unread + self.decoder.decode(data, self.ended)
        self.position = 0
        return not self.ended

    def peek(self):
        """🕵️ Find the next non-whitespace token start or end of the stream."""
        while True:
            while self.position < len(self.text):
                character = self.text[self.position]
                if character not in " \n\t\r":
                    return character
                self.position += 1
            if not self.fill():
                return None

    def expect(self, token):
        """🧷 Consume a structural token or stop at a malformed boundary."""
        if self.peek() != token:
            raise ValueError(f"expected snapshot token {token}")
        self.position += 1

    def value(self):
        """🧩 Decode one small JSON value without materialising the full stream."""
        self.peek()
        while True:
            try:
                value, stop = self.json.raw_decode(self.text, self.position)
            except json.JSONDecodeError:
                if not self.fill():
                    raise
                continue
            if stop == len(self.text) and not self.ended:
                self.fill()
                continue
            self.position = stop
            return value


def members(reader):
    """🔑 Iterate object keys, leaving each value to its caller."""
    reader.expect("{")
    if reader.peek() == "}":
        reader.expect("}")
        return
    while True:
        key = reader.value()
        if not isinstance(key, str):
            raise ValueError("snapshot key is not a string")
        reader.expect(":")
        yield key
        delimiter = reader.peek()
        if delimiter == "}":
            reader.expect("}")
            return
        reader.expect(",")


def scope(stream, targets, progress, reader_factory=Reader, validate_selected=None):
    """🗂️ Collect selected rows and distinguish absent paths from tombstones."""
    reader = reader_factory(stream, progress)
    metadata = {}
    seen = set()
    rows = {}
    row_count = 0
    wanted = {"version", "hlc", "manifest", "cursors"}
    for key in members(reader):
        if key in seen or key not in wanted:
            raise ValueError("unexpected snapshot envelope field")
        seen.add(key)
        if key != "manifest":
            metadata[key] = reader.value()
            continue
        for name in members(reader):
            entry = reader.value()
            row_count += 1
            if name not in targets:
                continue
            if name in rows or not isinstance(entry, dict):
                raise ValueError("ambiguous scoped row")
            if entry.get("operation") not in {"put", "link", "delete"}:
                raise ValueError("unknown scoped operation")
            if validate_selected is not None:
                validate_selected(name,entry)
            rows[name] = entry
    if seen != wanted or reader.peek() is not None or metadata.get("version") != 1:
        raise ValueError("incomplete or unsupported snapshot envelope")
    return {
        "scope": "scoped-claimed-snapshot-rows",
        "sha256": reader.digest.hexdigest(),
        "bytes": reader.bytes,
        "manifestRows": row_count,
        "metadata": metadata,
        "rows": {name: rows.get(name) for name in sorted(targets)},
    }


def identity(record):
    """📌 Capture the filesystem identity and timestamps for one observation."""
    return record.st_dev, record.st_ino, record.st_size, record.st_mtime_ns, record.st_ctime_ns


def fixtures():
    """🧪 Compare scoped stream results with the standard whole-document reader."""
    input_path = TICKET / "snapshot-cut-fixture.json"
    cases = json.loads(input_path.read_text())
    for case in cases:
        wire = case["wire"].encode()
        try:
            actual = scope(io.BytesIO(wire), set(case["targets"]), lambda _: None)
        except ValueError:
            if "rows" in case:
                raise
            continue
        expected = json.loads(wire)
        assert actual["rows"] == case["rows"] == {p: expected["manifest"].get(p) for p in case["targets"]}
        assert actual["manifestRows"] == len(expected["manifest"])
        assert actual["sha256"] == hashlib.sha256(wire).hexdigest()


def expired(*_):
    """⏱️ Bound the read while leaving the store unchanged."""
    raise TimeoutError("snapshot read reached its deadline")


def main():
    """🧭 Emit a historical claim and bytes digest, without a release assertion."""
    fixtures()
    if sys.argv[1:] == ["--fixture"]:
        print("snapshot scope fixtures passed")
        return
    if sys.argv[1:]:
        raise ValueError("unsupported argument")
    observation = json.loads((TICKET / "🗑️generated/checkpoint-42.json").read_bytes())["observation"]
    targets = set(observation["rows"])
    if len(targets) != 42:
        raise ValueError("unexpected scoped target count")
    signal.signal(signal.SIGALRM, expired)
    signal.alarm(48)
    try:
        initial = identity(SNAPSHOT.stat())
        if initial[2] > MAX_SNAPSHOT:
            raise ValueError("snapshot exceeded size ceiling")
        with SNAPSHOT.open("rb", buffering=0) as stream:
            if identity(os.fstat(stream.fileno())) != initial:
                raise ValueError("snapshot changed on open")
            result = scope(stream, targets, lambda total: print(f"Snapshot evidence read {total} bytes", file=sys.stderr, flush=True))
            if identity(os.fstat(stream.fileno())) != initial:
                raise ValueError("snapshot changed while observed")
        if identity(SNAPSHOT.stat()) != initial or result["bytes"] != initial[2]:
            raise ValueError("snapshot changed before observation completed")
    finally:
        signal.alarm(0)
    target = TICKET / "🗑️generated/snapshot-cut-scope.json"
    with target.open("x") as stream:
        json.dump(result, stream, ensure_ascii=False)
    print(json.dumps({key: value for key, value in result.items() if key not in {"rows", "metadata"}}, ensure_ascii=False))
    print("Cursors",len(result["metadata"]["cursors"]),"scoped rows",sum(row is not None for row in result["rows"].values()))


if __name__ == "__main__":
    main()
