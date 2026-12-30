# PDF crop browser gate and document witness

The bilingual previews group now requires the six ordered crop results and a clean crop console record. It independently recomputes the pending outside and inside pixel differences, checks that the valid drag enables Apply, and binds the first Save, re-export after reopen, and reset export to their observed SHA-256 and length.

The new document reader opens each exported PDF once in pypdf and once in PyMuPDF. Both readers must see the four original media boxes. For a crop, both must agree that page one contains the requested rectangle and the other three pages retain their full boxes. For reset, all four pages must show their original boxes. The dragged rectangle has a 5-point pointer tolerance; reader agreement and untouched boxes have a 0.01-point tolerance.

The previous two-page oracle admitted changes to a later crop, replacement of the first page's media box, a truncated PDF, and reset with a remaining crop on page four. The eight neutral cases reproduce those results using real synthetic PDFs and pass with the new oracle. The bilingual evidence regression covers missing or out-of-order steps, mismatched digest, wrong later-page geometry, divergent readers, incorrect samples and missing console output. The 22-case run before adding the ordering control reproduced 20 false positives; all 24 cases pass with the final controls. Bun transpiled the revised journey. The retained outputs do not contain a matching crop download that can substitute for a fresh browser run.

[Neutral cases](pdf-crop-document-cases.json) · [Dual-reader oracle](pdf-crop-document-oracle.py) · [Browser journey](sweep-batch2.ts)
