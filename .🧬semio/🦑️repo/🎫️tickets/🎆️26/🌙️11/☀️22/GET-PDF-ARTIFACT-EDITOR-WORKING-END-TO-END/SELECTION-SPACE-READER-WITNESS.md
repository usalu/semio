# Independent PDF space witness

`selection-space-reader-witness.py` creates a one-page Helvetica PDF under ticket `🗑️generated/selection-space-witness/space.pdf`. Its authored first showing is `A B `, including interior and trailing U+0020. A second baseline uses separate `(C) Tj`, a 30-unit text move, and `(D) Tj`; no space character is authored between them.

On repo-managed Python with the existing oracle environment, run `20261227T083141973Z-53131-9ysdqz` passed: pypdf ContentStream Tj operands were `[["A B "],["C"],["D"]]`; PyMuPDF `get_texttrace` character strings were `["A B ","CD"]`, and the C-to-D glyph-box gap was approximately 19.892 units. PyMuPDF `get_text()` returned `"A B \nC\nD\n"`, while pypdf `extract_text()` returned `"A B \nC D"`. Thus both independently expose the authored spaces in this fixture, while their inferred geometric separator differs; plain text extraction is not an oracle for provenance or exact selection semantics. The first run assumed separate trace spans for C and D and failed because PyMuPDF joined them; the corrected witness checks characters and geometric gap and passed.

The witness checks one simple Latin Type1 fixture, not arbitrary fonts, bidi, page selection, or the product Rust path. The PDF is generated output and may be regenerated from the retained script. No product file or native compiler was touched.
