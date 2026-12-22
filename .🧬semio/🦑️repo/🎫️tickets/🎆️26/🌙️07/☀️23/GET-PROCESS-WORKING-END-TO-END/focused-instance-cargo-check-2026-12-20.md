# Focused Rust check route

`repo cargo --help` documents the repository-managed shared-store selected-crate route:

```sh
repo cargo --store=shared --configuration=prototype -- check -p semio-plugin-instance-members --lib
```

The `semio-plugin-instance-members` manifest at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📦️packages/🦀️rust/Cargo.toml` directly depends on `semio-plugin-instance-typed-ops`, whose manifest is in `🧵️instance/🧾️typed-operations/📦️packages/🦀️rust`. A successful host check therefore typechecks both normal dependency paths without component code generation; target-specific WASI gates remain unproven. Do not select `--fresh-lane` if normal reuse is desired. The route remains subject to ordinary repository admission and exact snapshot requirements. Its actual reservation, startup, elapsed time, and eligible worker are not established; no compiler was launched to obtain an estimate.

For target-specific verification, the same managed selected-package ingress accepts Cargo arguments, but the prior WASI check requested 4582 MB and did not start. No lower reservation or worker was verified, so it is not evidence of a faster currently runnable path. This focused check is not a full Process component or runtime/browser acceptance.
