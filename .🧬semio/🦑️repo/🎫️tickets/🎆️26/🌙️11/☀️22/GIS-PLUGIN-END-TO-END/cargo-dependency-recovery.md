# Cargo Dependency Recovery

The root Cargo.lock requires governor 0.10.4. The shared repository Cargo home contains both its unpacked directory with .cargo-ok and its 141717-byte .crate archive. The archive SHA-256 is 9efcab3c1958580ff1f25a2a41be1668f7603d849bb63af523b208a3cc1223b8, exactly the checksum in the root lock. No further governor fetch is required.

Run 20261216T002357585Z-19039-22asz6 got through root and ✏️s prepared update/fetch, then its locked fetch refused the separate Writer bridge lock. The bridge manifest declares its own [workspace] but not repository workspace admission metadata. The native cargo dependency owner uses the update-and-locked-fetch pair for admitted workspaces and only fetch --locked for other lock-owning workspaces.

The repository lock diagnostic prescribes manifest-scoped regeneration:

`repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path './✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.toml'`

After the active install settles and its authority path is available, run this through normal Cargo ingress and verify with the same manifest using `repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path …`. This is a proposed recovery, not an observed successful run; Cargo may still need registry data. It targets the bridge workspace lock, rather than the repository-wide cargo-lock sweep. No lock or install was changed during this investigation.
