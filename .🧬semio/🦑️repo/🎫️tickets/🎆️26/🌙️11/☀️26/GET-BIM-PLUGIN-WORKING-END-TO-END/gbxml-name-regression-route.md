# gbXML Name Regression Route

The new case is `original_names_memo_preserves_global_collisions_and_retires_after_cancel` in `🚪️io/📤️export/🌿️gbxml/🧪️tests/🔬️unit/🦀️.rs`. It exercises actual `OriginalNames`, normalized and suffixed collisions, repeated keys, cancellation and retirement. It is included by the `🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` test module owned by `semio-s-artifact-bim-model-tests-5`, which depends on the gbXML crate with `testkit` as a dev dependency. The production gbXML crate manifest does not mount this test file. The observed installed `repo test-file --dry-run -- <gbXML unit file>` refused: it could not verify a Cargo test target. Do not treat that dry-run as a test.

The smallest established repo-managed fallback is the one-package, one-job native test below; the substring filter is unique in the current tree. Verify the resulting Cargo output actually names one passing test, rather than zero filtered tests.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked \
  --manifest-path '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml' \
  -p semio-s-artifact-bim-model-tests-5 --lib original_names_memo_preserves_global_collisions_and_retires_after_cancel
```

The filter limits test execution, not the package's dependency compilation or native test-binary link. The manifest's normal host `cfg(test)` route and testkit dev-dependencies provide the test seam; the current Wasm component was built as a `wasm32-wasip2` product, not this host test harness. Its built output cannot itself run the Rust unit test. Existing shared native units can be reused only when the managed cache validates their target, toolchain, inputs and feature keys; no native hit or incremental duration has been observed. No supported Wasm unit-test runner or direct reuse of the final Wasm was established. No build or test was started.

The refusal is a test-file ownership discovery limitation, not absence of a Rust test owner. `🔬️test-file/🧭️runner/🗂️workspace/🦀️.rs::select` restricts additional candidate manifests to the first two ancestor domains of the requested file. The actual tests-5 owner lives in the separate `schema/inferences` subtree, so that bounded search does not consider its explicitly wired mirror. An authority-checked explicit test-owner mapping or equivalently bounded mirror discovery would improve the normal file route; this audit did not change it or infer permission for an unbounded workspace scan.
