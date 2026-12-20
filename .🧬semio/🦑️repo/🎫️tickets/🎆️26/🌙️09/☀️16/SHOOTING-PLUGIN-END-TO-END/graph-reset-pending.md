# Graph Reset Pending Manifest

The CLI manifest names semio-framework-repo-cli-graph-reset at the native-producer/command Cargo path; repo-cli source imports that crate and the command Rust entrypoint exists. The Cargo.toml is absent from the live tree, persistent main snapshot, old repo lane, and 7fa654d22dda repo-2 lane; both lane manifests and the current base manifest omit it. No alternate package definition was found.

The generation 64 persistent snapshot state records an unresolved put for that exact path with sha256 c56422d9a497cea9b49ad72995a1d7462350b6308527dc8db20205562ccb7b24. At 12:43 UTC it was still absent live. Mesh status for g1-m21 reported a live replica, active heartbeat, no stall and no sync failure; the origin-scoped fleet status reader timed out. This does not prove a stuck receiver, so no restart or rebaseline was attempted. A future capture must verify the exact file and digest. No build was started.
