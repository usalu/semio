# 🩹 First Errors of `semio-framework-repo-cargo-broker` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m13 at 2026-12-19T11:03:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cargo-unit-hashes-policy -p semio-framework-repo-cargo-unit-hashes-relief -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cargo-spill -p semio-framework-repo-cargo-receipts -p semio-framework-repo-command-new -p semio-framework-repo-cargo-request -p semio-framework-repo-profile -p semio-framework-repo-build-catalogue -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-remote-cache-status -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-http -p semio-framework-repo-fleet-tls -p semio-framework-repo-fleet-identity -p semio-framework-repo-remote-execution-status -p semio-framework-repo-fleet-output -p semio-framework-repo-fleet-readiness -p semio-framework-repo-capacity-command -p semio-framework-repo-disk-admission -p semio-repo-build-profile -p semio-framework-repo-sealed-status`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:368)

```text
error[E0600]: cannot apply unary operator `!` to type `()`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:368:13
    |
368 |     assert!(!shared.schedule(&mut book));
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:371)

```text
error[E0600]: cannot apply unary operator `!` to type `()`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:371:5
    |
371 |     assert!(shared.schedule(&mut book));
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:372)

```text
error[E0600]: cannot apply unary operator `!` to type `()`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:372:13
    |
372 |     assert!(!shared.schedule(&mut book));
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
```
