# Compile read for build 5 (tree c5a44402f3bd)

Reading only, nothing compiled. energy-model-import was read by energy-engine; the rest by energy-editor's agents.

## Confirmed and fixed in live

- `🚪️io/📥️import/⚡️idf/🦀️.rs` lines 12 and 67: `report::line` / `report::summary` take `german: bool` (found by energy-engine).

## No library error found

- `semio-hub-energy`, `semio-hub-energy-component`
- `semio-s-artifact-energy-model-io`
- `semio-s-artifact-energy-model` (library build)
- `semio-s-artifact-energy-model-editor`

## Test build only (not in build 5)

`🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` does not compile: it was written for the old snapshot type (now `reference::EnergyModelSnapshot`), the old 3-argument native encode/decode and the old provider export/import slots.

Behind it: `declaration()` registers the original snapshot, whose `ArtifactStoreSnapshot` impl overrides only `native_pack_source`, so by reading the artifact offers no SQLite snapshot codec (`sqlite_snapshot_codec()` in that test's line 14 cannot pass). Fix: give the original snapshot the SQLite capability, then port the test.

## Reading could not judge

- Macro and derive expansions (PluginApp delegation in hub, mutation and composition derives, editor manifest builder, retained command admission).
- Auto traits (`Send`/`Sync`) and associated-type bounds (`ArtifactEditor`, `IoEntry`, `ComposerEntry` statics).
- `semio_plugin::*` glob re-exports in the editor; hub snapshot `ArtifactPack` impls used by io routes.
- Feature unification, lockfile, wasm32 feature effects, lints.
