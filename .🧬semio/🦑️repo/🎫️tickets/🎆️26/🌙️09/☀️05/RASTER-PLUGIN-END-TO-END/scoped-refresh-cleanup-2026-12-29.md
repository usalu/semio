# Unused targeted refresh hook cleanup

A source inventory of the live framework and plugins found no product implementation or consumer of `mounted_ui_refresh_panel` or `admit_mounted_panel_refresh`; the only non-framework implementation was the test fixture. Raster's prospective typed job can use the existing funded `Emit.ui_scope` publication, and no thumbnail recipient has been mounted.

The hook-only additions have been saved as `scoped-refresh-only.patch` in this ticket. Its nine update-hunk contexts were checked against the cleaned tree without applying it; its two add-file targets are absent. The historical `scoped-refresh-harness.rs` and `scoped-refresh-oracle.cjs` reference the removed helper and fixture and are runnable again only after that patch is applied.

Removed only the new hooks and their forwarding, admission helper, and tests from these paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`:

- `📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`
- `📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`
- `📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`
- `🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs`
- `🧵️instance/🖼️render/📥️staging/🪟️projections/📌️scoped/🦀️.rs` (removed)
- `🧵️instance/🖼️render/📥️staging/🪟️projections/🧪️tests/📌️scoped.csv` (removed)
- `🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs`
- `🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs`

The established Full refresh hooks and admission path remain present. The separate `ArtifactChild::local_owner_ref` implementation, its neutral fixture, and Raster's layer-row adopter were left intact. The actual Rust child-crate test timed out before execution, and the 128 MiB source-importing harness was cancelled after waiting more than eight minutes without admission. The borrowed helper therefore remains unverified by Rust; only its lodash fixture oracle ran.
