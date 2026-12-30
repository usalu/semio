# WFC registration dependency inversion

The five artifact registration crates now parameterize declaration over their own existing artifact's `ArtifactApps` and roster registration over `PluginApp`. Their manifests and the five corresponding Hub lockfile edges no longer depend on the aggregate fleet. The aggregate composition still determines `WfcApps` through its typed builder. A source comparison confirmed that all registration bodies and editor/viewer identities remain unchanged apart from the type substitutions.

The existing Ajv roster fixture passed before and after against the pinned descriptor, including its malformed-roster rejection. Cargo offline no-dependencies metadata succeeded. Full locked offline metadata through the repository Cargo launcher stopped because the local offline index lacks `axum`; this does not establish lockfile resolution or Rust type-checking. No Rust build, browser, or publication was run.
