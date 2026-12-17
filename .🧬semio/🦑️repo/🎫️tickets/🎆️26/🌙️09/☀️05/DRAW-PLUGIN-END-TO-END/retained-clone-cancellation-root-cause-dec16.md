# Retained-Clone Cancellation Failures: Root Cause and Fix (2026-12-16)

## 1. `resident_record`: foreign-bank `copy_into` succeeded (2 tests)

Tests: `native_large_array_placement_cancels_partial_prefix`, `native_large_array_placement_retains_real_prefix_and_source` (`📽️projection/🧪️tests/record.rs:55`).

Root cause (engine regression): `OriginalWorkBindingIdentity::admits_between_actions` and `follow_between_actions` (`🎟️control/🧬️contract/🎟️work-action/🫴️borrow/🦀️.rs`) were introduced in commit `5db034ffe534` so a resident holder between actions re-binds to the live host turn, because every host turn opens its own Source dispatch. The guard was only `effect.work_source_turn().is_some()`. That admits an effect of ANY Source, including a foreign bank's. `NativeArrayFieldPlacement::authenticate` (and every other holder using the helper) therefore accepted a foreign bank. The law in `record.rs` (and `record.json`) is that a foreign bank is refused.

The Source turn identity carries `issuer()`, "the same across every dispatch it issues" (`🎟️control/🧬️contract/🎟️source-turn/🦀️.rs`). Following a new turn is legitimate only for the same issuer.

Fix: new private helper `same_source_issuer` on `OriginalWorkBindingIdentity`; both `admits_between_actions` and `follow_between_actions` now require the effect's Source issuer to equal the bound one (a binding with no Source still adopts, as before). The law is unchanged.

## 2. `original-paged-clone`: release 17686 > 4096 (1 test)

Test: `retained_paged_list_cancellation_preserves_source_and_retires_partial_pages` (`🧬️retained-clone/📋️paged-list/🧪️tests/🔬️unit/public.rs`).

Measured: close turn 5 releases `17686` bytes in one item (page allocation plus element heap).

Root cause (outdated test, not an engine bug): the fixture field is `cancellationAfterEntries = 173`, but the test counted advance TURNS. Before today's frontier rewrite one turn placed about one entry. With the cursor-stack frontier an entry costs several turns, so 173 turns leave only a handful of entries (at most `COLD_ELEMENT_SCAN` = 16). Such a small partial list is, by the standing cold-close law (`COLD_RELEASE_CEILING_BYTES` = 65536, unchanged since 31ba7e906843; fixture law "a small paged list of cold elements retires in one item"), released in ONE exact-quoted item, which legitimately exceeds one page. The test therefore no longer exercised "retires partial pages".

Fix: `PagedListCloneEngine::placed_entries()` (new public accessor, `🧬️retained-clone/📋️paged-list/⚙️engine/🦀️.rs`) reports entries placed in the partial clone; the test loops until `placed_entries() >= cancellationAfterEntries` (with a 100000-turn bound). The 4096 release law is unchanged and now holds for the partial list, which spans several pages.

## Result

`semio-framework-value-clone-source-testing` and `semio-framework-value-retained-clone`: all targets pass, 0 failed (log `🗑️generated/cancel-fix.txt`, exit 0).
