# Retained-clone test rot A (2026-12-15)

## Status
- retained-clone-integration: **9 passed** (verified).
- retained-clone (contract) lib: compiles; first run 22 passed, 2 failed (toy-harness expectations); fixed, **rerun not verified** (blocked, see below).
- dynamic-clone-tests: ported, **not compiled yet** (blocked).
- semio-os-store-tests-01 --lib regression: **not run** (blocked).
- Blocker: `🧰️framework/Cargo.toml` (uncommitted, foreign edit) lists workspace member `🔨️modules/🌱️value/♻️retirement/🛤️frontier/📦️packages/🦀️rust` whose directory does not exist, so every cargo call fails with "failed to load manifest for workspace member" (about 50 min observed). Not mine; not touched.

## Changes (under `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/`)
1. `🧬️contract/🧭️frontier/🦀️.rs` tests only (API and design untouched, no unsafe):
   - The `peek` closure returned a closure over `&mut dyn FnMut(&dyn RetainedFrame)`; inference gave it non-higher-ranked lifetimes ("lifetime may not live long enough"). Replaced by a named helper `peeker(&Toy)->impl Fn(..)+'_`.
   - `settle_pushes_and_pops...` and `pending_turn_is_resumed...` assumed the settle examines a frame other than the parent of the top frame (setting `flags[0]` or `flags[1]` only). By the one-structural-step law only the top's parent is examined; real parents above a live child cannot change. Tests now flip `flags[3,2,1,0]` and `flags[2],flags[1]` respectively, so the same depth assertions (1 and 2) hold. Justified: harness misuse, not an engine change.
2. `🌱️dynamic/🧪️tests/protocol.rs`: dropped the dead `use crate::retained_clone::effect`; the stall diagnostic no longer reads private `state.phase/child` (prints `ready()` only).
   `🌱️dynamic/🧪️tests/private.rs`: the private `state.source.is_some()` probe is replaced by a public snapshot (`output_ready`, `close_started`, `requires_original_birth`, `requires_original_control`, `terminal_is_empty`) compared before and after each denied turn; source-binding preservation is additionally covered by the existing quote-equality assertion in `advance_original`. No internals re-exposed.
3. `🔮️demands/🧪️tests/🦀️.rs` ported to the effect-bank helpers (`effect::admit/advance/take/begin_close/close_step/driven`); `advance_demands` gets `effect::CPU` as work ceiling; denial now checks `failure.primary().kind==DepthLimit`; the intent (exact quotes, denied turns are free and keep the frontier, Serde equality, every cancellation cut, zero-leak close) is unchanged. `🧪️tests/🌐️integration/🦀️.rs` mounts the shared `⏱️effect` helper module and imports `retained_clone::*` for it.
