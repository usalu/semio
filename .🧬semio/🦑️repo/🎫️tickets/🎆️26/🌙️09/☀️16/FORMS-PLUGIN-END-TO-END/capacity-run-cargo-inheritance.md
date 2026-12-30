# Explicit capacity and nested Cargo

Installed repo capacity run --help documents an explicit memory reservation and propagation to children. For repo tools exec --light cargo -- update --offline --workspace, registered-tool admission classifies update as Cargo rather than frozen light query. In the native host-capacity command run owner, tool_admission checks the inherited grant against the ledger. A valid inherited Cargo grant selects borrowed_cargo rather than independently sizing its ordinary Cargo request. An unversioned parent runs via run_carried using parent jobs and memory; a fenced parent runs a scoped borrowed admission, configuring Cargo from its parent booking. An invalid or absent inherited grant falls back to ordinary Cargo admission.

Therefore an explicit enclosing grant is supported capacity syntax, but choosing an arbitrarily smaller reservation to avoid the authored 2112 MB Cargo update classification would undercut that policy; this source trace does not justify a smaller writer estimate. No separately admitted metadata-only writer was established. Existing writer remains queued, and no new writer, external Cargo command, or cancellation was started.

Sources: repo-cli/🧰️tools/🚀️exec/🦀️.rs; tool-registry/⌨️command/🚦️admission/🦀️.rs; host-capacity/⌨️command/🏃️run/🦀️.rs; process host-capacity/🎫️gate/🚪️selection/inheritance.rs.
