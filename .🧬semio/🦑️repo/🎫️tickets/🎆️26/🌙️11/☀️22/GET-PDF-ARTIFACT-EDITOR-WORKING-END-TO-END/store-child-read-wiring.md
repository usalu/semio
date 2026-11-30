# Store child read wiring

## Finding

- The compile errors named in the request (`ArtifactChildRead`, `ArtifactChildSnapshotOwner`, `CHILD_CONTENT_ID_BYTES`) came from `🔌️plugin/🪆️child/👁️capture/🦀️.rs` and `🧵️document/🦀️.rs`. Neither file is mounted by the `semio-plugin-child` crate root, so the current tree no longer produces those errors. The log that showed them (`🗑️generated/details-node-budget/red4.txt`) predates that state.
- `semio-plugin-child` checked and tested clean without any change.
- `🏪️store/🪆️child/👁️read` and `🧵️owner` (including `♻️retirement`) are also unmounted drafts. No ticket under `☀️2*` describes this carve.
- `🧵️owner/🦀️.rs` defines a second `ArtifactChild<S>` with a typed `read_owner`. It would replace the crate root's `ArtifactChild<S>`, which carries `local_owner: Arc<dyn Any>`. About 78 files use `local_owner` (raster, jack, trinity and others). Wiring the draft in would make two incompatible `ArtifactChild` types. I therefore left it, and the matching `👁️read`, unmounted. This is a decision for whoever owns the typed-read redesign.
- Trinity rewriting (`✏️s/.../♻️rewriting/.../🧵️capture`) is the only live user of `store::ArtifactChildRead`. It is outside the two crates checked here.

## Actual blocker fixed

`semio-os-store-child` failed its `lib test` build. The borrowed-DSL receive test in `🏪️store/🪆️child/🛬️receive/🧪️tests/🦀️.rs` used a retired job API:

- `with_native_receiving::<_, ValueError>` now takes `(&mut out, |native, grant| ...)` and returns whether it ran.
- `ControlledRetirement::step` now takes an allocation effect.

The test now:

- runs the receive through `refreshed_turn_with_decoder`;
- settles the issued grant with `consume_receiving_retained`;
- retires `(output, failure)` through the shared `driver::retire`.

## Verification

- `repo cargo ... check -p semio-plugin-child -p semio-os-store-child --tests`: Finished.
- `test -p semio-os-store-child`: 4 + 1 passed, 0 failed.
- `test -p semio-plugin-child`: no failures; the crate has no tests.
