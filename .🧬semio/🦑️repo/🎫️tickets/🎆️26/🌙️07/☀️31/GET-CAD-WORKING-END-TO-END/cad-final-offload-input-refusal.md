# CAD Final Unit Offload Input Refusal

The active warm Wasm log records `inputs-too-large upload 4466626725` for `semio_hub_cad_component`, then a local warden-governed fallback. The offload action owner constructs a digest-keyed map of unique file, tree, command and action blobs, asks the selected content store which of those digests are missing, then sums only the missing unique blobs. The refusal is 171,659,429 bytes above the 4,294,967,296-byte Wasm offload upload limit. It is not the raw sum of all virtual manifest paths, nor the sum of blobs the queried store reported already present.

The Rust planner takes direct externs and follows recorded dependency metadata, rather than blindly uploading the whole dependency directory. When dependency records are missing, it conservatively includes unresolved candidates; this can include stale files, but the live refusal reports only the aggregate missing byte count and does not retain the selected manifest or per-blob missing response. The repository has an existing native compiler law explaining why an rlib and its rmeta sibling must both ship in at least one real case. Thus this evidence does not establish a safe removable blob, or prove that every missing byte is indispensable. A useful next observation would be an authenticated, source-bound manifest summary recording the missing unique digests, sizes and dependency reasons under the existing owner, followed by a focused compiler proof before removing any input.

No policy, code, cache, live process, or owner was changed and no build was started.

## Bounded upload refusal evidence

The next over-limit offload reports the unique missing byte total, configured limit, number of missing blobs and the three largest digest prefixes with their sizes. The refusal continues through the existing action owner, keyed to its crate and unit identity. Ordering uses size and then digest. Existing local fallback, admission cap, content pin and release behavior remain unchanged. The diagnostic contains no local file paths.

The focused action test supplies both two directory entries for the same large blob and repeated rows from the content store. Its schema-backed fixture and independent SQLite grouping and ordering show that the diagnostic counts a digest only once and excludes objects already held by the store. The regression first observed the previous byte-only message, then passed after the change. All four action tests passed with 25 assertions. The already-running Wasm owner uses its frozen source and retains its earlier byte-only refusal.


The adjacent per-entry oversize suite also passed with the action suite. Combined results were seven tests and 33 assertions, with the exact per-entry boundary and pre-store rejection covered.
