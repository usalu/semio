# Lane SP: snapshot value crates

The library is the spec. Tests were rewritten to the current protocol (`unsafe` traits, `*_into` / `recover_*` cursor protocol, `projection_seed`, `place_into`, `admit_from`, original-effect replies on `drive_reply`). No library behaviour was changed except where listed under "library edits".

| Crate | Errors before | Tests passing after | Notes |
| --- | --- | --- | --- |
| `semio-framework-value-native-schema-engine` | 0 compile errors | 4 / 4 | Already green (peer or lane NO fixed it); no edit. |
| `semio-framework-value-snapshot-read` | 0 compile errors, 5 runtime failures (3 lib, 2 handback) | 45 / 45 (lib 33, captured-retirement 2, cold-erased 2, handback 8) | See "snapshot-read". |
| `semio-framework-value-snapshot-projection` | 96 compile errors in the lib test target | 17 / 17 (lib 14, `immutable_clone` 2, `resident_field` 1) | See "snapshot-projection". |

## snapshot-read

Runtime failures, all from stale expectations of the old protocol or library defects:

- `🪜️staging/🧪️tests/handback.rs`: the three loops ended when the source was "returned"; the library now settles the source later, so they loop until `source_terminal()` is not `Some(false)`.
- `📋️field-clone/🦀️.rs` (library, inline law tests): `original()` consults the projection frame authority; the phase-1 ready quote is `take_output_demand()` instead of a stale zero quote; new `source_ready()` gates source borrows until admission settles. These are library fixes for real defects the laws exposed.
- `♻️retirement` unit test: the quoted birth grant is now per phase.
- `🔒️registry/🌱️birth` test: a fresh empty decoder allocates 6960 bytes on its first turn, so the fixture uses `caller.receipted_decoder(stock())`.

## snapshot-projection

Shared test harness (new): `🧪️tests/effect.rs` (included from the package root as `crate::effect`). It provides `with_effect`, `observed`, `shared`, `source`, `drain`, `close_source`, `funded`, `denials`, `loan`, `cursor::*` / `field::*` drivers on `drive_reply`, `cursor_close` for erased cursors, `place`, and `advance_receipt`. `projection_test_source` and `projection_test_shared` now build on `admit_owned` / `SealedShared::admit_from` inside one thread-local bank. The removed `source_fixture::capture`, `Wallet::work_remaining` and `SealedShared::admit` are gone. `👁️post/🧪️tests/fixture.rs` is the in-crate twin of the native `PostFixture`.

Replaced laws (the old behaviour no longer exists), with the equivalent law of the new API:

- `begin_projection(grant)` birth denial (every axis denied, 0 work, 0 heap) became the seed law: `projection_seed()` is non-allocating (heap 0/0), its size fits `projection_birth_demand().copy_bytes`, and the birth work quote is positive. Birth work is now part of the first field turn.
- Bad receipt (`InvalidReceiptRoot`): the library no longer validates receipts inside `advance`; the funded host does. The test now observes the raw overstated receipt next to the clamped one (`advance_receipt`), asserts it does not fit the grant, and keeps the old custody asserts (cursor not ready, take refused, duplicate alias still outstanding, close drains).
- Shared-original constructor unwind: seeds are documented as non-unwinding, so the panic injection was replaced with the invariant that matters (a transferred field is seeded exactly once; born == freed bytes through the whole tree).
- Unsupported-field law: birth no longer checks support; the refusal is at the quote (`next_demand` returns `UnsupportedOwner`, heap 0/0, seed never runs). The test asserts that.
- `ProjectionOutput::place` denial returning the owner: now `place_into` leaves the owner in its `Option` on every denied axis (work 0, default progress, heap 0/0, pointer and value intact).
- Nested Source admission of a projected output (`admission_borrowed` with a closure): now `projection_test_source(output)`; the identity law is the heap buffer pointer of the lent value, not the stack address of the owner.
- Post fixture: reads, aliases and returns go through the in-crate `PostFixture`; the separate `owner.terminal_is_empty()` check is covered by `into_inner()` (which requires a resident, returnable post).

Fixture and expectation changes (all justified by the library):

- `🧪️tests/🧫️fixtures/🔣️.json`: `normalTurns` 2 -> 3 (binding, root projection, publication are now three turns). Only the Rust test reads it.
- `🎟️work/🧪️tests/🧫️fixtures/🔣️.json`: `bindingCpu` 1 -> 3 (`DUPLICATE_WORK` is 3). The scalar copy is now two turns, `rootCpu` 1 and `captureCpu` 1, which still sums to the oracle `copyCpu` 2 used by the TS test. The advance quote is asserted as an upper bound on actual work (`quote >= work`), because field-level quotes clamp to the selected maximum.
- Field work with a `RefusingProjectionSource`: turns are [birth 1], [bind 3, seed 2, child advance 1], where the child turn keeps the real child work 1 and both independent refusals.
- Derived record: an advance quote may now exceed the selected maximum (the turn is then a no-op with 0 work); the loop stalls on `q == 0 || q > maximum` instead of asserting `q <= maximum`.
- `🧳️record`: `FRONTIER_BYTES` is removed; the per-turn bound is the declared 4096 again (see "Per-turn bound"). The wide-record fixture, schema and Rust macro shrink from 32 to 12 `SealedShared<String>` fields so the record extent (12 x 160 = 1920 bytes; nested 3840) fits the bound.

Library edits made by this lane: `📦️packages/🦀️rust/🦀️.rs` re-exports `RetainedCloneStep` (the `SnapshotProjection` derive names it at the crate root when `crate = "crate"`), and a `📋️field-clone` fix list under snapshot-read above.

## Per-turn bound (coordinator decision: 4096, no widening)

The bound is declared in `🧳️record/🧪️tests/boxed.json` (`maximumBytes: 4096`, const in `boxed.schema.json`) and in `🥒️.feature` ("4096-byte per-turn limit"). The same declarations say how larger extents behave: the `stableOutput` fixture row with `recordBytes: 8192` has `fits: false` and `birthCapacityBytes == recordBytes`, and the feature scenario "Larger inline extents require sufficient admission" requires that the complete extent stays visible and is not silently reduced.

The 5120 bytes were the candidate allocation, `size_of::<WideRecord>()` for 32 fields of 160 bytes. That is one contiguous `Box<MaybeUninit<T>>`, so it cannot be paged across turns: its size is a property of the type, not of the cursor. Paging the frontier is therefore not implementable without breaking the declared extent-visibility law, and I did not change the derive. What the library does honour, and what is now tested:

- `sixty_four_field_record_projects_with_every_turn_within_the_declared_bound`: a 64-field record projects, takes and closes with every quoted copy, capacity and release at most 4096 (turns are priced by the one active field and the record extent, independent of field count).
- `record_extent_beyond_the_bound_stays_visible_and_unfunded_turns_change_nothing`: a record whose inline extent exceeds 4096 quotes the full extent as candidate capacity, and a turn funded with only 4096 changes nothing (default progress, heap 0/0, same quote).
- The wide-record tests keep their 4096 cap with records that fit.

A record with more than 4096 bytes of inline fields (for example 26 or more `SealedShared<String>` fields) cannot be projected under a 4096 turn by design; if that must work, the fields need to be boxed or the bound raised in the declared schema. That is a product decision, not a test change.

The TS test `🧳️record/🧪️tests/🟦️.ts` reads the same fixture and schema (now 12 values); I could not run it under bun here (`bun test ./🟦️.ts` finds no tests because the filename lacks `.test`).

## Open points

- Warnings in the library files (unused imports, unnecessary qualifications) are pre-existing and untouched.

## Verification

All counts above come from system cargo (`--config build.rustc="rustc" --config build.rustc-wrapper=""`, private `CARGO_TARGET_DIR`), including the final 6/6 record-module run after the 4096 change. The mandated repo-cargo re-run of the three crates did not execute: repo refused every launch (exit 75) because the host volume `.cache/b/r/m` is below its critical free-space floor (5.2 GiB, then 7.8 GiB free, 8.0 GiB required), and one earlier attempt hit an unreadable `🏃️process/🧰️tools/🔣️.json`. Its own advice is `repo cache gc`; I did not run it because it prunes the cache shared by the whole fleet. Re-run once space is freed:

`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path <crate>/📦️packages/🦀️rust/Cargo.toml` for `📽️projection`, `📸️snapshot/👁️read` and `🛬️decode/🧳️owned/🧩️record`.
