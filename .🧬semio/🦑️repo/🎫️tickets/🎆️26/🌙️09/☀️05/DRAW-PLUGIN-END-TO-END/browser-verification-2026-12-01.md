# Browser verification, 2026-12-01

Ports 6064, 52240 and 55644 refused connections. The retained launcher served Draw at 127.0.0.1:50930 with HMR disabled, but reported source fingerprint 70d6d815ad62 versus staged 5f5ad679b039. An English acceptance attempt reached boot and was deliberately stopped to free capacity for a fresh component build; it provides no pass or failure result.

A fresh prototype component build was started under a 4200 MB capacity grant using the retained Draw component driver. Browser acceptance must be repeated after that build and activation complete.

The fleet build was cancelled while switching to the requested local fallback; the local build is running under the same 4200 MB grant. The IO journey harness now bounds worker and page traces and fault lists to 1000 entries and records worker errors. `repo tools exec --light node -- --check` passes for the harness. No current-source browser acceptance result has been obtained.

## Pinned component diagnostics

Component SHA `0c4cccb9852cefd518a58768ed30978dd5366882ecaf4d59781f9119e4b3b795` built and staged, but source verdict listed four changed files: `🏪️store/👥️presence/👥️presence-store-and-peers-publication/🦀️.rs`, `🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`, `🏪️store/🫧️ephemeral/📤️ephemeral-one-item-publication/🦀️.rs`, and `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs` under `🧰️framework/🛍️products/💻️os/🔨️modules`. The last is the changed retirement body; the preparation receipt path is not listed. The instance was activated with stale-serve override for diagnosis.

Demo to Blank reproducibly failed with `setCamera` input 12 refused `interactive-job.cancelled`. Guest trace on op 896 repeatedly reported `completion retirement step made no progress grant=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 16777216, maximum_release_bytes: 25165824, maximum_depth: 64 } next_demand=Ok(RetirementDemand { copy_bytes: 1193, capacity_bytes: 528, release_bytes: 0, depth: 4 })`; `retiring_untouched=Some(false)`, `retiring_own=true`, `foreign_aliases=0`. This is evidence for this pinned old binary only.

Focused English IO on the same SHA: default PNG export timed out waiting 90 seconds for download; SVG import produced zero red and blue pixels and retained layer count 1. No navigation during either section. A camera cancellation warning was recorded; no more specific IO fault appeared with guest diagnostics off.

The served receipt SHA remained `0c4cccb9852cefd518a58768ed30978dd5366882ecaf4d59781f9119e4b3b795` at the start and end of probing. Focused English keyboard checks passed single nudge, Delete, Backspace, undo and redo; the rapid eight-nudge oracle failed despite eight observed keydowns (360.3 px movement and 2.01 px round-trip residual). German was not run before releasing browser capacity for the incremental build. The blank probe now filters and caps guest diagnostic output, retaining the full grant in a generated text file; both modified probes pass `node --check`.
