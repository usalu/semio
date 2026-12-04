# Native Selected Project Output

An ordinary `repo show project <name>` now sends the selected project from the admitted graph to the existing Rust project renderer. This covers the ordinary fresh and reused/pinned graph paths. For a record beyond the finite worker envelope, the same issued graph phase uses the owned Rust JSON stream and waits for output delivery. Graph policy, selected build tool, owner closure, bound generation digest, and locale resolution stay with their existing owners. A request using `--file` keeps the diagnostic artifact publication path. The earlier explicitly current sealed-project path stays independent.

## Proof

The isolated process fixture in `verify-public-input-fixture.ts` materializes the language-neutral declared-inputs graph’s owners, closes their original selected admission, and publishes the resulting graph through the real artifact writer. Its retained CLI enters the actual query module under a cache reader issued from the original invocation. It verifies physical owner manifests and binds the published SHA-256. The fixture selects the actual compiled Rust graph worker through the registered `repo` tool when enabled. The TypeScript renderer and ECMAScript JSON serializer independently supply the original expected bytes.

- Before the route change the proof recovered exactly the original project JSON and failed on the missing native worker profile. The final retained-launcher fixture passed 19 assertions, including byte comparison in English and German, explicit `--tool=nx` on the same bound graph, unchanged `--file` publication, rejected digest substitution, and the original unknown-project error without stdout.
- The maintained graph-projection suite ran against the same compiled Rust worker and passed all six tests and 108 assertions, including the oversized selected project’s finite refusal and exact streamed SHA-256, independent Ajv and ECMAScript oracles, and stream byte order and cancellation.
- The maintained current-policy suite passed eleven tests and 194 assertions, including English and German typed refusals, normal sealed project lookup, and independent Python projection.
- The isolated public command binds a reused generation. The explicit tool test checks the routed argument and projection on that graph. Fresh tool-specific inference and installed frontend activation require separate verification.

## Repeat

```sh
export SEMIO_NATIVE_STORAGE_BACKEND=directory-partition
export SEMIO_PRIVATE_REPOSITORY_PARENT=/Volumes/semio-input-proof
export SEMIO_TEST_ARTIFACT_DIR="$SEMIO_PRIVATE_REPOSITORY_PARENT"
export SEMIO_TEST_SANDBOX="$SEMIO_PRIVATE_REPOSITORY_PARENT"
export SEMIO_PROOF_PROJECT_ONLY=1
export SEMIO_PROOF_PROJECT_WORKER="$PWD/$G/dry-refusals-worker/repo"
export SEMIO_PROOF_RETAINED_REPO="$PWD/$G/inputs-public-stage/repo-build"
"$G/recovery-seed/repo" --lang=en tools exec --light bun -- test --timeout 240000 -t 'public show project' "$PWD/$T/verify-public-input-fixture.ts"
```
