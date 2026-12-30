# Installed IFC template split review

Read-only review of the installed source while a managed descriptor was running; no compiler was launched. This is a snapshot of the inspected source, not a pass of a later corrected generation.

Two concrete errors were found:

1. `🧬️schema/🏷️templates/✍️apply/staging-native/drafts.rs:13` still calls `super::super::plan::guid` twice. Its grandparent is artifact-owned `work`, which no longer declares plan. The moved pure `application::plan` is private and its guid function is `pub(super)`. Export a deliberate domain GUID validator and call it from both positions, with existing identity-draft tests. Receipt `20261228T202917224Z-45581-m2xjzi`.
2. The modified templates catalog package manifest declares `semio-framework-value = { workspace = true }`, but the actual IFC workspace Cargo.toml lacks that workspace dependency; it has only the value-derive entry. Existing artifact package uses the direct owned framework value path at its Cargo.toml:26. The managed workspace resolver explicitly refuses a missing inherited dependency at `🗂️workspaces/🦀️cargo/🟦️.ts:583`. Add the exact owner dependency via the workspace or use a correctly resolved direct path; do not infer validity from the lock file. IFC4 model, mutations and express inherited dependencies are present. Receipts `20261228T202955363Z-47762-ux525r`, `20261228T203004169Z-48297-spae8b`, `20261228T203021139Z-49164-muwqzp`, `20261228T203032179Z-49674-812r5g`.

A search of native IFC4X3 Rust consumers for template application and plan paths found no other remaining plan references (`20261228T202946048Z-47310-66zg7k`). Work and staging access public Planner fields and methods; the original held artifact application top-level public declaration roster is reexported by the native facade (`20261228T203041079Z-50049-yrrpva`, `20261228T203048656Z-50511-3fdnfx`). The IFC Cargo.lock templates entry contains the new direct dependency names (`20261228T202927502Z-46186-u3900p`), but this is not an owned metadata or lock freshness proof. Existing JSON schemas and authored test fixtures remain in their original paths.

Run focused managed compiler and template identity-draft, native-work, semantic/roundtrip tests against the corrected authenticated source cut. Source-level scanning cannot establish Rust type correctness or mounted behavior.
