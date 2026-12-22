# Host poll structural cost (static audit)

Status: static read only. No profile, no build, no test could run: the live host (pid 10869) is idle, and `repo cargo check -p semio-plugin-instance-ladders` was refused by capacity admission (needs 1305 MB, 994 MB providable, 3276 MB floor). Both edits below are therefore UNCOMPILED.

## Audited, no structural defect found (all O(1) or O(log n) per poll)
- `StepLedger::retained_grant` / `visible_source_remaining` / `OriginalReturnBudget::remaining`: a few checked subtractions on Copy structs, no clone or scan.
- `StepContext::with_work_loan`: already calls `retained_grant_at` once (the duplicate named in `gis-cold-hydration-profile-followup.md` no longer exists).
- `PagedList::get/leaf/partition_point`: O(height) digit walk.
- `OriginalNativeLease::with_native`: lends `&mut T` through a try_lock, no move.
- `drive_document_archive_slot`: archive owner is already driven in place via `ArtifactFixedRegistry::detach`.
- `ClockStride`: clock reads already amortised.
- Escrow table scans are over fixed 32 rows.

## Changed (uncompiled)
1. `🔌️plugin/🪜️maintenance-ladder/🦀️.rs` `expire_stalled_document_archive_loads`: `remove` + `insert_admitted` of the ~25 KiB `ActiveDocumentArchiveLoad` replaced by `get_mut` in place (same semantics, removes two by-value moves per live load per expiry observation).
2. `🧵️job/🛬️receiving/🎟️source/🏠️native/🦀️.rs` `reserve_native_metadata`: `cx.retained_grant()` computed once instead of twice (called by every native lease return/loan).

## Remaining suspects (unproven, need a same-generation profile)
- The sampled 40% memmove implies GBs copied per poll turn; the by-value candidates are `StepContext`/`StepLedger` returned through `borrow_context_with_delivery_and_failure` -> `.map(|(cx,_)|cx)` -> `with_original_decoder` (3-4 moves per slice at opt0, 29 slices per step), and `OriginalActorContextSlot`/`GuestPoll` sizes. Measure `size_of::<StepContext>()`, `size_of::<GuestPoll<..>>()`, `size_of::<OriginalActorContext<()>>()` first.
- `document_archive_target` scans 64 slots 3-5 times per ladder step; `entries_from(cursor)` (bitmask) would make it O(occupied). Minor.
- 29 host-call slices per hydration step is a protocol count (acknowledgement ladder in `GuestPollSession::acknowledge`/`drive_inner`), not a per-slice cost; cutting it needs a protocol change.
- No complexity-pinning test was added: nothing verifiably quadratic was found.
