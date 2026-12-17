# Schema matcher settlement fix (2026-12-16)

## Cause
`NativeRecordMatcher.metadata` was declared `Option<(NativeSchemaKeyMetadata,drive::Settlement)>`, but `drive::Settlement` does not exist (E0425). Nothing in the crate ever sets the field to `Some`: it is initialised `None`, tested with `is_some()`/`is_none()`, and read only as `.0` in `🧭walk.rs::selection`. The second element is dead; the drive-level settlement kind is already `engine::source::key_frame::Settle` via `settlement_of`.

## Change
- `🔎️schema/🦀️.rs`: `metadata:Option<NativeSchemaKeyMetadata>`.
- `🔎️schema/🧭walk.rs`: `if let Some(operation)=&self.metadata`.

## Results
- `repo cargo --store=shared --configuration=prototype --language=en -- check -p semio-framework-value-native-schema`: passed (warnings only).
- `... -- test -p semio-framework-value-native-schema`: deferred. It sat in the capacity ledger for over 25 minutes because of host memory pressure, and was cancelled so the layout dev server has priority. Not run.
- `repo run @semio-tech/os-plugin-describe-rs:build`: not run separately; dev server 28 builds it (`dev-server28.txt`).
- Logs `check.log` and `test.log` deleted.
