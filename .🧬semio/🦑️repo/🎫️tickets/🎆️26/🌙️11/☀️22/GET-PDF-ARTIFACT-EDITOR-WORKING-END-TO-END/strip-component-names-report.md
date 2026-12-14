# Streaming Wasm Stripping

The helper measures rewritten section lengths before emitting data in fixed 64 KiB chunks. It recursively visits component sections 1 and 4 and canonicalizes section lengths as before. Memory is independent of payload size, apart from nesting depth and a bounded statistics map. Long debug names are truncated in statistics; the binary output is unaffected.

The language-neutral hexadecimal fixture contains five cases: ordinary core metadata, nested core modules, noncanonical section length encoding, every scoped custom name, and a nested component in section 4. The Node runner passed all five on 2026-12-13. The full editor artifact was intentionally not processed. An independent Binaryen validation could not run because the repo capacity scheduler reported insufficient free memory; the queued command was cancelled.
