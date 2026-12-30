# Font packer admission

The font owner `🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/Cargo.toml` declares only `typst-assets = 0.14.2`, and its `build` target calls `buildAdmittedCargoArtifactsV1` for `pack-typst-font-assets`. No target-specific physical storage budget was found in that owner. The shared compiler storage policy declares `maximumWorkspaceBytes = 4294967296`; the store owner verifies its charge against that policy, and Darwin sizing includes lane and container overhead. The measured process memory is not a storage budget.

Infinite's `FontsScript` in `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🧪️tests/🔬️rust-package-commands/🟦️.ts:28–45` requests `withRepositoryPublishedCargoExecutableV1` for the exact manifest, executable and original build mode, then validates and publishes the resulting font asset. That reader verifies physical owner, inventory, runnable file and digest before pinning; it is not a general executable search.

Read-only inspection of the observed mounted compiler backing found a prototype publication under manifest key `632a4c57d2304c4d2912`, with the expected owner marker, but no release publication at that key (20261226T211508839Z-26930-oqqdm1). The prototype executable and marker are dated 2026-12-20 (20261226T211516546Z-30781-czqere); that is not proof of current source identity, and its mode does not satisfy a release request. The inspection is not an owner-issued currentness proof.

No target-specific storage budget or current exact release executable was established. The supported route is the already-owned build acquiring its declared compiler backing/headroom, or an independently owner-verified current release publication if one becomes available. No budget or cache was changed.
