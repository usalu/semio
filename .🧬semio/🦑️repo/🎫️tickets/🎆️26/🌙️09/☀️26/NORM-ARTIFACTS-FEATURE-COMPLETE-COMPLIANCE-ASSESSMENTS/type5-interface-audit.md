# ISO 16757 Type 5 Interface Audit

## Finding: variant evidence is not loaded for editing

`✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔍️type5-evidence/🦀️.rs:30` always calls `draft_text(product.type5.as_ref(), locale)`, and `draft_text` always initializes Variant ID to the empty string. The form therefore displays product evidence even when a variant has evidence. Entering an existing variant ID and saving the prefilled form replaces that variant's evidence with the product's evidence; an existing variant assessment cannot be inspected or edited through this form. This is especially misleading because the guidance explicitly offers a variant target.

Fix: expose the target as an explicit product/variant selection, render the selected variant's own `type5` with its ID, and make the draft surface identity include that target so the local draft cannot be reused for another target. Add a UI/dispatch test with distinct product and variant evidence, verifying selection, displayed values, update, and clear for each target without changing the other.

## Interface checks

The Type 5 command passes raw draft text to `resolve_draft`, then supplies its serialized evidence JSON to `dispatch_set_field`, whose signature takes JSON text; the Type 5 edit rule recognizes both product and variant paths and builds the expected mutation payload. Inspected signatures of the text renderer, JSON encoder, fingerprint function, and localized check copy are consistent. This is source inspection, not proof of compilation or end-to-end rendering. No build was started, as requested; the managed Rust compile was already stalled. The repository wrapper stalled even for read-only file discovery, so native read-only commands were used as directed.
