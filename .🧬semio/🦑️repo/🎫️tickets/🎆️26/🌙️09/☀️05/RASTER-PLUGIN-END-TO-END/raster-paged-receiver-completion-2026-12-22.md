# Raster paged receiver completion

## Found and fixed by source review

- `record/🦀️.rs` mounted `paged_transform` under `#[cfg(test)]` while the production receiver imports it: every non-test build of the model crate failed.
- `SemioColorspace` and `SemioImageMetadataEntry` had no owned-receiving derive, although `RasterNativeImage` derives `DslOwnedReceiving` over them.
- `Vec<u8>` owned receiving moved one byte per several turns. The Demo image is 1 MiB, so hydration would take millions of turns. `VectorReceiving` now copies a contiguous `Bytes64` span (at most 16 KiB, at most the body grant) per turn.
- The paged receiver had no test over the authored structural vectors. They now live in `🛬️paged/🧪️tests/🔣️.json` and are encoded as real Pack wire by `🪄️paged-transform/🧪️tests`. The image test also cancels at every step.

## Verification

- `check-1222`: `semio-framework-dsl-record-receiving-owned` compiled with the `VectorReceiving` change (warnings only). The run then failed on `semio-os-space-sqlite-cells` with `admission-tempfail` (memory capacity, exit 75, not a compile error).
- No Raster or StdIO image crate was reached. No test ran. `rustfmt` parses the receiver sources; they are not rustfmt-formatted.
- Still to run: `repo cargo check --configuration=prototype` on the Raster workspace, then the model crate tests.
