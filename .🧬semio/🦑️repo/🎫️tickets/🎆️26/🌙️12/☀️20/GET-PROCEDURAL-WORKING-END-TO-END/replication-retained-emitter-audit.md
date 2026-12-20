# Replication Retained Emitter Failure

The native emitter run `20261220T101602710Z-25481-w4n4pw` failed in `semio-framework-replication-retained` with four unresolved import groups and two associated-type errors following the missing `ListDeltaView`.

- Restored the exact `ListDeltaView` trait insertion in the mutation-diff owner. The live file matched g1-m04's authored file except for that insertion; the peer response SHA-256 was verified as `b8dd24bda4ab1b8783b628e331edd012f2907ebfb388c6af813511b31dc1baa7`. Its row, key, patch and section accessors match the retained consumer.
- Moved the already declared native-decoding-loan dependency from dev-only to production dependencies in the retained manifest, because typed-root imports it in production.
- SharedTypedRoot and diagnostic provider exports are being handled independently by other agents; no changes were made to those providers here.

No Cargo build was started. Compilation and downstream use remain to be verified by the coordinated emitter retry.

## Diagnostic provider recovery

The full retained diagnostic split was present on g1-m16. Its list implementation was already byte-identical to the live tree. I compared the root, parts, tests and manifest against both the live tree and the previously sealed source. The peer split adds the declared list, parts and text modules, their public exports, bounded parts rendering and its real paged-text dependency. The manifest differs by one direct path dependency. I restored the verified cohort with fresh live-byte guards and created the missing text module exclusively (`20261220T103713380Z-50553-uz792j`). The g1-m04 candidate was a different monolithic revision and was left untouched. Updated the external static diagnostic declarations in Energy, IDML, Drawing, Layout and Remodel to pass identical arguments to the provider’s fixed constructor. See [Diagnostic callers](diagnostic-callers-audit.md) and [Drawing and Layout](drawing-layout-diagnostic.md).

## Borrowed address quote

The warm live Hub invocation had opened its Cargo graph before the diagnostic provider gained its paged-text dependency. When it reached the new diagnostic source, rustc correctly reported the stale graph’s missing extern, and independently reported two E0631 errors in the new quote methods. The retained address had already been dereferenced to an optional slice, so I preserved the empty-slice default directly with `unwrap_or_default` at both call sites (`20261220T105007362Z-62116-l3gm7q`). An isolated nightly compilation verified the exact expression and address field type (`20261220T105047331Z-62743-6pcigm`). The latest Hub lock and direct dependency were both verified present before retrying.
