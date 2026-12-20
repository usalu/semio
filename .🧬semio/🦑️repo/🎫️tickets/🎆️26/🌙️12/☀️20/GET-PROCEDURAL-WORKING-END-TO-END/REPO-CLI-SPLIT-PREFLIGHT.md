# Repo CLI split drift preflight

Read-only review of the 11 missing path dependencies listed by run 20261220T100732144Z-17878-3hrznt. No files outside this report were changed and no build was started.

Each target directory already contains a Rust owner source 🦀️.rs, but none contains its referenced Cargo.toml in live, 49057d1cb8cd or 70a56c87cfe7. Ten owner root files match the 49057d1cb8cd bytes; the build-request owner differs. The pinned 49057d1cb8cd CLI manifest lacks all 11 dependency rows, but its repo-cli Rust root already contains the same eight split-crate imports as live. The pin is therefore not a coherent drop-in CLI restoration.

Live Rust directly references ten of the eleven split crate names. The exception, tool-declarations, has no direct semio_framework_repo_cli_tool_declarations reference in the searched repo Rust modules. The other references appear in repo-cli/🦀️.rs, CLI entrypoint, tool execution, and build command code. Removing all missing dependency rows alone leaves unresolved crate names. Cargo must resolve declared path dependencies when preparing the containing workspace, before a compile of its users.

Adding missing manifests alone is also not a demonstrated fix: graph-reset, fleet, session, mesh, test-rust, serve and cache-status owner sources still import super-scoped former CLI modules, while leases uses crate::repo_cli. Their custody and dependency boundaries must be completed rather than wrapped as independent crates unchanged. The sources and nested modules require full dependency, visibility, workspace membership, lock and cross-platform validation. The smallest safe option is to recover a complete coherent split from its actual owner or an authoritative peer, including manifests and necessary caller/owner changes; if none exists, the split must be finished and verified as a coordinated change. No supported read-only G1 file retrieval interface was available in this audit, so no peer-content claim is made. Do not copy these sources under the ticket or fabricate empty crates.

## Root lock coverage

At 10:23 UTC the live root lock had no package records for the eleven recovered crates. I checked four SHA-256-verified peer lockfiles (`20261220T102318279Z-35363-8kj3n5`). g1-m04 had ten records and lacked cache status. g1-m16 had five, g1-m03 had three and g1-m17 had zero. No sampled lock covers the full set. Cargo member discovery alone does not establish a locked dependency resolution. The component driver owns lock settlement on the fresh source cut.
