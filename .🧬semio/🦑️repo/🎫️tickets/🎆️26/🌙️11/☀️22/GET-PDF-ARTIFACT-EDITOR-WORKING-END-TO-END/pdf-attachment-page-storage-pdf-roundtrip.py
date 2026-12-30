from contextlib import closing
from io import BytesIO
from pathlib import Path
import json
import sqlite3

import fitz
from pypdf import PdfReader, PdfWriter


HERE = Path(__file__).parent
SCHEMA = (HERE / "pdf-attachment-page-storage.sql").read_text()
VECTORS = json.loads((HERE / "pdf-attachment-page-storage-cases.json").read_text())


def original_pdf(data):
    with fitz.open() as document:
        document.new_page()
        document.embfile_add("evidence.bin", data, filename="evidence.bin")
        return document.tobytes(deflate=True)


def import_into_pages(db, data, cancel_after=None):
    db.execute("BEGIN")
    db.execute("INSERT INTO attachment_body VALUES(7,?,0)", (len(data),))
    for ordinal, start in enumerate(range(0, len(data), 4096)):
        if ordinal == cancel_after:
            db.rollback()
            return False
        db.execute(
            "INSERT INTO attachment_body_page VALUES(7,?,?)",
            (ordinal, memoryview(data)[start:start + 4096]),
        )
    if cancel_after is not None:
        db.rollback()
        return False
    db.execute("UPDATE attachment_body SET sealed=1 WHERE id=7")
    db.execute("INSERT INTO attachment_body_use VALUES('file',1,7)")
    db.execute("INSERT INTO attachment_body_use VALUES('role',3,7)")
    db.commit()
    return True


def exported_pdf(db):
    assembled = bytearray()
    for (page,) in db.execute("SELECT data FROM attachment_body_page WHERE body_id=7 ORDER BY ordinal"):
        assert 0 < len(page) <= 4096
        assembled.extend(page)
    writer = PdfWriter()
    writer.add_blank_page(350, 240)
    writer.add_attachment("evidence.bin", bytes(assembled))
    buffer = BytesIO()
    writer.write(buffer)
    return buffer.getvalue()


for vector in VECTORS:
    data = bytes((index * 31 + 17) & 255 for index in range(vector["bytes"]))
    raw_pdf = original_pdf(data)
    decoded = PdfReader(BytesIO(raw_pdf), strict=True).attachments["evidence.bin"]
    assert decoded == [data]
    with fitz.open(stream=raw_pdf, filetype="pdf") as source:
        assert source.embfile_get("evidence.bin") == data
    with closing(sqlite3.connect(":memory:")) as db:
        db.executescript(SCHEMA)
        published = import_into_pages(db, decoded[0], vector.get("afterPages"))
        assert published != vector["cancelled"]
        if not published:
            for table in ("attachment_body", "attachment_body_page", "attachment_body_use"):
                assert not db.execute(f"SELECT count(*) FROM {table}").fetchone()[0]
            continue
        assert db.execute("SELECT count(DISTINCT body_id),count(*) FROM attachment_body_use").fetchone() == (1, 2)
        result = exported_pdf(db)
        assert PdfReader(BytesIO(result), strict=True).attachments["evidence.bin"] == [data]
        with fitz.open(stream=result, filetype="pdf") as reopened:
            assert reopened.page_count == 1
            assert reopened.embfile_names() == ["evidence.bin"]
            assert reopened.embfile_get("evidence.bin") == data
print(f"SQLite page storage, PyMuPDF and pypdf agreed on {len(VECTORS)} round-trip and cancellation cases")
