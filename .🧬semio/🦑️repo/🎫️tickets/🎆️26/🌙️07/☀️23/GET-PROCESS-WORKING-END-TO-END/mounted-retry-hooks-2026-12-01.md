# Mounted Retry Hooks

The Process3d verification build exposed incomplete shared framework wiring: `OriginalVcsApp` already delegated both mounted retry and deferred-retirement queries, but `PluginApp` did not declare them. `ArtifactEditor` and `ArtifactApp` declared only the retry hook, even though FEM3d implemented both.

Both hooks now have false defaults on `PluginApp`. The deferred-retirement query also has false defaults on `ArtifactEditor` and `ArtifactApp` and is forwarded by `EditorApp`. `VcsArtifactApp` forwards both hooks to the artifact declaration only when the requested instance matches its live runtime identity; `OriginalVcsApp` retains its existing delegation.

The pinned Rustfmt parsed all five changed Rust files in read-only mode. The full Process WASM refresh and native envelope suite are queued to verify the generated delegate interfaces and implementations with the compiler.
