# 🩹 First Errors of `semio-framework-repo-cargo-jobserver` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:12:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-repo-cache-custody -p semio-framework-repo-dependency-ownership -p semio-framework-repo-command-schema -p semio-framework-repo-cargo-jobserver -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-image-shards -p semio-framework-repo-cargo-unit-hashes-kick -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cli-build-request -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-tls -p semio-framework-repo-disk-admission -p semio-framework-repo-build-reporting -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-cli-graph-reset`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🎰️jobserver/📦️packages/🦀️rust/../../🦀️.rs:218)

```text
error[E0432]: unresolved import `channel`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🎰️jobserver/📦️packages/🦀️rust/../../🦀️.rs:218:5
    |
218 | use channel::Channel;
    |     ^^^^^^^ use of unresolved module or unlinked crate `channel`
    |
    = help: if you wanted to use a crate named `channel`, use `cargo add channel` to add it to your `Cargo.toml`
```
