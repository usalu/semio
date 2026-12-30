# Layout standalone admission

Layout now applies the same editable graph validation to an imported JSON file and to the named editable JSON attachment in a PDF. Bare files use the existing 8 MiB native JSON limit. PDF attachment extraction keeps its narrower 2 MiB limit. Missing owned Drawing content triggers a refusal with instructions to use a Layout package. Layout packages continue to load their Drawing members through the package path.

Both retained JSON export and synchronous interchange export reject owned Drawings and enforce the native JSON size limit. The registered JSON composer uses the same standalone interchange functions and preserves strict UTF-8 for binary input.

## Verification

- The language-neutral fixture covers a valid document, a missing story, a document Drawing and a page Drawing.
- The TypeScript verification takes a real Tender Layout export through Layout’s native JSON parser and graph validator with fixture edits applied by the independent `fast-json-patch` library. All four cases passed in repo run `20261229T141135426Z-62384-yqmc7k`.
- Rust tests exercise the standalone writer and reader, the editable PDF reader using an independent PDF attachment builder, and the standalone byte boundary. The Rust files parsed with rustfmt. Execution requires the shared Store source closure.
- The repo’s WASI source scan is blocked by unresolved Store modules `replay_large_source` and `replay_probe`. The Semio Tender release build remains queued for host memory during project graph acquisition. The GitHub Pages directory still contains the original standalone build.

The renderer’s mounted native Layout Open handoff and native Tender PDF export still require implementation and an integrated release check.
