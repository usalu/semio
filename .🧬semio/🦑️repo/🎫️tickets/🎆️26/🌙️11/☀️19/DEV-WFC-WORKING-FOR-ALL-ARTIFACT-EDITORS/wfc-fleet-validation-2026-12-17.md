# WFC Fleet validation, 2026-12-17

Attempted one bounded Fleet test on g1-m17 using the registered test-file operation and the held native-transpiler scheduler regression. An initial invocation without the literal argument separator was rejected by the CLI parser (session 99070, exit 2: the argument is not allowed for test-file: paths). The corrected invocation was:

`repo fleet run test-file --on=g1-m17 --seconds=120 -- '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/🧪️tests/held-scheduler.test.ts'`

It refused before worker execution (session 27861, exit 2): “no worker could take the operation: launcher-bound fleet reader unavailable”. No remote test or Cargo build ran; no further Fleet operation was submitted after that admission refusal. Existing local test evidence remains in wfc-native-transpile-scheduler.md.

The separate Bitmap funded/cancellable regression is registered via repo test-file as documented in bitmap-solver-native-test-preflight.md, but needs native Cargo setup and compilation and was not submitted.

## Retry

Retried the same registered request with `--seconds=90` on 2026-12-17. It exited 2 before worker execution: `scheduler has no registration for g1-m17` (run 20261217T084125891Z-52917-hwnw0e). No test or local build ran.
