# 📦️ Saving with the head and reopening without replay (28 December)

## Cause
Opening handed the archive to the program under the 8 MiB ceiling of ordinary commands. The capture therefore dropped the saved head (`document_archive_bounded`), and the reopen replayed the whole history. A history above 8 MiB alone was refused as too large (by code reading).

## Changed (R and P; same design and names as L already had)
- Separate ceiling `DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES` for command kinds 32 (load), 43 (merge), 52 (copy). Ordinary commands and UI patches keep 8 MiB.
- Capture, document extent and folder-reopen intake are bounded by `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (80 MiB, the existing format bound). The head stays bound to the history frontier as before; no history is dropped.
- Shell: `SAVED_DOCUMENT_MAXIMUM_BYTES_V1` is 80 MiB. A larger document keeps the earlier save and shows the existing too-large text.
- Stopped or abandoned openings: a Restore or Copy load now cancels every other held load and retires the one in its slot, so New, Open and Try again work (`supersede_document_archive_loads`).
- Watchdog: an archive load whose completed count advances counts as progress for the operation drain.
- Opening text: percentage where a total is known, otherwise plain words.
- "Edited meanwhile" guard in P: the merge-instead-of-load line was removed again, with its law. The opening cover already blocks editing, a merge would not use the saved head, and a change published by the program itself would have detached the saved document. The `edited` flag stays. L and R's own shell still have the line.
- L additionally: the same supersede, watchdog and text hunks, and kind 52 added to the ceiling.

## Replay cost (item 5)
Not fixed. By reading code (`📓️28-fresh-replay-copy-estimate.md`), every forward operation clones the whole snapshot including its content bytes (`apply_diff_cold` calls `base.clone()`). Removing that needs a shared content projection with funded retirement; it was not attempted. A save carries the head up to 80 MiB, and the store renews a head after a bounded number of later edits, so replay is only left for documents saved before this change and for states without a head (open transaction, pinned checkpoint, pending reprojection, supersession).

## Vector and tests
`🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🗃️archive.json`, checked by the Rust law `whatever_may_be_saved_can_be_sent_for_loading` and by a Bun check of the TypeScript page limit. Native law `retained_window_input_document_archive_open_after_a_cancelled_or_abandoned_load_is_admitted`.

## State at hand-over
- R compile: not by a finished check of my own. The test build of another agent from R after these changes (`🗑️generated/28/ship-features/build.log`, 0 errors) has compiled every changed Rust crate, including `runtime-exchange`, `instance-dispatch`, `instance-app` and `reactor-turn`. My own `cargo check` found one missing re-export in `framework/📦️packages/🦀️rust` (fixed) and was then withdrawn from the lock queue.
- Not run: both new Rust tests, every other native test, the tsc typecheck (out of memory), the P component test of the opening cover, any browser run. L is not compiled.
- Run: Bun `browser-documents` 10/10 (P), Bun check of the vector against the shard page limit 1/1 in R and in P, Bun syntax build of the seven changed P TypeScript files.
- Expected reopen (estimate, not measured): no history replay for a document saved with its head. Time is then the folder transfer, one 4 KiB page per exchange (about 3,100 for 12.5 MB), plus history decode and head hydration. A document saved without head before this change still replays for minutes; it is now not stopped by the drain watchdog while the load count advances.

## Reopen speed (28 December, evening)

### Measured before (`📜️reopen-profile.mjs`, 51810, sample-photo reconstruction, about 12.5 MB, load average 20 to 26)
Three reloads until the cover left: 24.8, 26.5, 25.9 s.

| Phase | Time |
|---|---|
| App start until the cover shows | 2.6 to 3.4 s |
| Transfer in 4 KiB pages | 14 to 16 s |
| Verify and publish | 1.5 s |
| Load (25 polls) | 5 to 5.5 s |

CDP profile of the transfer: the main thread was busy for about half of the reopen (one React commit with layout reads per page, because progress was reported per page); the worker was mostly idle.

### Changed
- One request carries up to 61,440 bytes (`DOCUMENT_ARCHIVE_CROSSING_BYTES`); the guest feeds its unchanged 4 KiB intake in a loop within the same turn, so SHA-256, bounds and refusals are as before. About 214 exchanges instead of about 3,100.
- Transfer progress is reported once per percent.
- The guest's input decode slice grows with inputs above 16 KB (half a microsecond per byte, 30 ms at 61 KB). Without this a slow decode would refuse the input, which the bridge treats as fatal.
- R and L: wire, intake loop, slice. P and L: shell and TypeScript wire.

**The new shell needs the new component.** An old component refuses pages above 4 KiB.

### Checked
- `cargo check` of `semio-plugin-reactor-lifecycle`, `semio-plugin-reactor-context`, `semio-os-channel-archive-ingress` in R: finished without errors.
- `semio-os-channel-archive-ingress` tests: 5 pass, 1 fails on a fixture file that is not found (`folder_document_identity_...`, not touched by this change). New law `a_page_carries_up_to_the_crossing_extent` passes.
- Bun: wire law 2/2 (R), 4/4 (L); a P transfer of 13 MB with mock ports sends 214 pages and at most 101 progress reports.

### Not measured
No reload with the new code: it needs the rebuilt component. The 61 KB input admission in the browser is therefore untested; a failure would show as `original-turn.input-refused` on the first reload.
Estimate: transfer 1 to 2 s instead of 14 to 16 s for the photo document, so about 9 to 12 s under the measured load and perhaps 8 to 10 s on a quiet machine. The 85 MB document needs about 1,400 exchanges instead of 21,000; estimate 20 to 30 s. The 8 s goal is probably not met: load (5 s) and app start (3 s) remain and were not changed.

## Speed change reverted (29 December, about 00:00)

Candidate-6 (`http://127.0.0.1:51806/`) failed to reopen: the coordinator's run gave up after 124 s without a console error. In my reloads the opening cover showed no progress value for up to 25 s, so no 61,440-byte page had been acknowledged. The exact refusal or stall in the component was not found, and the browser kept being closed from outside after about 20 s, which cut the diagnosis short. My estimate of the gain and the assumption that the grant pays such a page were wrong to rely on without a browser proof.

R, P and L are back on the 4 KiB transfer: page size, guest intake loop, input decode slice, progress per page, wire export and tests. The progress-per-percent reduction was removed too; it was never shown to work on its own. Bun wire tests: 2/2 (R), 4/4 (L); the reverted Rust files parse; no compile check after the revert (the lock was held by another test build).
