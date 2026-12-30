# Store preparation drift outside Block, 2026-12-28

## Equation and forms (Rust, not compiled)

Neither is in the Block guest graph: no `equation` or `forms` package in any `Cargo.lock` under `✏️s/🔌️plugins/🧱️block`.

The drift was wider than `close_step`: both also had the old `advance(grant)`, no receiving-recovery methods and no `begin_copy_byte_demand`. Both files (`…/✏️editor/📬️store-preparation/🦀️.rs`) now implement the present trait the way Block 2D does.

- **Forms** already held its originals in `store::OneItemOwners`. `advance` charges one native work unit per parked phase; `close_step(effect)` delegates to the owners. `begin_close` still retires the parked phase first.
- **Equation** had its own copy of the owner ladder; it now uses `store::OneItemOwners`, which releases in the same order (child, prepared, mutation, inverse, refused, base, authority, both issuers, factories). One difference: the retained `MutationApplyError` (not an owner of the shared type) is now released first instead of between `refused` and `base`, still under the supplied grant.
- Neither implements `next_close_work` (trait default refuses), like the Block editors.

A search of `✏️s` and `🧰️framework` found no other implementation of the old form. Parse-checked only. The build agent should check `semio-s-artifact-mathematical-equation-editor` and the forms editor crate after the release guest is built.

## stdio editing law

The close test expected the old signature. It now checks the framework trait, the effect signature, and delegation to the paged owners' ladder (or an own ladder using `effect.grant()`).

Other failures, not fixed (53 pass, 3 fail):

1. `preserves canonical refusal receipts`: expects `advance` to return `ValueError`; the trait returns `OriginalReceivingPrimary`.
2. `closes retained refusal owners`: fails only on the producer `🌿️vcs/…/📬️store-preparation-and-proofs`, which has no preparation impl any more (stale fixture row). Without that row the test passes.
3. `preserves typed semantic refusal custody`: the demo retained-clone cursor no longer has `self.semantic_refusal = Some(error)`.

## Tool-job law on generation2d

**The rule was out of date; generation2d is fine.** The law demanded `fn create_job` in a factory, but `ToolJobFactory` declares `admit_job`, usually written through the `retained_command_`, `reserved_tool_job_` or `typed_tool_job_factory_admission!` macros. Fixed in `🏭️factory/🟦️.ts` and `📋️inventory/🟦️.ts`; the two law fixtures use `admit_job`. Layout passes for the same reason. The owner-factory resolution test passes (19), including its hostile cases.

The cohort law **still fails**, now only on fem 2d (57 declarations "with 0 exact bounded reducer proofs"), reported with `blocker_report`, not investigated. Two other proof-catalog checks fail on "current original input ownership", a source anchor unrelated to this change.
