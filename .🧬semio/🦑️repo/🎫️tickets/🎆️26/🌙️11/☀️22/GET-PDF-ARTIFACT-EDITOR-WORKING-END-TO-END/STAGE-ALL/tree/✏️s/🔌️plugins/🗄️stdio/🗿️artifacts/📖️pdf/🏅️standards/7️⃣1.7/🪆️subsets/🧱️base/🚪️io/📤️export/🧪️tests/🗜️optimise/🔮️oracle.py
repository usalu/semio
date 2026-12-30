"""Judges optimised copies with PyMuPDF and pypdf: `python 🔮️oracle.py <original> <copy> [password]` exits 1 with the differences."""
import hashlib
import io
import json
import sys

import pymupdf
import pypdf


def seen(path, password):
    document = pymupdf.open(path)
    if document.needs_pass:
        assert document.authenticate(password), "the password does not open the file"
    reader = pypdf.PdfReader(path)
    if reader.is_encrypted:
        assert reader.decrypt(password), "pypdf rejects the password"

    def outline(items):
        return [outline(item) if isinstance(item, list) else [item.title, reader.get_destination_page_number(item)] for item in items]

    return {
        "encrypted": bool(reader.is_encrypted),
        "pages": document.page_count,
        "text": [page.get_text() for page in document],
        "textPypdf": [page.extract_text() for page in reader.pages],
        "pixels": [hashlib.sha256(page.get_pixmap(dpi=110).samples).hexdigest() for page in document],
        "links": [[{key: str(value) for key, value in link.items() if key not in ("xref", "id")} for link in page.get_links()] for page in document],
        "forms": [[[widget.field_name, widget.field_value, str(widget.rect)] for widget in page.widgets() if widget.field_type_string != "Signature"] for page in document],
        "outlines": document.get_toc(),
        "outlinesPypdf": outline(reader.outline),
        "attachments": {name: hashlib.sha256(b"".join(data)).hexdigest() for name, data in reader.attachments.items()},
    }


def judge(original, copy, password=""):
    before, after = seen(original, password), seen(copy, password)
    differences = [key for key in before if before[key] != after[key]]
    sizes = [len(open(path, "rb").read()) for path in (original, copy)]
    if sizes[1] >= sizes[0]:
        differences.append("size")
    return {"sizes": sizes, "differences": differences, "attachments": len(after["attachments"]), "outlines": len(after["outlines"]), "links": sum(map(len, after["links"])), "forms": sum(map(len, after["forms"]))}


if __name__ == "__main__":
    verdict = judge(*sys.argv[1:])
    print(json.dumps(verdict))
    sys.exit(1 if verdict["differences"] else 0)
