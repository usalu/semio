# Hub Norm workspace inheritance

Hub lock refresh 281 stopped because the Norm composition inherited `semio-hub-norm-din16798-editor` without a corresponding Hub workspace dependency. The four base Norm editor/viewer pairs were all absent from `🌎️hub/Cargo.toml`, while their package manifests and workspace members already existed.

Added the eight exact workspace paths for DIN 4108, DIN 16798, ISO 16757 and VDI 3805. A read of every Norm composition package manifest found no further inherited dependencies missing from the Hub workspace; each added path was reread and matched its declared package name exactly.

No Cargo operation was started for this change. The coordinator owns the Hub lock refresh and subsequent verification.

## Managed resolution

The full Hub workspace preflight found all 411 member paths and inherited dependency bindings present in the checked manifests. The offline resolver lacked the axum index entry. Online managed Cargo then refreshed the lock successfully, and the verified output contains the eight Norm edges as well as the media ingress, history-head reader, window transient, and image recipe edges relevant to Remodel.
