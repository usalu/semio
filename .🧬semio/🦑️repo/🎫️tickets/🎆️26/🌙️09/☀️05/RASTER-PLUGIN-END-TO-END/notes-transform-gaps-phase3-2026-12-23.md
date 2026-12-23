# Transform gaps, phase 3 (2026-12-23)

Nothing in Rust was compiled or run. No browser or wgpu check.

## Applied

**Gap 1, wgpu controls, Tab, Escape**
- Paint2d scenes were not focusable in the wgpu event model, so Tab, Escape, Enter and arrows never reached the tools (by reading). `is_keyboard_surface` in `🧭️event-model-and-focus` fixes it.
- Shell async paint2d key match now maps Tab.
- Chips (pointer, Tab once the tool releases it, Enter/Space, EN/DE): logic `⚙️EngineCanvas/…/🖌️paint2d/🎛️chips/`, painting `🎞️Scenes/…/🎛️transform-chips/`.
- surface-paint (already over its line limit): `🕹️transform-tool/🦀️.rs` (`TransformChipState`, `transform_chip_state`, `announce`, a flip after Enter clears `committed`) and `🦀️.rs` (one re-export).
- Open: no screen-reader nodes for the chips (precedent: `map_unavailable_accessibility_entries`); focus ring and tab-order tests unverified.

**Gap 2, numeric fields**
- Relative vertical skew field, pivot select and keep-proportions toggle, persisted as `sizeOptions.pivot` / `sizeOptions.constrainTransform`, applied by `anchor_transforms` for `patchLayer(s)`. The matrix has one shear term, so vertical skew reads 0 and applies on commit.
- The inspector gains 6 nodes. `inspector_renders_a_masked_pixel_layer_within_the_list_and_document_capacities` (128-node cap) was not run.

**Gap 4**: crop-canvas and nudge-layer TS twins, fixtures, Sharp tests; Rust row tests mounted from `📐️geometry/🧪️tests/🦀️.rs`.

## Not applied: gap 3, undo restores the selection

**Superseded, do not mount.** raster-colour built this as `config_follows_document_edit` (`notes-config-follows-undo-2026-12-23.md`), with `transformSelection` and `nudgeLayer` already declared. The unmounted `🧲️history-companions` folder was deleted on 2026-12-23; the steps below are history only.

Design: the config lane keeps its own history, so document undo cannot revert `pixel_selection`. The instance keeps a ledger "document edit id → config writes of the same operation and their inverse"; on every document change it replays the inverse (edit left the applied set) or the writes (edit returned). A write whose result is no longer current (the user reselected) is skipped. Apps opt in per mutation. The ledger is session-local: after a reload, undo does not restore the selection.

Ledger (written, Bun 5/5, Rust unmounted): `P = 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `P/🧵️instance/🏪️stores/🧲️history-companions/`. Check the stores crate's source limits first.

1. `P/🧵️instance/🏪️stores/🦀️.rs`, after `pub mod stores_components;`:
```rust
#[path = "🧲️history-companions/🦀️.rs"]
pub mod stores_history_companions;
```
2. `P/🧵️instance/🏪️stores/📦️packages/🦀️rust/Cargo.toml`, under `[dev-dependencies]`: `serde_json = { workspace = true }`
3. `P/🧵️instance/🏪️stores/📥️staging/🧱️components/🦀️.rs`, `LocalInteraction`:
   - after the field `pub interaction_pruned_selection: …,`: `pub history_companions: crate::stores_history_companions::HistoryCompanions<A::ConfigMutation>,`
   - after `interaction_pruned_selection: None,`: `history_companions: Default::default(),`
4. `P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` (before the doc line of `interaction_select_all`) and the same in `P/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`:
```rust
    /// 🧲️ Whether a config write made together with a document edit follows that edit through undo and redo.
    fn config_follows_history(_mutation: &Self::ConfigMutation) -> bool {
        false
    }
```
5. `P/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`, beside the `interaction_select_all` delegation:
```rust
    fn config_follows_history(mutation: &Self::ConfigMutation) -> bool {
        E::config_follows_history(mutation)
    }
```
6. `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`, inside `if !emit.config_mutations.is_empty() {`, before `let revision=…` (the artifact lane has published by then; re-running the unit is idempotent):
```rust
                    if mounted.published_artifact {
                        if let Some(edit_id) = self.stores.store.applied_edit_ids().last().cloned() {
                            let base = self.stores.config_store.snapshot_owner();
                            let forwards: Vec<A::ConfigMutation> = emit.config_mutations.iter().filter(|mutation| A::config_follows_history(mutation)).cloned().collect();
                            self.interaction.history_companions.record(&edit_id, forwards, |mutation| ::protocol::ColdMutation::inverse(mutation, base.as_ref()))?;
                        }
                    }
```
7. `P/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`, first statement of `revalidate_interaction_on_document_change` (before the no-interactions early return; all eight undo/redo/dispatch callers pass here):
```rust
        loop {
            let current = self.stores.config_store.snapshot_owner();
            let applied = self.stores.store.applied_edit_ids();
            let next = self.interaction.history_companions.next(|id| applied.iter().any(|item| item.as_str() == id), |mutation| protocol::ColdMutation::inverse(mutation, current.as_ref())).map_err(|error| error.into_fault())?;
            let Some(mutations) = next else { break };
            self.stores.config_store.dispatch(ArtifactCommand::Apply { mutations, transaction: None }, identity).await.map_err(|error| error.into_fault())?;
        }
```
8. `✏️editor/🖥️app/🦀️.rs`, in `impl ArtifactEditor for RasterPlayApp`:
```rust
    fn config_follows_history(mutation: &RasterConfigMutation) -> bool {
        matches!(mutation, RasterConfigMutation::SetPixelSelection(_))
    }
```
Verify on apply: `HistoryPageStack::last`/`iter` item types, `ValueError: into_fault`, and add a registered-app law (transform selection, undo, redo) to the editor tests.
