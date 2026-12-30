# Editor source admission

The browser descriptor emitter refused `semio-s-artifact-stdio-gltf-editor` at 4,007 active lines against the 4,000 limit on frozen source `57a34f7fb826`. The editor declared the same retained tool IDs twice, once in the retained factory list and once in the document-schema list, whose only differences were six additional snapshot edit IDs and the import ID after the first item.

The document-schema list is now composed at compile time from the retained list and those seven extra IDs, preserving the original order and all IDs. An independent comparison against the frozen source checked all 53 entries in order in run `20261229T184012383Z-99113-78f074`. The changed Rust file passed the ticket syntax parser in `20261229T184050708Z-8713-oegdll`; this does not typecheck const evaluation.

The repository's production `limitsReadCrateV1` and `limitsMeasureCrateV1`, restricted to library entries and checking its configured source sets, reported 3,977 active lines against 4,000 (23 headroom) in run `20261229T184041330Z-7108-g9lc9h`. No useful tests, policy or feature behavior were removed. No native compilation or browser descriptor retry was started here; the coordinator owns the fresh exact-cut retry.
