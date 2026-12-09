# repo-graph-producer source-boundary check (dec07)

Crate: `semio-framework-repo-graph-producer`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/` (manifest in `📦️packages/🦀️rust`). Limit maxSourceBytes=262144, not raised.

## Findings (08:06-08:25 CET)
- The crate is no longer over the size limit. Its present sources total about 133 KB (all `*.rs` beside `🦀️.rs` plus `🧪️tests`). No split was needed, so I changed no source, lock or build-owners file.
- The gate now fails for a different reason. `repo capacity run --memory=3000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-graph-producer --lib --no-run` printed:
  `Rust source .../🕸️graph/🏭️native-producer/🦀️.rs: module targets has no single matching file` (exit 1; snapshot sha256:9bcc0b79b2f3).
- Cause: `🦀️.rs` still declares `pub mod targets;` and `assembly.rs` and `🦀️.rs` still use `targets::Owner`, `targets::normalize` and `targets::script_basename`. Both `native-producer/targets.rs` and `🧪️tests/targets.rs` (declared as `[[test]] name = "targets"` in the manifest) are absent from the tree. The dir mtime is 07:30:01, when a peer rewrote `assembly.rs`, `custody.rs`, `policy.rs`, the `Cargo.toml` and the schema/runtime files. The peer note `REPO-RUST-CONTROL-PLANE-END-TO-END/graph-inputs-inference.md` (12/06) describes `targets.rs` (target defaults/policy, cache classes, build modes, native inputs) as a new file and `🧪️tests/targets.json`. None of these exist in the tree. The crate is untracked in git, and I found no copy of the file anywhere (no new sibling crate either, no Cargo.lock entry).
- Most likely a peer is mid-move of `targets.rs` (about the size that pushed the closure over 256 KiB) into a sibling crate and had not finished. I did not recreate the module: its contents are unknown to me and a guess would overwrite the peer's work.

## Next step
Whoever moved `targets.rs` must finish: add the new sibling crate (own taxonomy folder), re-export it as `pub use ... as targets` (or restore the file), restore `🧪️tests/targets.rs` or drop the `[[test]]`, add the crate to the root `Cargo.lock`, and run `repo ./📜️script.ts verify build-owners sync`. Then re-run the proof command above (without `--no-run`). Native CLI build afterwards: `repo run repo-mcp:build --configuration=prototype` (no install).

## Changed files
None (this note only).
