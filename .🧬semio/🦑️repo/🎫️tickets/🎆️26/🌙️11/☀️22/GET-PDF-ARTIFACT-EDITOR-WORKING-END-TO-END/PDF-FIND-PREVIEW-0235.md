# Find highlights in draft previews

The 02:35 UTC focused suite passed 519 of 519 checks. The draft renderer now highlights local visible matches without updating the committed document index or announcing document-wide progress. It stops matching each visible text run after the first confirmed hit. The committed index still owns navigation and the aggregate result count.

A language-neutral 96-page fixture and SQLite reference confirmed that the visible draft window touched exactly one page, that a repeated match in the same text run did not add an extra highlight, and that no scan state was published into the committed index. The pinned Rust parser accepted the five affected modules. A package test attempt for Find framing timed out after 300 seconds without a native test receipt. Fresh sealed browser verification remains open.

See [the neutral fixture](find-preview-window-vector.json), [the SQLite oracle](find-preview-window-oracle.py) and [the focused check](find-preview-window.test.mjs).
