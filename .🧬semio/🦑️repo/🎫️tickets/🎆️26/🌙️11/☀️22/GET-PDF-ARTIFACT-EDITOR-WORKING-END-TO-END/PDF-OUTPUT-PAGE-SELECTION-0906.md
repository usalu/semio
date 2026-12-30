# PDF print and export page selection

The page-command normalizer previously treated a nonblank unparseable optional page number as absent. Both Print and Export interpret absence as a request for the entire document. The shared output argument reader now rejects malformed nonblank page numbers, and the print replay and export worker both use the same normalized request reader. That reader also rejects a malformed replay number where absence or `null` previously meant all pages. An explicit valid page range still takes priority.

The language-neutral fixture covers an omitted or blank page, a valid single page, an explicit plus, invalid fractional, negative, nonnumeric, overflowing, zero and out-of-document pages, and range priority. Four further cases cover a structured page value, alternate range shapes, duplicate authority and a nonobject command. The independent SQLite model reproduced seven would-select-all cases under the prior normalization and passed all 16 with the corrected rule. The product test exercises authored Print and Export actions and malformed replay inputs. Pinned Rust parsed the mounted source and test modules and accepted the extracted real argument and replay helpers in an in-memory type query.

No printer was used. Full Rust tests, generated output, and browser validation remain pending on the current release.

[Independent selection oracle](pdf-output-selection-oracle.py)
