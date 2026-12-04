# Hub Production TXT Unit Audit

The current shortest all-normal manifest dependency path found by an independent Python `tomllib` traversal is:

1. `🌎️hub/📦️packages/🦀️rust/Cargo.toml` → `semio-hub-native-openable`.
2. `🌎️hub/🗿️artifact-authority/📇️native-openable-provider/📦️packages/🦀️rust/Cargo.toml` → `semio-hub-stdio-catalog`.
3. `🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml` → `semio-s-artifact-stdio-txt`.
4. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/📦️packages/🦀️rust/Cargo.toml` → `semio-s-artifact-stdio-txt-tests`.

The TXT root `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🦀️.rs` unconditionally reexports `TxtApps`, contribution, codecs and editor/viewer from that package. Its library root actually defines the production `TxtApps` enum. Its mirror also has genuine test modules marked `#[cfg(test)]`, but those are not evidence that the whole package is test-only. In the previous Hub log `supervisor-1796278808305-48978-hub.log`, Cargo reported this package as `kind=[lib]`, release `opt_level=3`, and `test=false`; the historical timing was 275.470 seconds. That timing is from the prior run, not the current in-flight unit.

No no-op or safely removable release-only dependency is established. A longer-term restructure may move production exports to aptly named production units and isolate test-only source, then evaluate the independently necessary native-openable catalog, Space Home and Stdio closure with behavior and actual compile measurements. Merely renaming or moving the package without reducing reachable production code will not avoid its compile cost. Removing or making its current edge dev-only would break unconditional runtime exports. This audit changed no source or locks and started no build.
