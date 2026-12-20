# Layout Mutation Crate Carve

The Layout mutation root still owns the 58-variant derived vocabulary, binary and text operation traits, mutation-source and payload trait implementations, and retained preparation modules. A natural split is a schema vocabulary crate owning the enum, derive output, both codec implementations, and the foreign-trait implementations for that enum, with the current mutation owner retaining preparation and importing the vocabulary. This is required by Rust's orphan rule: leaving the foreign trait implementations in a facade after moving the enum would fail. At least 18 retained files reference the enum or its payload modules, so the public and internal mounts require coherent dependency reconciliation.

Existing structure fixtures exercise independent RFC 6902 outcomes, inverse and text/binary roundtrip. A valid completion must compile both owners, prove those laws and measure each actual peak; source file size alone cannot prove a reduction in compiler memory. No change was made during this boundary audit.

## Cycle-free frame output extraction

The vocabulary enum carve was reverted: its retained mutation implementation and preparation type would introduce an orphan implementation or dependency cycle. The live change instead mounts the previously authored, non-generic frame batch output state machine in the existing mutations-fields crate and uses a concrete Layout adapter in the mutations crate. Existing dependency edges are unchanged. The adapter verifies the original plan bindings, grant, and work before invoking the owner; the owner retains the exact mutation-size accounting, original payload/target addresses, sparse row transfers, and funded retirement.

Light verification: `repo tools exec --light bun -- test ./✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧪️frame-selection/🟦️.ts` passed 4 tests and 63 assertions, including independent Ajv schema comparisons. This exercises the language-neutral selection cases, not the Rust output owner. Static source checks passed for original bindings, grant and work admission, payload custody, mutation-size accounting, and funded cleanup. The focused repo test route remained queued and was cancelled to preserve the primary build. Rust compilation, retained behavior, and measured compiler peak remain to be confirmed in the primary product route.

A byte-for-byte comparison of the extracted transition body and all take/retirement methods against the replaced live implementation passed.

## Captured cut review

Read-only inspection of cut `63c05c485eb5` found no confirmed compilation blocker in the batch output extraction. The fields mount and imports exist, the plan and all accessed members are public, wrapper dereference delegates owner methods, and original reference, grant and error paths remain intact. Relevant Rust tests are `structure_fixtures_apply_inverse_and_transport` and `numeric_original_target_order_lock_bounds_and_heap_receipts_share_neutral_witnesses`; the latter exercises planning rather than output. No compilation or Rust test was started during this review.
