# 🔎️ Archive load HydrateParent "starved on items" - 2026-12-14

## Root cause
The host status poll expires a load when `completed` is unchanged for 30 s or 64 polls (`ArchiveStallTracker::observe_poll`). `completed` = settled + fold.0 (hydration progress) + stage + members + decoded. Hydration progress is `fold_completed + record_index` = 1/2 for an empty-history note and stays there through AdmitEnvelope, cursors, BeginEdit, Hydrate*, Retire*, Finish. Those phases do real work (ladder trail `24p` each pass, turn items 21..15, then gate `24S` below the 16-item minimum and the turn ends), but the witness never moves, so slow polls fault the load. `active=false fold_job=none` is normal there; not a lost wakeup.

## Fix
- `🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`: field `hydration_work`; `document_archive_load_completed` takes it (6th arg); `status_with_decoded` adds it to completed and total.
- `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`: hydration `Pending` arm increments it.

## Tests
`progress_laws` (crate semio-plugin-document-media): updated law plus `hydration_steps_advance_completed_while_the_fold_counter_is_frozen`. Run was queued behind capacity at time of writing; result not yet seen. No ladder-level reproduction.

## Rebuild
Host-side crates: `repo run @semio-tech/framework-os-mcp-rs:build`. Note component only if the plugin runtime is guest-compiled.
