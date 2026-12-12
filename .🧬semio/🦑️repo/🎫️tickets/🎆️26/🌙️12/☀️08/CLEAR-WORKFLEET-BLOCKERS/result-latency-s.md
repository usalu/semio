# Result latency-s: single-file `repo test-file` takes 10 to 13 minutes

## Finding

The 185k-file source clone is not the dominant cost. Per-run timelines show three costs in this order:

1. **Remote offload bounce loop: 400 to 660 s per file.** This is the dominant cost.
2. **Snapshot base-lock queue: 60 to 120 s per run.** Cold-lane clones add 135 to 208 s on top, held under the same lock.
3. **CLI boot, sealed-implementation promotion and the gate: 10 to 85 s** under load 55.

The test itself runs 0.7 to 28 s.

### Timelines (run logs in `.cache/f/runs/<id>/`, plus timestamped probes)

| Run | Total | Promotion | Snapshot | Remote offload | Test |
|---|---|---|---|---|---|
| `…T123159…-nv39f3` (2 files, build-sealed) | 1003 s | n/a | 207.8 s: cold lane repo-5 whole clone, 197092 entries | ~750 s of 787 s `test-file` stage: "running on another machine / waits for a machine" repeated 7 times, then `no-idle-machine`, run here | 10.1 s + 27.7 s |
| `…T121828…-xbieix` (leaked-processes) | 348 s | 57.9 s + 16.9 s | 135.2 s: cold lane repo-3 whole clone | ~100 s of the 108 s stage | 2 s |
| `…T124835…-uj8ahk` (toolchain) | 676 s | 32.3 s | 9.2 s (warm lane, 8 copied) | ~597 s (8 notices pairs, then `no-idle-machine ... not-ready`) | 0.7 s |
| probe `before-1` (status test, load 55) | 217 s | n/a | CLI boot 84 s, then 120 s base-lock wait that timed out (`snapshot-base-lock-busy`), ran on the live tree | 8 s | 4 s |
| probe `before` (shared-generation test, old tool) | 806 s | n/a | 9 s boot + 121 s base-lock queue | 663 s, with timestamps: stage flips at 141, 144, 307, 393, 556, 703 s | 5.6 s |

### Root causes

1. **Bounce loop (dominant).** `offloadCheckoutTestV1` ships the file with `deadlineMilliseconds = budget + 120 s`, which is the whole running budget of the file (about 1000 s). When a worker declines or drops the action, the scheduler requeues it. The stage goes EXECUTING -> QUEUED -> EXECUTING again, and each bounce costs 85 to 165 s under load. Nothing capped the bounces, so a 4 s test waited until the fleet gave up with `no-idle-machine`. Every one of the ~20 agents repeated this independently, because nothing remembered that the fleet had just had no headroom.
2. **Base-lock serialisation.** `snapshotAcquireV1` holds the exclusive base lease for the advance and also for the lane refresh.
   - A cold lane clone (135 to 208 s) blocks every other command. After the 120 s `lockWaitSeconds` those commands fall back to the live tree.
   - The shared-generation shortcut (`snapshotSharedAdvanceV1`, a peer's generation that began after my arrival) was disabled whenever the command named any path. `test-file` always names its file, so every run advanced the base serially, 9 to 60 s each.
3. **Lane pool of 8** against up to 20 concurrent agents. Surplus commands take `repo-<pid>` lanes that are cold and pruned again, so each pays a whole clone under the lock.

## Fixes (all clean, no compat shims)

1. **Requeue cap for unqueued test files.** New policy `wait.maximumRequeues` (1) in `🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json`.
   - `🔌️client/🟦️.ts` counts EXECUTING -> QUEUED returns through a dedicated placement `AbortController`. On exceeding the cap it aborts the operation and returns `local("no-idle-machine", detail.bounced)`, in English and German.
   - Queued gates (`queue:true`) are unchanged.
2. **Fleet-saturation memo.** `wait.saturatedSeconds` (120) and `wait.saturatedFile` (`offload-test-saturated.json` in the memo root).
   - `🚦️gate/🟦️.ts` has new `checkoutTestSaturatedV1` and `recordCheckoutTestSaturationV1`, and `checkoutTestGateV1` takes `saturated`. It returns `fleet-saturated`, so no remote attempt is made within the window. Mode `never` keeps its own reason.
   - `🔬️test-file/🌐️remote/🟦️.ts` records the saturation after any `no-idle-machine` outcome and passes the memo to the gate. One saturated moment now costs one attempt per machine per 120 s, not one per file and command.
3. **Shared generation for named paths.** New `snapshotNamedInSyncV1` in `📸️snapshot/⏩️advance/🟦️.ts`.
   - `snapshotAcquireV1` shares a peer's generation when the command names only files whose live identity equals the manifest row (or both are absent). Named directories still force an own advance.
   - A test file the caller just edited is still verified against the live tree, so correctness is unchanged.
4. **Lane pool 8 -> 20** (`📸️snapshot/🔣️.json` `storage.maximumLanes`), matching the fleet concurrency cap. Surplus commands no longer create cold `repo-<pid>` lanes.

Not changed:
- **Capacity admission.** It was never the wait: `admitted test-file: 1 job(s), 512 to 1180 MB` appeared within 0.1 to 0.5 s in every run, and `waitedMs` was 148 in the one that reports it.
- **Lane refresh outside the base lock.** This would need reader/writer semantics on the base tree, which an advance mutates in place. That is a larger redesign, so I left it.
- **Latency budget.** `repo bench latency` already budgets `test-file` (`wallMs 45000`, `source 3000`, `other 4000` in `📏️incremental/🏎️bench/⏲️latency/🎯️budgets/🔣️.json`). A 600 s remote wait trips it, but it only means something on an idle reference machine. At load 55 it would fail for unrelated reasons, so I did not run it.

## Tests (regression)

- New `🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🏓️bounced-placement/🟦️.ts` has three tests: bounce cap aborts and goes local; a placed file is not interrupted; saturation memo window and gate behaviour.
- `📸️snapshot/🧪️tests/🤝️shared-generation/🟦️.ts` gains the `snapshotNamedInSyncV1` test: in sync, edited, absent on both sides, absent from the manifest only, excluded path, missing manifest.

## Verification (real runs, same machine at load ~55)

- `SEMIO_TEST_FILE_OFFLOAD=never repo test-file -- …/🏓️bounced-placement/🟦️.ts`: PASSED, 3 pass, 0 fail (after fixing one off-by-one in my fake stage emitter).
- `repo test-file -- …/🤝️shared-generation/🟦️.ts`: PASSED, 2 pass, 0 fail, including the new test.

Before and after on the same test file (`shared-generation`), offload mode `auto`:

| | Total | Remote step | Snapshot | Test |
|---|---|---|---|---|
| Before (old tool) | 806 s | 663 s | 121 s lock queue | 5.6 s |
| After, 1st run | 99.9 s | 10.7 s | 76 s lock queue | 2 s |
| After, 2nd run (saturation memo) | 74.9 s | 0 s (no attempt, `fleet-saturated`) | 61 s lock queue | 2.1 s |

Caveat: these are single samples under heavy load. The "before" run depends on the fleet state at the time and bounced 6 times, so the before and after totals are not a controlled comparison.

## Remaining overhead and follow-ups

- **Base-lock queue wait, 60 to 76 s.** Each advance rewrites and re-digests the 56 MB manifest (197k entries). Making `snapshot.base.manifest.*` incremental (append-only manifest with a periodic digest) would remove most of it.
- **Cold clones under the base lock.** Reader/writer locking is needed to move them outside.
- Existing lanes `repo`, `repo-2` to `repo-5` are warm. The pool only grows as concurrency needs it.
- The `repo` CLI runs a sealed, promoted implementation. Edits reach runs only after the next promotion, which the first run after my edits triggered, so the "before" samples above that ran earlier used the old code.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json`
- `…/🔬️checkout-test/🔌️client/🟦️.ts`
- `…/🔬️checkout-test/🚦️gate/🟦️.ts`
- `…/🔬️checkout-test/🧪️tests/🏓️bounced-placement/🟦️.ts` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts`
- `…/📸️snapshot/🔣️.json`
- `…/📸️snapshot/🧪️tests/🤝️shared-generation/🟦️.ts`

Scratch (timestamp wrapper `ts.py` and timestamped run logs) is under `🗑️generated/latency-s/`.
