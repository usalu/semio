# Targeted native validation route

Both package manifests explicitly belong to the root workspace. The supported Cargo ingress can close a package-selected command to its path-dependency closure: closeCargoInvocationV1 builds a generated workspace, derives and settles a root-based lock, and adds locked. closePreparationV1 first tries offline and can retry the lock settlement online. It falls back to the whole workspace if selection, manifest closure, lock or path conditions fail. Its closure explicitly includes all dependency kinds and test dependencies, so the resulting dependency set is not necessarily tiny. An online lock settlement and the later fetch can still download missing selected dependencies.

The prerequisite is stronger for fresh retained or held source: cargoPreparationUsesClosureV1 returns false whenever retained or held, and the retained branch invokes fetchRetainedCargoLockV1 for the whole workspace lock. Therefore a package flag alone does not establish that the previously observed 285-crate fetch can be avoided on the fresh-cut route. No supported no-prefetch override for that route was identified and no heavyweight validation was launched. Do not circumvent the held source contract or claim success until a closure receipt and actual selected execution prove it.

A supported conditional direct live candidate, using the explicit nonvirtual package manifest, is:

```
repo cargo --store=shared --configuration=prototype -- check --manifest-path 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/Cargo.toml --lib --tests
repo cargo --store=shared --configuration=prototype -- check --manifest-path 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml --lib --tests
```

Proof prerequisite: the command must run with a non-retained, non-held preparation, derive a closed workspace and report its closure rather than the whole-workspace fallback. This has not been demonstrated for the current checkout and dependency cache; it may still fetch missing closure crates. It checks compiling test targets, not behavioral success or an exact fresh immutable cut.

For behavioral verification the supported focused selectors are:

```
repo test-rust --no-merge -- semio_os_store_backbone::replay_large_source::tests::indexed_pages_seal_exact_extent_and_return_original_owners semio_os_store_backbone::replay_source::tests::original_pages_issue_distinct_authorities_and_close semio_os_store_backbone::replay_ordinary::tests::ordinary_admission_reborrows_the_real_sealed_large_source semio_os_store_backbone::replay_ordinary::tests::single_original_row_requires_exact_terminal_and_document_binding
```

The runner selects the smallest package and exact test filters, but its normal policy routes through repo cargo and does not itself establish that preparation is closure-only. The bin-03 parent replay test is additionally needed to exercise the derived probe; confirm its test target and all fixture and source identities before trusting a passing result. Restored source, atomic header and current checkout must remain stable throughout; recheck current owner and source digests and capture the actual compiler and test receipts. Prior cancellation was not a test result.
