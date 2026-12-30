# glTF native check and clipboard dependency

The current production Cargo manifests and glTF `Cargo.lock` show the same unconditional path for both relevant packages:

1. `semio-s-artifact-stdio-gltf-model-snapshot` (`♾️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml:18,42`) or `semio-s-artifact-stdio-gltf-model` (`♾️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml:21,47`) has a normal nonoptional dependency on `semio-s-artifact-stdio-json`.
2. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/📦️packages/🦀️rust/Cargo.toml:18,42` has a normal nonoptional `semio-plugin` dependency.
3. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/Cargo.toml:44,150` has a normal nonoptional `semio-plugin-operation` dependency.
4. That package manifest at `🔌️plugin/♻️cancellation/📦️packages/🦀️rust/Cargo.toml:21–22` selects `🔌️plugin/♻️cancellation/🦀️.rs`, which mounts the independently divergent `🔌️plugin/📬️completion/♻️effects/🦀️.rs` unconditionally at lines 301–302.

All packages and these dependency edges appear in the glTF workspace lockfile at version 0.1.0. Disabling default features, selecting `--lib`, or choosing one test does not remove these nonoptional edges. The recorded m17 caller mismatch can therefore still block a fresh native compilation of either narrow package. Exact cached units might be reusable only under the repository cache and Cargo freshness rules for their source and toolchain; prior logs do not establish an eligible hit for the current cut. The diagnostic manifest traversal in `cargo-prod-path-audit.py` includes optional and target-specific local dependencies conservatively, but the four edges above were separately inspected and are unconditional; no Cargo resolver or compiler was run.

For a **future** source-verified local check, the repository Cargo ingress supports the following narrow production selection (with the full glTF workspace path substituted for `GLTF`):

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --locked --manifest-path 'GLTF/Cargo.toml' -p semio-s-artifact-stdio-gltf-model --lib
```

This selects the scene owner and its snapshot dependency, but does not execute tests and does not avoid the clipboard module. The corresponding test selection changes `check` to `test` and appends the chosen harness filter after `--`. The existing fleet `cargo check` action is workspace-wide; the focused fleet test-file route still runs in a worker-held cut and must prove it includes the current files. `cargo carried` can select a package only if a complete admissible current source tree is available, and cannot bypass the unconditional dependency. The earlier failed cut and the historical completed artifacts are not evidence of this source. No build, worker submission, or source transfer was performed.
