# Repo ingress source boundary

Live generation entry grew to 66,061 bytes and ingress refused it. Generation document and fact-index Brotli pack, open and validation functions were relocated verbatim to existing `generations/📖️documents/🟨️.mjs`; the original entry imports and re-exports all six existing public symbols. Its size after extraction was 62,374 bytes, and the documents sibling 9,014 bytes. No compression, packing, validation or public API semantics were intentionally changed.

The live ingress `repo tools exec --light node` returned `ingress ok`. Focused Bun generation document-size and fact-index suites passed 15 tests with 5,733 assertions. Generation retirement passed both tests with 766 assertions after supplying the required ticket-generated artifact root. The first attempt without that required environment failed at fixture admission, then the corrected invocation passed. No graph, compiler or Cargo run was started.
