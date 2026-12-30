# 🩹 First Errors of `semio-framework-repo-source-materialization` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:12:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-repo-cache-custody -p semio-framework-repo-dependency-ownership -p semio-framework-repo-command-schema -p semio-framework-repo-cargo-jobserver -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-image-shards -p semio-framework-repo-cargo-unit-hashes-kick -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cli-build-request -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-tls -p semio-framework-repo-disk-admission -p semio-framework-repo-build-reporting -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-cli-graph-reset`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/📦️packages/🦀️rust/../../🦀️.rs:117)

```text
error[E0317]: `if` may be missing an `else` clause
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/📦️packages/🦀️rust/../../🦀️.rs:117:5
    |
115 |   fn named_stamp(path: &Path, directory: bool) -> io::Result<Stamp> {
    |                                                   ----------------- expected `io::Result<Stamp>` because of this return type
116 |       let metadata = path.symlink_metadata()?;
117 | /     if metadata.is_symlink() || if directory { !metadata.is_dir() } else { !metadata.is_file() } {
118 | |         return Err(invalid("Original source ancestry required"));
119 | |     }
    | |_____^ expected `Result<Stamp, Error>`, found `()`
    |
    = note:   expected enum `Result<Stamp, std::io::Error>`
            found unit type `()`
    = note: `if` expressions without `else` evaluate to `()`
    = help: consider adding an `else` block that evaluates to the expected type
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/📦️packages/🦀️rust/../../🦀️.rs:130)

```text
error[E0317]: `if` may be missing an `else` clause
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/📦️packages/🦀️rust/../../🦀️.rs:130:5
    |
128 | fn file_stamp(file: &File) -> io::Result<Stamp> {
    |                               ----------------- expected `io::Result<Stamp>` because of this return type
129 |     let metadata = file.metadata()?;
130 |     if !metadata.is_file() { return Err(invalid("Original regular source required")); }
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<Stamp, Error>`, found `()`
    |
    = note:   expected enum `Result<Stamp, std::io::Error>`
            found unit type `()`
    = note: `if` expressions without `else` evaluate to `()`
    = help: consider adding an `else` block that evaluates to the expected type
```
