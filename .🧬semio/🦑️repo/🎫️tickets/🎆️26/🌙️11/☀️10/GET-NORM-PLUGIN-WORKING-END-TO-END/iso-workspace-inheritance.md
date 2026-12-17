# ISO 16757 Workspace Inheritance

The ISO editor is a member of the ISO artifact's own Cargo workspace, even when Hub depends on it. Its inherited `field-meta`, `handcrafted`, and `spec-trace` entries were missing from that workspace's dependency table despite all three crates being listed as members. The entries now point to their existing package directories. A Norm-wide TOML audit identified the same class of omission in other family workspaces; those have separate owners.

The focused strict limits check now reports stale ISO lock edges and requests the native `repo cargo ... generate-lockfile` route. The refresh is queued by the Cargo capacity governor. Hub and the outer workspace locks must be refreshed after the family manifests are complete.
