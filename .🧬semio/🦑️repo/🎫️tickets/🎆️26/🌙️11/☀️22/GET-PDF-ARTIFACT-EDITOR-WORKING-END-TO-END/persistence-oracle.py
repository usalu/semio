"""📚 Read and render browser Save outputs with strict pypdf and MuPDF."""

import argparse
import re
from pathlib import Path

import pymupdf
import pypdf


AUTHORED_ENVELOPES = {"aes128": (4, 4), "aes256": (5, 6), "rc4-128": (2, 3), "rc4-40": (1, 2)}
AUTHORED_PAGES = ("Doc Fixture Page One", "Doc Fixture Page Two", "Doc Fixture Page Three")


def authored_envelope(path):
    """🔐 Identify the expected document envelope for an authored browser download."""
    result = re.fullmatch(r"(?:en|de)-encrypt-(aes128|aes256|rc4-128|rc4-40|before-removal|removed)(-undone|-redone)?\.pdf", path.name)
    assert result, f"unrecognized authored encryption comparison {path.name}"
    if result[1] == "removed" or result[2] == "-undone":
        return None
    return AUTHORED_ENVELOPES["aes128" if result[1] == "before-removal" else result[1]]


def verify_authored_document(path, reference, rendered):
    """📎 Cross-check attachment bytes, revision, owner credential and page text."""
    envelope = authored_envelope(path)
    assert reference.is_encrypted == (envelope is not None), "unexpected PDF encryption state"
    if envelope is not None:
        encryption = reference.trailer["/Encrypt"]
        assert (encryption["/V"], encryption["/R"]) == envelope, encryption
        assert pypdf.PdfReader(path, strict=True).decrypt("owner") == pypdf.PasswordType.OWNER_PASSWORD
        with pymupdf.open(path) as owner:
            assert owner.authenticate("owner") & 4
    assert len(reference.pages) == rendered.page_count == len(AUTHORED_PAGES)
    assert list(reference.attachments) == rendered.embfile_names() == ["attached.txt"]
    assert reference.attachments["attached.txt"] == [rendered.embfile_get("attached.txt")] == [b"embedded file body"]
    for index, text in enumerate(AUTHORED_PAGES):
        assert text in reference.pages[index].extract_text() and text in rendered[index].get_text(), (index, text)


def verify(path, password, require_encryption, required_text, authored=False):
    """🔍 Confirm the final cross-reference pointer, page tree, and visible page output."""
    data = path.read_bytes()
    assert data.startswith(b"%PDF-"), "missing PDF header"
    ending = re.search(rb"startxref\s+(\d+)\s+%%EOF\s*\Z", data)
    assert ending, "missing final startxref or EOF"
    offset = int(ending[1])
    assert data[offset:].startswith(b"xref") or re.match(rb"\d+ \d+ obj\b", data[offset:]), offset
    reference = pypdf.PdfReader(path, strict=True)
    with pymupdf.open(path) as rendered:
        encrypted = bool(rendered.needs_pass or (rendered.metadata or {}).get("encryption"))
        assert encrypted == reference.is_encrypted, "readers disagree about encryption"
        assert not require_encryption or encrypted, "output lost password protection"
        if reference.is_encrypted:
            assert password is not None, "encrypted output requires a password"
            assert rendered.authenticate("wrong") == 0 and not reference.decrypt("wrong")
            assert rendered.authenticate(password) > 0 and reference.decrypt(password)
        if authored:
            verify_authored_document(path, reference, rendered)
        assert len(reference.pages) == rendered.page_count > 0, "readers disagree about the page count"
        found_text = required_text is None
        for index, pdf_page in enumerate(reference.pages):
            page = rendered[index]
            assert page.rotation == pdf_page.rotation % 360, f"page {index + 1} rotation"
            reference_text = pdf_page.extract_text()
            if required_text and required_text in reference_text and required_text in page.get_text():
                found_text = True
            raster = page.get_pixmap(matrix=pymupdf.Matrix(0.25, 0.25))
            assert raster.width > 0 and raster.height > 0, f"page {index + 1} raster"
        assert found_text, f"both readers must find {required_text!r}"
        return rendered.page_count


def main():
    """📂 Scan only the explicitly selected PDF files and directories."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--password")
    parser.add_argument("--require-encryption", action="store_true")
    parser.add_argument("--required-text")
    parser.add_argument("--authored-encryption", action="store_true")
    parser.add_argument("paths", nargs="+", type=Path)
    args = parser.parse_args()
    files = sorted({file for path in args.paths for file in (path.rglob("*.pdf") if path.is_dir() else [path])})
    assert files, "provide at least one saved PDF"
    failed = 0
    for file in files:
        try:
            password = "user" if args.authored_encryption else args.password
            pages = verify(file, password, args.require_encryption, args.required_text, args.authored_encryption)
        except Exception as error:
            print(f"FAIL {file.parent.name}/{file.name}: {error}")
            failed += 1
        else:
            print(f"PASS {file.parent.name}/{file.name}: {pages} pages")
    print(f"{len(files) - failed}/{len(files)} PDFs read and rendered")
    return bool(failed)


if __name__ == "__main__":
    raise SystemExit(main())
