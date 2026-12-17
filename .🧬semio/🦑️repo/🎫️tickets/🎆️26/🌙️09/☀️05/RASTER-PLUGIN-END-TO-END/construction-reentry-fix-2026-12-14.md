# Construction Re-entry Fix

## Root cause
`settle_original_construction` returned `Ok(true)` after `reset_step`, which clears `complete` but keeps the original Source binding. A caller that ignored the boolean and drove the admission again with the occupied output reached `original_construction_step` and failed with `construction requires its original empty candidate`. `terminal_is_empty` means fully retired, not settled.

## Fix (framework, `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`)
- `OriginalConstructionAdmission::settled_candidate()` identifies the settled-with-retained-binding state: binding set, no authority, source, child, deadline, complete flag or frame custody.
- `original_construction_step` returns `Ready` and `settle_original_construction` returns `true` for an occupied output in that state. The constructor never runs again and the output is untouched, so re-entry is idempotent.
- `admit_original_construction_resumable` now returns the `#[must_use]` enum `OriginalConstructionSettlement { Pending, Settled }` instead of a bool. `admit_original_emission_receipt` returns it too. Only `Settled` entitles a caller to use the candidate.

## Callers updated
- plugin `👷️job/📨️emission/🎟️capture` (signature and tests), `🎮️command/🎟️typed` (explicit `let _=`: the next turn closes the admission), `🧵️instance/📨️dispatch/📥️staging/📤️emit/🎟️original` (`.is_settled()`).
- wgpu native-io source (two sites, `.is_settled()`), construction tests.
- Raster, layout, txt and clipboard-staging callers use `admit_original_construction_settled` or `_resumable_step`, which already return a bool or a status. The idempotent latch protects them without edits. The Raster reserved-import files were not touched.
- `admit_original_construction_settled` keeps its bool, with about 150 call sites. Converting all of them was not done.

## Tests
- Rust: `settled_candidate_that_retains_its_binding_survives_re_entry` in the construction tests. It settles, then re-enters through `_resumable`, `_resumable_step` and `_settled`, with panicking constructors. It asserts the constructor ran once and the output address and value are unchanged.
- Language-agnostic fixture: `settledReentry` in `🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🧫️fixtures/🔣️.json`.

## Verification
The first `cargo check --tests` failed on missing dev-dependencies (`serde_json` in test modules), and `test_rust` waited more than an hour on capacity. The background `repo test-rust` run writes to `🗑️generated/reentry-test.txt`. Results are in the final message.
