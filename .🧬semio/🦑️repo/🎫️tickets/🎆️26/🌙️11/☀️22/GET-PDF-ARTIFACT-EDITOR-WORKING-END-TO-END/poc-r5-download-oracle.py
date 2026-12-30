"""📄️ Revalidate the retained browser downloads from the sealed PDF PoC."""
import hashlib
import json
import re
import sys
from pathlib import Path

import pymupdf
from pypdf import PdfReader


def check(path, numbered):
    with pymupdf.open(path) as first:
        second = PdfReader(path, strict=True)
        assert len(first) == len(second.pages) == 200, (path, len(first), len(second.pages))
        for index, (first_page, second_page) in enumerate(zip(first, second.pages, strict=True), 1):
            sheet, stamp = f"Sheet {index}", f"{index} / 200"
            for reader, text in (("MuPDF", first_page.get_text()), ("pypdf", second_page.extract_text())):
                lines = text.splitlines()
                assert sheet in lines and (not numbered or stamp in lines), (path.name, reader, index, lines[:6])
    return {"file": str(path), "sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "pages": 200, "numbered": numbered}


def check_append(original, written):
    old_size = len(original)
    assert written.startswith(original), "Incremental Save changed the input bytes"
    previous = int(re.findall(rb"startxref\s*(\d+)", original)[-1])
    start = int(re.findall(rb"startxref\s*(\d+)", written)[-1])
    assert start >= old_size and written.startswith(b"xref\n", start)
    table, trailer = written[start:].split(b"trailer", 1)
    assert int(re.search(rb"/Prev\s+(\d+)", trailer)[1]) == previous
    lines = iter(table.splitlines()[1:])
    seen = set()
    for subsection in lines:
        first, length = map(int, subsection.split())
        for object_id in range(first, first + length):
            entry = re.fullmatch(rb"(\d{10}) (\d{5}) ([nf]) *", next(lines))
            assert entry and object_id not in seen, (object_id, entry)
            seen.add(object_id)
            if entry[3] == b"n":
                offset, generation = int(entry[1]), int(entry[2])
                heading = f"{object_id} {generation} obj".encode()
                assert old_size <= offset < start and written.startswith(heading, offset), (object_id, offset)
    assert seen, "The appended table had no entries"
    return {"unchangedInputBytes": old_size, "verifiedCrossReferences": len(seen), "previousStartxref": previous}


root = Path(sys.argv[1])
files = [check(root / kind / f"wide-{phase}-reload.pdf", kind == "save-stamped")
         for kind in ("save-plain", "save-stamped") for phase in ("before", "after")]
append = check_append((root / "fixtures" / "wide-edit" / "pages-200.pdf").read_bytes(),
                      (root / "save-stamped" / "wide-before-reload.pdf").read_bytes())
print(json.dumps({"readers": ["MuPDF", "pypdf"], "downloads": files, "incremental": append}, ensure_ascii=False))
