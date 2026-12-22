# Native WGPU frame-pump dependencies

Native-only agent selection and preview pumps reference the existing agent-elements and framework-value crates. Both direct dependencies are declared under the native target condition, with matching root lock entries. The browser dependency selection remains unchanged.

Locked offline Cargo metadata with `--no-deps` succeeded. Independent TOML checks confirmed both package identities, target placement and single lock entries. The full native resolver and compiler have not been run for this change.
