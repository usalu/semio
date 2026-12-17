# Acceptance Support Readiness 1215

The fresh browser route is documented in `verification-readiness-1215.md`: launch `SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype` and pass its printed origin as `PDF_PANE_URL` to the default journey under a 2048 MB capacity grant. The journey and independent oracle require a running editor and fresh output.

The acceptance-coverage, acceptance-native and acceptance-cut test files were submitted through `repo test-file`; all three were queued by the host memory warden and cancelled to leave capacity for the editor build. The capacity status recorded a guard hold and 512 MB test grants queued behind graph and install work. No test result is claimed.

`journey-oracle.py all` checks the PDF files present, requiring only one; it does not assert an expected output inventory. The acceptance verdicts must establish output completeness separately. Its cross-reference table regex matched the existing two-page fixture, but returned zero matches when an extra blank line was inserted before `trailer`, while leaving the original startxref and object offsets intact. This is a demonstrated regex limitation, not yet a third-party-reader reproduction or a fresh browser failure; an xref stream also legitimately reports zero table sections.

## Xref oracle regression

`journey-oracle.py` now recognizes whitespace before classic trailers and refuses an unrecognized terminal classic table. `xref-oracle-cases.json` and `test-xref-oracle.py` exercise valid classic and whitespace tables, invalid offsets and table entries, subsection count mismatches, and a generated xref-stream-only PDF. Both PyMuPDF and strict pypdf independently open every valid case. The managed `repo tools exec --light uv` request waited on memory admission and was cancelled; the same pinned `pymupdf==1.26.7` dependency set ran via offline local uv, with all six cases passing. Before the fix the valid whitespace case failed with zero sections.
