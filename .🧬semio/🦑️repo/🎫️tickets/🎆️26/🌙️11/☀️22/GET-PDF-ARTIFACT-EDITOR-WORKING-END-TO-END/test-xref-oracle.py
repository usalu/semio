"""🧪 Validates cross-reference coverage against independent PDF readers."""
import importlib.util
import json
import pathlib
import sys
import tempfile

import pymupdf
import pypdf

root = pathlib.Path(__file__).parent
repo = root.parents[6]
fixture = repo / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf"
cases = json.loads((root / "xref-oracle-cases.json").read_text())
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("journey_oracle", root / "journey-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)

with tempfile.TemporaryDirectory(dir=generated) as directory:
    for case in cases:
        path = pathlib.Path(directory) / (case["name"] + ".pdf")
        data = fixture.read_bytes()
        if case["change"] in ("whitespace", "bad-offset"):
            data = data.replace(b"trailer\n", b"\ntrailer\n", 1)
        if case["change"] == "bad-offset":
            data = data.replace(b"0000000016 00000 n", b"0000000017 00000 n", 1)
        if case["change"] == "unparsed-table":
            data = data.replace(b"0 9\n", b"0 8\n", 1)
        if case["change"] == "invalid-entry":
            data = data.replace(b"0000000016 00000 n", b"0000000016 00000 z", 1)
        if case["change"] == "stream":
            with pymupdf.open(fixture) as document:
                document.save(path, use_objstms=1, deflate=True)
        else:
            path.write_bytes(data)
        if case["valid"]:
            with pymupdf.open(path) as document:
                assert document.page_count == 2, case
            assert len(pypdf.PdfReader(path, strict=True).pages) == 2, case
        try:
            sections = oracle.xref_offsets(path)
        except AssertionError:
            assert not case["valid"], case
        else:
            assert case["valid"] and sections == case["sections"], (case, sections)
print(f"{len(cases)} xref cases passed")
