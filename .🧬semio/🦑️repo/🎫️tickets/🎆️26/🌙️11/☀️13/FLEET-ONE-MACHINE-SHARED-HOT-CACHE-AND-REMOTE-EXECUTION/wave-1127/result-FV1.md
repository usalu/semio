ready to land: /Users/ueli/semio-wave-sp/1204/FV1/stage-a (FV1a, after N4b,TT1b) and /Users/ueli/semio-wave-sp/1204/FV1/stage-b (FV1b, after TT1b); stages 3 and 4 are planned below, not built

# FV1 (12/04): fleet test truth

Queued as `FV1a` (11 files) and `FV1b` (6 files). Precheck: both `OK`.

## Where skipped became passed

- `testFileResultV1` in `🔬️test-file/🟦️.ts` set the aggregate status to `failed` only when a row failed, else `incomplete` or `passed`. A remote row `skipped` (the worker's unmet managed Rust) or `passed` with `unverified` counted as passed.
- `🏃️run/🟦️.ts` (the `ran` branch) kept those remote rows unchanged unless `--remote-only` was set. `--remote-only` already turned them into failures, but it did not check an executed case count.
- Reproduced red on the old code: a `skipped` remote Cargo row aggregates as `passed` (exit 0). Green on the new code.

## Stage A (FV1a): remote results prove or fail (item 1)

- New module `🔬️test-file/🧾️remote-truth/`: schema (closed kinds), its own en/de catalogue `test-file-remote-truth`, the pure classifier and a one-line verdict.
  - Kinds: `verified`, `failed`, `skipped`, `unverified`, `not-run`, `zero-case`, `missing`.
  - A pass is proven only with no unmet need and an executed case count above zero. A Cargo or case row must carry a count. A shared row is proven by its peer. An expected route without a row is `missing`.
- `testFileResultV1` is the invariant: a remote row (`ranOn`) that is unproven and not failed makes the aggregate `failed`, never `passed`. A local skip keeps its own meaning.
- `🏃️run/🟦️.ts` judges every `ran` outcome against the routes of the file. If any row is unproven and none failed, the outcome becomes `local` with reason `remote-unproven` and the typed line in the language asked for (en/de).
  - Without `--remote-only`, the file runs here (an honest redo instead of a pass). With `--remote-only`, it fails with the same line.
- Honest fixtures: two existing tests had remote rows that did not match their routes (suite "plain" for suites "one"/"two", mode "plain" for a cargo route). They only passed because identities were never compared. Both now return rows that match. The fixture case `local-optional-skip` (remote skip passes) is removed and replaced by tests that assert the opposite.
- Independent oracle: a Python model (`🐍️.py`) on 15 hand vectors, including the 12/04 incident, plus 400 seeded results. Python was the pinned 3.14.4.

## Stage B (FV1b): native Cargo admission (item 2)

- Cargo test files already declared the managed `rust` need through their runner. A worker that lacked it still tried to install it (`repo tools setup toolchains rust`) inside the request, which is the likely hour. It also did not check the workspace.
- A worker answering a remote request now only verifies (`checkoutTestWorkerNeedsPortsV1`, `provisioning: "never"`). A missing pin answers the typed `unmet` at once, and the client asks the next machine or ends with `no-capable-worker`. Local runs still provision.
- The runner `cargo-test` now also needs the condition `cargo-workspace` (new closed kind `workspace-files`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` under the root). The schema and policy are extended.
- Python oracle: the condition on all 8 subsets of the three manifests, and the verified/missing split of tools. Worker wiring is observed with a fake `repo` that records its arguments: two `tools verify rust` calls and no `setup` for the worker, `setup` for a local run (skipped on Windows).
- I could not read the 12/04 worker logs, so "the hour was the installation" is an inference from the code path (worker needs check, then the nested run), not a measurement.

## Proof (worker: this machine, overlay `boot-FV1`, nice 15, direct bun, pinned Python)

| Run | Result |
| --- | --- |
| remote-truth (5 tests) | 5 pass, 495 expects; old core file: the aggregate test is red |
| `🌐️remote` tests | 26 pass (3 were red before the fixtures were made honest) |
| suite-remote, overlay-policy, store-full | 4, 3, 3 pass |
| cargo-admission (4 tests) | 4 pass |
| `🧰️needs` tests, offload checkout-test tests | 12 pass, 35 pass |
| `🧪️tests/🟦️.ts` (47) | 40 pass, 7 fail at the default 5 s under load 45-60. Each of the 7 passes alone with `--timeout 90000` and the pinned Python (3 slow routing laws), and the 4 Vitest-ownership laws also pass on live. None touches the remote path |
| `⏱️running-budget` | 1 failure, `a real scheduler holds Cargo test-file outside capacity`, also fails on live |
| Stage-restricted tsc over the 9 .ts stage files | 0 errors in stage files (1 error in the unrelated `📸️snapshot` file) |

Not run: `repo land check`, anything on a real worker, the Rust gates. The overlay is deleted.

## Stage 3 (planned): one complete status per remote test

- Owner: the same module. Add schema `RemoteTestStatus` to `🧾️remote-truth`: `source` (replica cut and file sha), `worker`, `toolchain` (managed ids verified, from the `unmet` answer and the worker's proven needs), `cases` (`pass+fail`), `capacityDelayMs`, `lastProgress` (ms since the last streamed chunk), `firstFailure` (`truth.first`).
- Produce it in `🌐️remote/🟦️.ts` from the `done` outcome and print it as the last line of `run.remote-done` (en/de) plus one `remote` object on the JSON row.
- Missing pieces: the client outcome (`offloadCheckoutTestV1`) does not return the cut and the last-progress time. Add both fields to `CheckoutTestOutcomeV1` and to the checkout-test schema after WC1 lands (WC1 edits that client and schema; stack on its tree files with `after: WC1`).
- Tests: a table of outcomes in Python oracle form, as in stage A.

## Stage 4 (planned): one source proof for a batch

- Today each `ask(file)` in the parallel lanes of `runTestFileRoutesV1` makes its own `fleetCheckoutReplicaV1` cut and a local snapshot (`replica.cut` per attempt in the client), so three tests take three captures, and one timed out on the exclusive capture lease.
- Plan: the remote port builds one immutable source proof per run (`createTestFileRemoteV1`: one `cut` and one digest map for all selected files, taken before the first lane starts) and passes it to `offload` as `input.proof`. The client uses it when present and never re-captures. Each selection is still dispatched independently. A cut that falls behind the live replica is a typed drift error naming the files that changed, not a new capture.
- Needs: `after: WC1` for the client and schema; a test with three parallel files that counts captures (expect 1).

## Left open (named, not done)

- A local skip for an unmet need (non-remote) still aggregates as passed; its fixture documents the intent (optional local tool). Change it only with the owner's decision.
- `remote-operation test-file` (`⌨️command`) has its own strict predicate; it does not check an executed case count. It can call `remoteTruthV1` once FV1a has landed.
- WC1's compatibility predicate is untouched.
