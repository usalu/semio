"""🕵️ Inspect generated PDF redaction fixtures for extractable or indirectly retained marker text."""
import argparse
import json
from pathlib import Path
import re

import pymupdf
from pypdf import PdfReader
from pypdf.generic import IndirectObject, StreamObject

PDF_HEX = re.compile(rb"<([\da-fA-F\s]+)>")
UTF_FORMS = ("utf-8", "utf-16-be", "utf-16-le")


def inspect(path, marker):
    """🔍️ Read text and every indexed indirect stream with two independent PDF libraries."""
    encoded = tuple(marker.encode(encoding) for encoding in UTF_FORMS)

    def has_marker(body):
        if any(value in body for value in encoded):
            return True
        return any(any(value.hex().encode() in b"".join(word.split()).lower() for value in encoded)
                   for word in PDF_HEX.findall(body))

    raw = Path(path).read_bytes()
    with pymupdf.open(path) as document:
        mu_text = [idx + 1 for idx, page in enumerate(document) if marker in page.get_text()]
        mu_objects = [idx for idx in range(1, document.xref_length()) if
                      has_marker(document.xref_object(idx, compressed=False).encode("utf-8")) or
                      (document.xref_is_stream(idx) and has_marker(document.xref_stream(idx) or b""))]
    pdf = PdfReader(path, strict=True)
    py_text = [idx + 1 for idx, page in enumerate(pdf.pages) if marker in page.extract_text()]
    indirect = {(generation, number) for generation, objects in pdf.xref.items() for number in objects if number}
    indirect.update((0, number) for number in pdf.xref_objStm)
    py_objects = []
    for generation, number in sorted(indirect):
        value = pdf.get_object(IndirectObject(number, generation, pdf))
        if has_marker(str(value).encode("utf-8")) or (isinstance(value, StreamObject) and has_marker(value.get_data())):
            py_objects.append(number)
    return {
        "mupdf": {"pages": mu_text, "objects": mu_objects}, "pypdf": {"pages": py_text, "objects": py_objects},
        "raw": has_marker(raw), "incremental": pdf.trailer.get("/Prev") is not None,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original")
    parser.add_argument("redacted")
    parser.add_argument("marker")
    args = parser.parse_args()
    original = inspect(args.original, args.marker)
    redacted = inspect(args.redacted, args.marker)
    print(json.dumps({"positiveControl": original, "redacted": redacted}))
    positive = all(original[reader]["pages"] and original[reader]["objects"] for reader in ("mupdf", "pypdf"))
    clean = all(not redacted[reader]["pages"] and not redacted[reader]["objects"] for reader in ("mupdf", "pypdf"))
    if not positive or not clean or redacted["raw"] or redacted["incremental"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
