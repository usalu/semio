# Original Capture Owner

Mounted the existing `BlobUpload` page owner from the Hub ledgers pair-blobs package. It now exposes incremental `close_step`, `terminal_is_empty` and yielding `close` for a caller to explicitly retire a canceled or disconnected capture. Once retirement starts it refuses further pages and sealing. The original owner remains responsible for the page-backed digest and bounded sequential writes.

A neutral fixture covers cancel before a page, disconnect after a partial page, and abandonment after a complete page. An independent SQLite oracle passed all six checks through `repo test-file`. Native ledgers compilation and owner tests were started separately and their final status is provided in the handoff. No socket route is installed.

The one-job native ledgers test was terminated with exit 143 while compiling dependencies, before the owner crate or tests ran. Rust compilation and the owner tests therefore remain unverified.
