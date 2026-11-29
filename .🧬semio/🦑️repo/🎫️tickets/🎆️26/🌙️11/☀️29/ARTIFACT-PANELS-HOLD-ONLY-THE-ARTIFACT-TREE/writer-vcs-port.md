# Writer and VCS port to the retained and retirement API

Builds stopped on coordinator request (memory); no result after the last Writer edits is verified.

## Writer (✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer)
- Window config: `DslReceiving` on mutation enum, leaves, `WriterCamera`, `WriterEditorSettings` (+`NativeReceive` on the two records); `WindowConfigApplyMutation` with `payload_bytes`; `store_disposer_birth`; `original_ordinal_operation_receiving!` in the binary mutation codec. Verified clean (lib check of the editor crate, build 3).
- Transient publication: `advance` takes the receiving control, `close_step` is effect-shaped via `RetirementPollExit::settle`. Verified clean.
- Typing fold: settled construction with a local admission swapped into the producer, `stepped`/`begun` poll helpers, `step_granted`/`begin_granted` on `RetainedCloneClose`. Verified clean.
- Unverified edits after build 3: `WriterArtifactPreparationFactory::begin_copy_byte_demand`, `reset_document_effect` call sites, the three decode authorities in `🔨️modules/🏠️host/🧰️owned` (effect-shaped `close_step`), fold tests.

## VCS (✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs), never built
- Hand-written `VcsOneItemPreparationFactory` removed; `store::cold_mutation_apply_preparation_factory` used (tests updated).
- `VcsDemoConfigMutation`: `DslReceiving` + `original_ordinal_operation_receiving!`.
- Edit command work: `snapshot_read: _`, `close_step` rewritten with `close_original_effect_step` / `close_original_granted_step`.
- Proof catalogs expose `proofs()` because the macro generates private fns.
