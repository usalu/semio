# Native composer source admission

The held `bim-desktop` build refused `semio-plugin-instance-app`: 41,847 bytes was the remaining aggregate unit budget, not a per-file ceiling. A conservative inventory of its native non-test mounted sources in the held tree is 264,083 bytes against 262,144, a 1,939-byte excess. Current live source additionally mounted a root-read owner; merely splitting files within the same unit cannot solve the aggregate. The composer mount is unconditional and affects wasm too.

The complete Original-bound root-read owner, Store authority validation, staged admission and paid retirement now reside in the existing child-owner crate. The instance preserves its public entrypoints as thin delegations; the lower owner retains private fields and lends its immutable read only to the same Original caller. Paged query custody remains in its original crate. No limits or manifests were altered.

Current conservative native non-test inventories are 259,859 bytes for instance-app and 109,837 for children, against each declared 262,144-byte limit. These manually enumerated inventories are not cfg-aware compiler receipts. The affected Rust files passed pinned rustfmt syntax parsing; no Rust typecheck, unit test or actual source admission ran. The existing language-neutral root-source identity fixture remains in use. A fresh capture and real native and wasm admission are required.

## Actual browser source admission

The normal React command from sealed capture `6d0fb7910d285e6661c1113301b4277b3ee4dad438f933304f610a341dab17c1` admitted all 1,099 Cargo source units. It admitted `semio-plugin-instance-app` as unit 517 and `semio-plugin-instance-children` as unit 518 with the authored bounds. The build proceeded into compilation. This proves browser source admission for the structural repair. Native renderer admission, the integrated guest link, and runtime verification remain pending.

The same sealed generation also passed native stdio source admission for all 828 Cargo units. Its instance-app and child-owner units were 516 and 517, and Cargo proceeded to compile the native test graph. The separate WGPU renderer graph and both test binaries remain to be verified.

## Native compilation of the repaired crates

Stdio Cargo emitted both repaired libraries in exact lane `pd493df`. The output hashes match the artifact keys. Compiler dep-info identifies the moved root-read owner and the delegating root-read source in the sealed `bim-integrated` checkout.

- `semio-plugin-instance-children` produced 190,280 bytes with SHA-256 `9441045edceac0be39106a8fd5b289a79d5ab1d465d50cbafde353610dc32ec1`.
- `semio-plugin-instance-app` produced 100,712 bytes with SHA-256 `299641b970a7849bc5262a9c98923bae66fac4b0ede3ffa432d77a489650231d`.

This verifies native compilation of the repair. Stdio test execution, the Wasm link, and native desktop presentation remain pending.

## Wasm compilation of the repaired crates

Cargo run `wJetTLR` emitted both repaired libraries for `wasm32-wasip2` from the sealed `bim-integrated` checkout. Each file matched its recorded output SHA-256. The compiler recorded the same root-read source BLAKE3 checksums as the native build for both the moved owner and the delegating source.

- `semio_plugin_instance_children` produced 63,676 bytes with SHA-256 `da7449ee460eb7c110374ea125dd2fd12ef856c305e73e1743d2b37a98a90ef9`.
- `semio_plugin_instance_app` produced 39,920 bytes with SHA-256 `633342cf2ae592386a780e79b6e60457fa50a801fcb2ea8bbcf1f6eb0dca87c4`.

The full guest link and browser and desktop acceptance remain pending.
