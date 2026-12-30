# Live sheet part edits: concurrent field loss

Source-only audit of current shared worktree; no build or source changes. Paths below are relative to `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## User-visible interaction

The part inspector exposes independent priority, value, spacing, minimum quality, grain and orientation controls (`✏️editor/📌️panels/🔍️inspection/🦀️.rs:197–216`). In a shared session two users can adjust different properties on the same part while nesting is active. Each non-quantity edit clones the entire observed part and emits `ChangePart { part }` (`✏️editor/🧭️dispatch/🦀️.rs:819–834`). The mutation payload has no expected fields (`🧬️schema/🧬️mutations/✏️change-part/🦀️.rs:9–16`), and its successor replaces every property except the current quantity (`🧬️schema/🧬️mutations/✏️change-part/🔺️diff/🦀️.rs:8–16`).

Reproduction at the mutation boundary: start with priority 1, spacing 2. Construct an inspector event setting priority to 3 and another based on the same initial part setting spacing to 4. Apply the first and then apply/rebase the second against that resulting document. Its successor replaces priority with stale 1 while setting spacing 4. Inverse also restores a whole old part (`↩️inverse/🦀️.rs:6–16`), so undo can similarly overwrite unrelated properties if applied after other edits. Framework-level revision rejection, where applicable, may prevent a given delivery; these mutation semantics do not provide field-wise safety. This is a real multi-user data-loss route, not merely a missing test, but no end-to-end UI execution was performed.

Quantity is already different: it emits `SetPartQuantity` with the observed value (`dispatch:831–833`), preserving independently edited properties. Existing held-copy reconciliation checks authored states and source identity (`✏️editor/🧾️command-enum/🦀️.rs:772–795`; `✏️editor/🧮️operations/🦀️.rs:96–112,115–137`); that protects a dragged placement, not edits to unrelated part properties. A running job receives document rebinding and rebuilds/reconciles; this does not restore a silently overwritten field.

## Focused cure and verification

Define schema-first specific-field part changes with typed expected/replacement values (including optional fields, orientation, allowed stock IDs), validate the replacement against the current part, preserve sibling fields and current quantity, and produce inverses guarded against stale same-field edits. Derive sparse diffs and expose these events through inspector dispatch. Avoid replacing a whole part under a whole-object expected guard: it would reject independent field edits rather than preserve them. Update cross-language schema/codec and history target as required by the existing mutation architecture; do not broaden into unrelated placement edits.

Add a language-neutral fixture with the two edits above applied in both orders, a stale same-field refusal, optional-field clear, and undo after a later sibling edit. Test mutation successor/inverse and inspector-generated events using that fixture, then exercise a live run rebind with a part field changed while a copy is held. Confirm the held copy either stays consistent or is correctly invalidated when its source affects packing. A native run was not attempted because this assignment excluded builds.
