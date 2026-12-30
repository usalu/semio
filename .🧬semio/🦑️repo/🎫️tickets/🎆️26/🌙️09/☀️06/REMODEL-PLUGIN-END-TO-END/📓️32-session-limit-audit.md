# 🧵️ Reconstruction-session compile-unit audit

## Finding

A focused read-only `repo --language=en limits <reconstruction-session> --json` reports the host **test** compile unit at 5,548 lines (limit 4,000) and 319,912 source bytes (limit 262,144), across 33 files. This is the library test compile unit rooted at `📦️packages/🦀️rust/🦀️.rs`, not an assertion that the non-test library has the same size. At least 1,548 lines and 57,768 bytes must leave that compile unit before accounting for new root/import lines. No compiler was run in this audit.

## Candidate A: contract, progress, and run-ending package

Make a production Cargo library whose natural domain root is `🧭️run-contract`, with these existing modules and their co-located tests:

- `🧭️run-contract/🦀️.rs`: 478 lines, 28,590 bytes.
- `📈️run-progress/🦀️.rs` and `🧪️tests/📈️run-progress/🦀️.rs`: 80 lines, 3,636 bytes.
- `📣️run-ending/🦀️.rs` and `📣️run-ending/🧪️tests/🔬️unit/🦀️.rs`: 141 lines, 7,826 bytes.

Total: 699 lines and 40,052 bytes as measured from the five physical Rust files. The progress test only needs its public progress functions and `ReconstructionRunStage`; run-ending uses `ReconstructionRunReason` plus framework, reconstruction and editor-kit types. They can remain ordinary unit tests in the new owning library, preserving access to private implementation and their relative fixture paths. `run-contract` imports `super::*`; its new root must supply explicit domain imports. Its runtime bounds currently marked `pub(super)` are used by the session and product preparation: expose a deliberate production runtime contract or move the job-only constants back to the session. This is not a request for a public test-only accessor.

The definition/trace-label/checkpoint tests at `🧪️tests/🔬️unit/🦀️.rs:459`–522 can also be moved to a normal integration test in this package if checkpoint remains available through the production session/contract API. They are small, so this is optional and should not be counted toward the estimate below without checking the dependency direction.

## Candidate B: product preparation and outbox package

Make a second production Cargo library for `🎁️products-and-outbox`, depending on the new contract package and its current framework/model/reconstruction dependencies. Move these existing files together:

- `🎁️products-and-outbox/🦀️.rs`: 783 lines, 41,162 bytes.
- `🎁️products-and-outbox/🎯️.rs`: 71 lines, 3,048 bytes.
- `🎁️products-and-outbox/🧪️tests/📦️mesh-publication/🦀️.rs`: 115 lines, 7,214 bytes.

Total: 969 lines and 51,424 bytes. The mesh publication and point-quality tests stay *inside the product package* alongside `MeshEncoding`, `ContentLeaves`, and point-reduction internals; they do not require new public test-only APIs. The production boundary must expose only what `🏃️run-job/🦀️.rs` actually uses: `ProductPreparation::new/advance`, its frame-note input, `ProductYield`, `Outbox` lifecycle and its phase/outcome/retirement operations. Prefer a constructor argument for frame notes and a coherent publication facade over exposing every field. The unit test driver currently reads `job.outbox.kind` at lines 334 and 1093; retain its observable assertion through a real production publication-status API or rewrite the test against public job outcomes. Do not expose `kind` solely for tests. The product module depends on the contract reason and runtime bounds, but a source scan found no dependency on `ReconstructionRunJob`, `RunPhase`, frame ingestion, provisional view, or session checkpoint, so the proposed direction is session → product → contract, without a session cycle. This is a source audit, not a compiled dependency proof.

## Expected envelope and caveats

Removing A and B from the session test unit subtracts approximately 1,668 physical source lines and 91,476 bytes. Starting from the reported totals, this estimates **3,880 lines / 228,436 bytes**, before new session imports, module roots, any code movement within files, and updated targets. The line margin is only 120; rerun `repo limits` on each resulting target after the split and size additional roots/imports before claiming success. The new packages' own unit-test closures must also be checked. Add workspace membership/dependencies and regenerate/verify Cargo.lock through the repository's normal tooling. Preserve the existing semantic session exports through direct reexports where they remain the appropriate public API, and update consumers in the same source batch.

## Boundaries that are not clean independent integration tests

`🧪️tests/🎯️accuracy/🦀️.rs` (387 lines, 20,529 bytes) is nested at unit-test line 1428. It uses private test helpers `RunDriver`, `imported_document` and `fixture_budget`, and reads `ReconstructionRunJob::engine` at its lines 108 and 364; that field is `pub(super)` in `🏃️run-job/🦀️.rs:150`. Moving it unchanged to `[[test]]` would require test-only public internals or another copy of the production module; neither is a clean split. Its alignment/math helpers can be refactored within the test hierarchy, but that alone does not remove its compile-unit inclusion.

The 1,660-line / 107,853-byte `🧪️tests/🔬️unit/🦀️.rs` similarly uses job phases, engine, ingestion, outbox, diagnostics and original-caller test machinery. Some public contract checks are movable, but treating the whole file as an independent target would require extensive redesign or public test-only APIs. Likewise the private COLMAP `picture_name` test and provisional-view tests inspect private implementation; leave them co-located with the module that owns the actual behavior. Splitting a source file into extra `mod` files inside the same Cargo target does **not** reduce the measured compile-unit closure.

No sources or manifests were edited for this audit. All counts above are static measurements; target graph, compile, runtime tests, and limits results after a hypothetical split remain unverified.
