# Lane LIB result (wave 12/11)

## Done
- semio-plugin-instance-docs-envelope: `RetainedPersistedDocumentHydration::from_verified_pack` was missing (caller in `maintenance-ladder/🦀️.rs:307` ahead of the API; the vcs genesis already had `from_verified_pack`). Added it in `🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`: `(initial: Option<P>, pack: impl Into<ArtifactGenesisPack>, digest, history, expected, owner, schema, owners, operation, generation, expires_at_us, target, actor)`; a present initial starts at `Phase::Begin`, an absent one at `ScanPack`; digest recorded in `pack_digest`. Takes the paged pack directly (PagedBytes converts into `ArtifactGenesisPack::Paged`), no Vec collect.
- semio-framework-surface-paint (lib): `RasterStackInput.images` is now `Vec<(String, RasterSourceLease)>` while compositing collected `RasterLease`; wrapped each lease in `RasterSourceLease::Contiguous` in `🧩️compositing/🦀️.rs` (the generated pages are contiguous). E0277 is gone.

## Verified-by
- `repo cargo ... check -p semio-plugin-instance-docs-envelope --tests`: exit 0 (lib + tests).
- surface-paint `--tests`: the E0277 error is gone; remaining errors are only test-side (see below).

## Not done / findings
- semio-ui-wgpu-paint `idle_presentation`: handed to lane IDL per coordinator. Finding: the paint use landed in 0aa75758822 with no contract side (`InputProps.presentation`, JSON schema, TS wire, fixture `♿️editable-controls/idle-presentation.json` all absent; the TS test already imports that fixture).
- surface-paint `--tests` still fails with 21 errors `kurbo`/`image` unresolved in `🧪️tests/🔬️unit/🦀️.rs` although `Cargo.toml` declares both under `[dev-dependencies]`. Root `Cargo.lock` has no dev-dependency edges for this crate (same for tiled-map); the lock refresh by `repo cargo` does not add them (my manual lock edit was discarded by the refresh). Not a code half-edit; needs the owner of the dev-dependency/lock policy (oracle dev-deps for lib unit tests) to decide, or the oracle tests move to a companion crate like `pixels/🧪️tests/🥣️companion`.
- semio-plugin-host-routers: `PluginHostError::GuestFault` is present in `🧬️guest-contract/🦀️.rs` (RPB). My verification check run was still queued behind the actor-typegen generated-source producer when this was written; see the coordination line for the final state if it finished.
