# Rust Compile Repair 2026-12-13 (flight 67)

Goal: `check -p semio-os-mcp --tests` clean. Result: clean. `test-rust semio-os-mcp::codec_budget_vectors` runs (compiles, 0 tests match that filter: 138 filtered out, exit 1).
Note: `SEMIO_REPO_SEAL=promote` is blocked by another module that is half written (`🧯️delete-breaker/🗑️ledger/🟦️.ts:19` AuditLog.const not in its schema); runs without promote use the sealed snapshot and work.
Backups: `🗑️generated/flight67-backup/rust/`. Paths below are relative to `🧰️framework/`.

| File | Item | Direction |
|---|---|---|
| `🔨️modules/🌱️value/♻️retirement/🦀️.rs` | local duplicate `RetirementStep`, `RetirementCursor`, `COLD_RELEASE_CEILING_BYTES` replaced by re-export from `semio_framework_value_retirement_frontier` | by hand (HEAD created the frontier crate but kept the old copy) |
| same | `PagedListRetirement::from_plain_pages` | restored from HEAD~1 by hand (HEAD dropped it, `🔲️pixels` still uses it) |
| `🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs` | `semio_os_store_canonical_json::batch_digest` paths | HEAD~1 to HEAD (merge) |
| `🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧬️supersession/🦀️.rs` | `original_step_demand`/`step_original` lost their `items` arg | by hand, callers follow HEAD callee |
| `🔨️modules/🎯️action-bus/🦀️.rs` | `execution_contract_of` | HEAD~1 to HEAD |
| `…/🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs` | `PagedArchiveParent::new(pages)` without flag | HEAD to HEAD~1 (merge) |
| `…/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs` | hydration without `require_current_document` | HEAD~1 to HEAD |
| `…/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | `settle_framework_reserved_admission_measured` (HEAD merge); `new_paged(op, verified, history)` call kept at HEAD~1 form | merge + by hand |
| `…/📜️declaration/📨️emission/🦀️.rs` | `EphemeralWrite` re-export, `ephemeral_writes` | HEAD~1 to HEAD |
| `…/🪟️window/🫧️transient/🦀️.rs` | `ephemeral_write` module export | HEAD~1 to HEAD |
| `…/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` | `ephemeral_writes` in `Emit` destructure | HEAD~1 to HEAD |
| `🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs` | `ViewModel::is_bound_to` | HEAD~1 to HEAD |
| `…/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`, `🪟️surface/✏️artifact-editor-trait/🦀️.rs`, `🪟️surface/🖊️editor-app/🦀️.rs` | `bounded_one_shot_reduce` | HEAD~1 to HEAD |
| `…/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs` | `ArtifactToolPublicationLane::EphemeralWrite` variant | by hand (used by live ingress and typed-operation-unit, defined in neither commit) |
