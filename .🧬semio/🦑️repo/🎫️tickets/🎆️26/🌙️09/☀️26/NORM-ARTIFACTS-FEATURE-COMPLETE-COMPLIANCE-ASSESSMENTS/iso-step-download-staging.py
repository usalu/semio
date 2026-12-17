"""🧪 Prototype the STEP-to-segmented handoff with independent SQLite byte checks."""
from pathlib import Path
import hashlib
import json
import sqlite3

ROOT = Path(__file__).parent
SPEC = json.loads((ROOT / "iso-step-download-staging.json").read_text())
PAGE, COPY, LIMIT = SPEC["chunkBytes"], SPEC["copyBytesPerTurn"], SPEC["maxOutputBytes"]

class Handoff:
    def __init__(self, source):
        self.source = source
        self.offset = 0
        self.page = bytearray()
        self.pages = []
        self.sealed = False
        self.published = False
        self.cancelled = False
        self.released = 0

    def turn(self, copy, allow_push=True):
        if self.cancelled or self.sealed or not 0 < len(self.source) <= LIMIT:
            return False
        if self.page and (len(self.page) == PAGE or self.offset == len(self.source)):
            if not allow_push:
                return False
            self.pages.append(bytes(self.page))
            self.page.clear()
            return True
        if self.offset == len(self.source):
            self.sealed = True
            return True
        n = min(COPY, copy, PAGE - len(self.page), len(self.source) - self.offset)
        if not n:
            return False
        self.page.extend(self.source[self.offset:self.offset+n])
        self.offset += n
        return True

    def cancel(self):
        self.cancelled = True
        self.page.clear()
        self.pages.clear()

    def release_source(self, loan):
        size = len(self.source)
        if loan < size:
            return False
        self.source = b""
        self.released += size
        return True

    def publish(self):
        assert self.sealed and not self.cancelled and not self.source
        self.published = True

def source(case):
    if "input" in case:
        data = (ROOT / "🗑️generated" / case["input"]).read_bytes()
        assert hashlib.sha256(data).hexdigest() == case["sha256"]
        return data
    return bytes(i % 251 for i in range(case["size"]))

def run(case):
    data = source(case)
    assert len(data) == case["size"]
    handoff = Handoff(data)
    if case["outcome"] == "refused":
        assert not handoff.turn(COPY) and not handoff.published
        return
    assert not handoff.turn(0) and handoff.offset == 0
    denied_push = False
    for _ in range(100000):
        if handoff.sealed:
            break
        if handoff.page and (len(handoff.page) == PAGE or handoff.offset == len(data)) and not denied_push:
            before = (handoff.offset, bytes(handoff.page), len(handoff.pages))
            assert not handoff.turn(COPY, False)
            assert before == (handoff.offset, bytes(handoff.page), len(handoff.pages))
            denied_push = True
        assert handoff.turn(COPY)
        if case.get("cancelAfterPages") == len(handoff.pages):
            handoff.cancel()
            assert not handoff.release_source(0) and handoff.source == data
            assert handoff.release_source(len(data)) and handoff.released == len(data)
            assert not handoff.published and not handoff.pages and not handoff.source
            return
    assert handoff.sealed and denied_push
    db = sqlite3.connect(":memory:")
    db.execute("create table page (ordinal integer primary key, bytes blob not null)")
    db.executemany("insert into page values (?,?)", enumerate(handoff.pages))
    count, total, biggest, encoded = db.execute("select count(*), coalesce(sum(length(bytes)),0), coalesce(max(length(bytes)),0), group_concat(hex(bytes),'') from (select bytes from page order by ordinal)").fetchone()
    assert count == (len(data)+PAGE-1)//PAGE and total == len(data) and biggest <= PAGE
    assert encoded == data.hex().upper()
    assert not handoff.release_source(0) and handoff.source == data
    assert handoff.release_source(len(data)) and handoff.released == len(data)
    handoff.publish()
    assert handoff.published and not handoff.source

for case in SPEC["cases"]:
    run(case)
    print(case["name"], case["outcome"])
