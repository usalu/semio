# Block hub dependency admission

The live `🌉️hubs/📦️packages/🦀️rust/Cargo.toml` directly declares `semio-framework-pack`; `🌉️hubs/🦀️.rs` uses its `snapshot::ArtifactPack` and reexports the crate for the exported hop macros. No direct `pack-json` reference occurs in that root. The reported native failure concerned an earlier captured build; this static observation is not a successful build.

The unconditional 2D Semio hub mounts exposed four further absent direct dependencies. The 2D IO write manifest now inherits `semio-s-plugin-block` and `semio-s-plugin-block-hubs`; the 2D IO read manifest now inherits `semio-s-plugin-block-hubs` and `semio-s-artifact-stdio-semio-kit`. The 2D workspace already owns all three dependency paths; each target manifest exists, and the kit target exposes the `schema::snapshot::SemioKitSnapshot` type named by the importer. The 3D and 5D hub mounts' direct import scan found their corresponding dependencies already declared.

The two edited TOML files were parsed before and read back after writing, repo receipt `20261227T115609358Z-31813-k0by49`. No lockfile or heavy build was run.

Correction: the crate package `semio-framework-pack` declares `[lib] name = "pack"`. Its dependency is therefore referenced as `pack` unless a manifest explicitly renames it; adding the dependency alone does not resolve `semio_framework_pack`. The coordinator fixed the default hub path and verified the sealed fixture. The optional BRep boundary still uses `semio_framework_pack` at its lines 57 and 68 and needs correction when that feature is compiled.
