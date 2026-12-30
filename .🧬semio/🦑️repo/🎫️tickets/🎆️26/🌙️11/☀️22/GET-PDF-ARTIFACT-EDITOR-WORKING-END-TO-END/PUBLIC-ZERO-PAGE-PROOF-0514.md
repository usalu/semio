# Public zero-page PDF and first-page recovery

pypdf and MuPDF agreed that the generated input PDF has zero pages. It is 311 bytes with SHA-256 `c1770c29539e4267a02e8d2257ff36d606f3e72701f923c90ef73fb2b6058b9d` (run `20261228T051316824Z-68434-jxkawh`).

The public editor opened the file normally. The Pages strip said “No pages”, while the navigator said “1 of 0” and the Object inspector displayed “Page 1” with a rotation field. The existing Insert page control recovered the document immediately, and Save produced a 583-byte PDF with one page by both readers, SHA-256 `5a14f36efdb5005a129eee645ab0aa435f347eaa670957ad918e3545b22b5845` (run `20261228T051402845Z-73207-85cpuv`).

The source fix gives the empty navigator a localized zero-page status and the first-page insertion action. The empty inspector keeps document metadata, insertion, PDF merge and document-level review while hiding page editing controls. The bilingual sealed navigation journey now opens the generated empty PDF, requires the correct visible state, adds the first page, and independently checks the saved page count. Both existing public proofs passed the new oracle and the wrong count was refused. The three changed Rust sources parsed and the browser-journey TypeScript syntax passed. The patched browser journey awaits a fresh build.
