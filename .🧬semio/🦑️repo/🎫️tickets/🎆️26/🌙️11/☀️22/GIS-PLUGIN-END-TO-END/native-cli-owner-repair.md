# Native CLI Owner Repair

Installer cut `7fed68fccde5` failed with unresolved CLI imports after a partial native owner split. The live CLI now mounts the actual existing build-request and cache-status owners, and session, fleet and test-rust owners whose current files still depend on the CLI parent via `super`. It links the already independent leases, serve and resident crates, and the graph-reset owner package registered separately by the coordinator. Reinstall uses the existing admission owner and the actual `entrypoint::command_words`; no launcher or cancellation policy changed. The graph provider modules were separately restored by another contributor in the live copy.

The language-neutral owner map verified the nine actual module/package locations and package names against an independent SQLite decision (`20261220T084521975Z-73044-ckgi84`). A read-only native closure scan was inconclusive: it refused the generated entrypoint until the real compiler preparation supplies it (`20261220T084556644Z-74990-yzk55x`). No Cargo compile was started here. Rust type correctness, complete package closure and end-to-end installation remain pending managed verification.

Current hashes:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` `c54a2683225d044bf86354ab2de4c6ce0cafc462008b9e66ec7e3f80061209ea`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` `386cc2a724a46eca604ad5b1c8ace4018e01dd9161fdd362562a14afface158c`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` `8f48f4617a80dc70dcbd36e38e6b08859bf2bb9e3d4b36002372ae9b2f9b6c57`
