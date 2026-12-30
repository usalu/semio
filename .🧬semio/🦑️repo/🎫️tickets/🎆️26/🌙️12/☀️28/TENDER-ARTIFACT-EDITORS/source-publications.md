# Commercial PDF and Layout interoperability

The publication fixture covers GAEB X84 and ÖNORM ONLV source files with mixed VAT, the existing SIA 451 E1S record file, and a CRBX container made by fflate from that same E1S file. English and German examples include accented filenames, parenthesized filenames, leading-zero identifiers, signed amounts, and decimal values with trailing zeros.

PDF.js opened the generated PDFs, extracted their visible project context, scoped terms, headings, and page numbers, and recovered exactly one source file per PDF. Its filename and every byte matched the input. Tender's own generic PDF attachment reader recovered the same file. Each attachment was marked with the PDF Source relationship. Ordinary Tendering import rejected both review formats.

Layout's native JSON parser opened the Layout files. Page dimensions, visible headings, frame bounds, story references, and editable text were checked independently of Tender's reader. Node's base64 decoding and SHA-256 verified the original filename, byte count, and source bytes. Tender's Layout source reader recovered the same bytes after a story edit and rejected a corrupted source envelope. Both publication formats kept a 145-line source value in order across multiple pages.

The six new interoperability tests passed through `repo tools exec node`. The combined publication, workbook, PDF package, and printed exchange run passed all 36 tests. Strict TypeScript checking passed for the new integration test. The tests generate and inspect the artifacts in memory.
