# Stdio CAD hosted descriptor mismatch

The native registered-surfaces suite passes the committed app-coordinate comparison and the one-editor/one-viewer law, but its hosted-kind comparison fails: the live assembly has one `(id, schema, owner)` row each for STEP, DWG and DXF; the committed descriptor contains seven identical STEP rows and two identical DWG rows.

Hosted-kind rows have no standard or subset field. The seven STEP subsets and both DWG standards live in separate app dialect coordinates, which remain individually registered and checked. `PluginBuilder::host_artifact` now registers each owner declaration once; `host_foreign_surface_kinds` avoids adding identical hosted kind/schema rows for foreign app surfaces. Duplicating the runtime rows would not represent subset semantics. The exact equality assertion is a useful stale-descriptor gate and was not weakened.

The canonical fresh-component verification compares the emitted binary semantic descriptor to the committed binary/JSON pair. Its documented repair is `repo run workspace:components describe stdio-cad`, which must use a fresh component build and emit the pair together. It was not started here because browser staging has priority and the ticket owner controls build admission. Editing or deduplicating only JSON would break the pair and cannot prove that the remaining descriptor is current. The previously linked registered-surfaces test executable can verify the updated JSON at runtime after the fresh pair is emitted; the fresh-component gate must separately verify the component bytes.

## Native emitter route

The component crate is `semio-hub-stdio-cad-component`, at `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml`. Its `plugin_exports!` invocation generates `descriptor_is_fresh`; the test emits the assembled pair to `$SEMIO_DESCRIBE_EMIT_DIR/stdio-cad` before checking the committed binary. The existing ticket fallback uses `admit.sh` and `rust-native.sh` with the warmed `/Users/ueli/t/cad-test` target and `/Users/ueli/t/cad-test-b` build directory. From the repository root, with `ticket` set to this ticket directory:

```sh
SEMIO_DESCRIBE_EMIT_DIR="$PWD/$ticket/🗑️generated/stdio-describe" sh "$ticket/admit.sh" 4096 3 sh "$ticket/rust-native.sh" test -p semio-hub-stdio-cad-component --lib descriptor_is_fresh
```

The first run may fail at the freshness assertion after emitting. Verify that compilation used the current shared source before installing both files, rerun the native freshness test, and rerun the existing linked registered-surfaces executable. Native emission alone does not replace the fresh shipped-component descriptor gate.

## Regenerated and verified

The current native stdio CAD component built in 19m 48s and emitted its semantic descriptor before confirming the existing Pack did not decode as the current shape. I installed both files byte-for-byte from that emission. The fresh descriptor hosts STEP, DWG and DXF once each and preserves all 20 app IDs/dialects and all three activation events. It also picks up four file-type contributions and the current 30 panel contributions.

The JSON SHA-256 is `582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571`. The Pack SHA-256 is `eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b`. The same linked native component then passed the freshness test and the linked registration suite passed all three laws against the installed pair. The canonical WASM description route was unavailable with the graph service and was not needed for this native verification.
