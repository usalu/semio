from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3
import sys
import tempfile


def expect_refused(db, sql, args=()):
    try:
        db.execute(sql, args)
    except sqlite3.IntegrityError:
        return
    raise AssertionError(sql)


def visible(db):
    return db.execute("SELECT count(*) FROM attachment_body_use").fetchone()[0]


def check(db, reader, case):
    size = case["bytes"]
    db.execute("BEGIN IMMEDIATE")
    db.execute("INSERT INTO attachment_body VALUES(7,?,0)", (size,))
    expect_refused(db, "INSERT INTO attachment_body_use VALUES('file',1,7)")
    expect_refused(db, "INSERT INTO attachment_body VALUES(8,0,1)")
    if size:
        expect_refused(db, "UPDATE attachment_body SET sealed=1 WHERE id=7")
        expect_refused(db, "INSERT INTO attachment_body_page VALUES(7,0,zeroblob(4097))")
    count = (size + 4095) // 4096
    expect_refused(db, "INSERT INTO attachment_body_page VALUES(7,?,zeroblob(1))", (count,))
    written = 0
    for ordinal in range(count):
        if case["cancelled"] and ordinal == case["afterPages"]:
            break
        offset = 4096 * ordinal
        data = bytes((index * 31 + 17) % 256 for index in range(offset, min(offset + 4096, size)))
        db.execute("INSERT INTO attachment_body_page VALUES(7,?,?)", (ordinal, data))
        expect_refused(db, "INSERT INTO attachment_body_page VALUES(7,?,?)", (ordinal, data))
        written += len(data)
    assert visible(reader) == 0
    assert reader.execute("SELECT count(*) FROM attachment_body_page").fetchone()[0] == 0
    if case["cancelled"]:
        db.rollback()
        assert reader.execute("SELECT count(*) FROM attachment_body").fetchone()[0] == 0
        assert reader.execute("SELECT count(*) FROM attachment_body_page").fetchone()[0] == 0
        return dict(bytes=size, cancelled=True, visibleUses=visible(reader), pageLengths=[], sha256=None)
    assert size == written
    db.execute("UPDATE attachment_body SET sealed=1 WHERE id=7")
    db.execute("INSERT INTO attachment_body_use VALUES('file',1,7)")
    db.execute("INSERT INTO attachment_body_use VALUES('role',3,7)")
    expect_refused(db, "UPDATE attachment_body SET byte_count=0 WHERE id=7")
    expect_refused(db, "UPDATE attachment_body_use SET body_id=8")
    if size:
        expect_refused(db, "DELETE FROM attachment_body_page WHERE body_id=7 AND ordinal=0")
    assert visible(reader) == 0
    db.commit()
    assert reader.execute("SELECT count(DISTINCT body_id) FROM attachment_body_use").fetchone()[0] == 1
    digest = hashlib.sha256()
    page_lengths = []
    for (data,) in reader.execute("SELECT data FROM attachment_body_page WHERE body_id=7 ORDER BY ordinal"):
        digest.update(data)
        page_lengths.append(len(data))
    assert visible(reader) == 2
    assert reader.execute("SELECT count(*) FROM attachment_body_page").fetchone()[0] == count
    db.execute("BEGIN IMMEDIATE")
    expect_refused(db, "UPDATE attachment_body SET sealed=2 WHERE id=7")
    db.execute("DELETE FROM attachment_body_use WHERE kind='file' AND owner_id=1")
    expect_refused(db, "UPDATE attachment_body SET sealed=2 WHERE id=7")
    db.execute("DELETE FROM attachment_body_use WHERE kind='role' AND owner_id=3")
    db.execute("UPDATE attachment_body SET sealed=2 WHERE id=7")
    expect_refused(db, "INSERT INTO attachment_body_use VALUES('file',1,7)")
    if count:
        expect_refused(db, "DELETE FROM attachment_body WHERE id=7")
    for remaining in range(count, 0, -1):
        assert db.execute("DELETE FROM attachment_body_page WHERE body_id=7 AND ordinal=?", (remaining - 1,)).rowcount == 1
        assert db.execute("SELECT count(*) FROM attachment_body_page").fetchone()[0] == remaining - 1
    db.execute("DELETE FROM attachment_body WHERE id=7")
    assert db.execute("SELECT count(*) FROM attachment_body").fetchone()[0] == 0
    db.rollback()
    return dict(bytes=size, cancelled=False, visibleUses=visible(reader), pageLengths=page_lengths, sha256=digest.hexdigest())


here = Path(__file__).parent
cases = json.loads((here / "pdf-attachment-page-storage-cases.json").read_text())
schema = (here / "pdf-attachment-page-storage.sql").read_text()
results = []
with tempfile.TemporaryDirectory(dir=sys.argv[1]) as tmp:
    for index, case in enumerate(cases):
        file = Path(tmp) / str(index)
        with closing(sqlite3.connect(file)) as writer, closing(sqlite3.connect(file)) as reader:
            writer.execute("PRAGMA journal_mode=WAL")
            writer.executescript(schema)
            results.append(check(writer, reader, case))
print(json.dumps(results))
