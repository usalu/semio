# Native Compile Breaks

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`: `active.hydration_work` replaced by the owner method `active.note_hydration_work()`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts`: the cut owner already calls `bindRetainedPlaygroundPreparationOverlayPortV1`; custody now owns that port (type-only import of the cut types, bind function, bound require/recheck wrappers). This cleared a Bun failure in the `schema-entity-catalog` generated-source producer that blocked every `repo cargo` run.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`: `dispatch_inline_interaction_action` now admits a framework reserved permit, passes it to `dispatch_interaction_action` (which now requires one), retires it through `retire_reserved_permit`, and returns `Option<InvocationResult>` (`None` while the lease admission is pending).
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/👥️presence/🦀️.rs`: `decode_pack_from_source` used an undefined `bytes`; now `source.byte_len() == 0`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs`: dropped the unresolved `OriginalOwnedPairJob`, `OriginalPairIdentity`, `OriginalPairStage`, `OriginalTypedPairStage` from `pub use pair::{..}` (peer's half-landed work).
- No net change: `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs` (I added `LawHygiene, register_law_reset` to the facade export list; a peer added the same concurrently, so I removed my duplicate; the peer's export is what makes `semio_framework_job::LawHygiene` reachable).
- Break 2 needed no edit: `widened_demand` (trait and impl) and `SealWindow` were restored in the live `canonical-edit/🧳️source/🦀️.rs` by a peer before I edited.

## Results
- `check -p semio-plugin-testing-caller --lib`: ok.
- `check -p semio-os-store-one-item-publication --lib`: ok (no errors).
- `check -p semio-os-store-codec-registry --lib`: ok after the receiving re-export fix.
- `repo test-rust -- semio_plugin_plugin_program::surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops`: ok. The name given in the task (`semio_plugin::surface_context::...`) matches zero tests; the test lives in crate `semio_plugin_plugin_program`.
- `cargo test -p semio-s-artifact-bim-model`: NOT PASSING, blocked (see below).

## Open blocker (owned by another agent)
`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/📜️pair/🦀️.rs` mounts `🧩️job/🦀️.rs` (`mod job; pub use job::*;`, re-added at 12:46 right after I unmounted it). The job files reference undefined `OriginalVerifiedPair`, `OriginalPairIdentity`, and missing `OriginalTypedPairStage::verify_identity` and `admit_genesis`, so `semio-os-store-codec-registry` fails with E0425/E0599 in `cargo test`. Nothing in the repo or `.cache/f/lost` defines them; the design is in `LAYOUT-PLUGIN-END-TO-END/layout-original-factory-input-audit-2026-12-10.md`. Completing it needs the typed genesis admission (`AdmittedArtifactGenesis`) and envelope identity verification, which I did not invent. Once those exist, rerun the bim test.
