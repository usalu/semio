"""📦️ Create genuine PDF picker fixtures clearly below and above the inline command bound."""
import base64
import hashlib
import json
from pathlib import Path
import sys

import pymupdf
from pypdf import PdfReader


def attachment(length):
    return b"".join(hashlib.sha256(index.to_bytes(8, "little")).digest()
                    for index in range((length + 31) // 32))[:length]


def build(path, fixture, row):
    body = attachment(row["attachmentBytes"])
    with pymupdf.open() as document:
        document.set_metadata({"title": fixture["title"]})
        for text in fixture["pages"]:
            document.new_page(width=240, height=180).insert_text((24, 72), text)
        document.embfile_add(fixture["attachment"], body)
        document.save(path, deflate=True)


def inspect(path, fixture, row):
    body = attachment(row["attachmentBytes"])
    raw = path.read_bytes()
    reader = PdfReader(path, strict=True)
    with pymupdf.open(path) as document:
        assert len(document) == len(reader.pages) == len(fixture["pages"])
        assert [page.get_text().strip() for page in document] == fixture["pages"]
        assert [page.extract_text().strip() for page in reader.pages] == fixture["pages"]
        assert list(reader.attachments[fixture["attachment"]]) == [body]
        assert document.embfile_get(fixture["attachment"]) == body
        for page in document:
            assert (page.rect.width, page.rect.height) == (240, 180)

    data_url_bytes = len(fixture["mediaPrefix"].encode("ascii")) + len(base64.b64encode(raw))
    assert (data_url_bytes < fixture["commandBytes"]) == row["payloadFitsBeforeEnvelope"]
    return {
        "name": row["name"], "pages": fixture["pages"],
        "pdfBytes": len(raw), "dataUrlBytes": data_url_bytes,
        "attachmentBytes": len(body), "pdfSha256": hashlib.sha256(raw).hexdigest(),
        "attachmentSha256": hashlib.sha256(body).hexdigest(),
    }


def main():
    directory = Path(__file__).parent
    mode, location = sys.argv[1:]
    output = Path(location)
    output.mkdir(parents=True, exist_ok=True)
    fixture = json.loads((directory / "pdf-typed-pick-bounds-fixtures.json").read_text(encoding="utf-8"))
    results = []
    for row in fixture["cases"]:
        target = output / (row["name"] + ".pdf")
        if mode == "fixture" and not target.exists():
            build(target, fixture, row)
        results.append(inspect(target, fixture, row))
    print(json.dumps(results, ensure_ascii=False))


if __name__ == "__main__":
    main()
