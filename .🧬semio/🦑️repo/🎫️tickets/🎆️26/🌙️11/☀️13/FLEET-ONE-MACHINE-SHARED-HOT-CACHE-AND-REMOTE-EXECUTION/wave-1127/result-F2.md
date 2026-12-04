ready to land: /Users/ueli/semio-wave-sp/1203/F2/stage-a (queue order a, k, d, b1..b8; each after the previous; a after F1b)

# F2 derive-root

- New thin crate semio-framework-value-derive-root (stage-a) re-exports derive macros + trait/macro namespaces for ToValue, FromValue, RetireOwned from leaf crates; no facade in its closure.
- stage-d: derive default paths now the root (VALUE_ROOT), equality default to semio_framework_value_equality; schema JSON/fixtures in lock-step; 11 dsl derive emission files.
- stage-k: 256 manifests of crates that stay pinned (+15 F1-stacked manifests using exported macros; need F1a/F1b landed first, bases differ by design).
- stage-b1..b8: B-class consumer rewrites (.rs + Cargo.toml, facade dep replaced by root/leaf/serde).
- Scripts + data: /Users/ueli/semio-wave-sp/1203/F2/scripts, measure.txt.

# Proof status
- Ran: verify_bases/verify_manifests (a,d,b2-b7 clean; k 15 F1-stacked bases; b1/b8 1 file each drifted by live peer edits, land will report), static export/root checks, graph incl. workspace=true edges.
- repo cargo NOT run: overlay boot failed EEXIST symlink "✏️s/node_modules" (landLinkWorkspaceV1, overlay/🟦️.ts:144).
- cargo metadata mirror fallback failed: missing 🧰️framework/Cargo.toml (workspace source); not completed. No compile ran anywhere.

# Remaining pins (facade still in graph)
Facade-owned modules: types (16 crates), testing (17), numeric_scratch/scratch_hash (12), birth_ledger (7), publication_root (5), retained_utf8 (1), pack re-export (13), energy-native-derive family (62, unconverted), ~114 others. Follow-up: extract these into leaf crates, convert energy-native-derive, stop the pack re-export. See measure.txt for counts.

# Risks
Cargo.lock not staged; ~64 TS ownership tests read Rust source naming the facade, unchecked; k needs F1 landed first.
