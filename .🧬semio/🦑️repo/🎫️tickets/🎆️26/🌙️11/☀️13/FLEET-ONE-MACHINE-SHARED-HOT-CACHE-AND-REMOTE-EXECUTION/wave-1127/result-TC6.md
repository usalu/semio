ready to land: TC1p (restage of TC1o; queue head, solo, precheck prints `TC1p OK`). Stage: /Users/ueli/semio-wave-sp/1206/TC6/TC1p/stage

# TC6 (12/06): why the land refused TC1o, and TC1p

## Root cause of the cad-budget red
- Test `the receiver funds exact CAD suite` (cad-budget.test.ts) got `refuse` instead of `run`. The stage's edit of that file is type-only (`options.stages?.[0]`, `onSpawn?.`, `onEnd?.`), so it cannot change behaviour.
- The refusal comes from the product code path the test drives: `awaitCheckoutRevisionV1` (offload/checkout-test/replica) wraps its wait in `runBoundedOffloadPhaseV1` with `milliseconds: wait===0 ? max(1, poll) : wait`. The test passes `waitMilliseconds:0, pollMilliseconds:1`, i.e. a 1 ms phase deadline. On a busy land host the phase times out before `replica.cut()` resolves, returns `last` ("behind", no cut published) and the worker refuses. So the test is a load flake of the live tree; the land ran it once under load with the stage and once (live baseline, 1094 ms) when idle, and blamed the stage.
- Fix (in the stage test file): `pollMilliseconds:1` becomes `pollMilliseconds:5000`. With `waitMilliseconds:0` the loop still returns after one pass, only the phase deadline is now 5 s, independent of load.
- Same test file on live and on the stage overlay, idle: 6 pass, 0 fail (before the fix too), which is why it looked stage-caused.

## playground-engines law (`⚡️caching/🧪️tests/🎮️playground-engines/🧪️tests/🟦️.ts`)
- The stage does not add/remove tracked files that the law reads (it reads `*📋️project.json`, `Cargo.toml`); the two new files are `.d.mts`. The law's own edits are type-only. The land only noted it as a post-apply law over tracked files (no git index in a land overlay).
- Proven in a stage overlay with live git index (`GIT_DIR` live, `GIT_WORK_TREE` overlay, short artifact dir because the fixture asserts paths <= 256 chars): 3 pass 0 fail. A first cold run failed with "Original Script deadline refused" at 24 s (the 20 s envelope; cold transpile), the warm rerun passed in the normal time.

## Restage
- Base of `slice-pool/🟨️.d.mts` had drifted on live (new `workers()` member); three-way merged clean (git merge-file), base rewritten. All 32 bases now equal live bytes.
- `stage.json` id TC1p; 34 files (unchanged count vs TC1o, which precheck accepted).

## Proof (overlay `boot-TC6` = live + TC1o stage, then the two changed files of TC1p copied in; proof-slot.sh TC6, nice 15, transpiler cache off)
- cad-budget.test.ts: 6 pass 0 fail (live and overlay).
- All 26 stage test files in the overlay: 20 green. Red, same as live or environment-only: broker (3, live red per land log), slice-pool overlay (1, live red), typecheck tests (declaration scanner + DRIFT LAW, live red per TC5), hub.test.ts (red only without SEMIO_TEST_ARTIFACT_DIR, green with it), build-producer (3 fail on overlay and, run now, identically 3 fail on live: "Recorded complete Source owner bindings required"), playground-engines law (green on rerun, see above).
- Not re-run: tsc (TC1o passed the typecheck gate; the TC1p delta is a number in a test literal plus the merged `.d.mts`, which only adds a member).

## Queue
- One atomic write each (tmp + os.replace): `TC1p` first line of `queue.txt`; `after` of H445A0q, U6e, LR1b, FR1e, A2g rewritten TC1o to TC1p; `solo.txt` TC1o renamed TC1p. No TC1o left. Precheck `python3 precheck/conflicts.py queue.txt 400` prints `TC1p OK`.

## Follow-up (not done)
- `runBoundedOffloadPhaseV1` with `wait===0` using a 1 ms deadline is a latent flake in the product: any caller with wait 0 can refuse under load. Owner of remote-execution should give wait 0 a real minimum or document it.

# TC1q: the product root cause, policy-driven (coordinator request, restaged in place)
Stage: /Users/ueli/semio-wave-sp/1206/TC6/TC1q/stage (path and id unchanged, queue line unchanged, after TC1p); precheck `TC1p OK`, `TC1q OK`.
- Schema first: `offload/🔬️checkout-test/🧬️schema/🔣️.json` gains `wait.passMilliseconds` (integer, minimum 1, required) and the policy value 5000 in the same file. The module constant is gone; `awaitCheckoutRevisionV1` reads `CHECKOUT_TEST_POLICY_V1.wait.passMilliseconds` through the existing loader: the bounded phase is `wait===0 ? max(passMilliseconds, poll) : wait`. `wait=0` still means one read of the cut, no waiting for a newer revision.
- Vector (`checkout-test/🧪️tests/🟦️.ts`): policy `passMilliseconds >= 5000`; a replica whose `cut()` takes 60 ms, 1 ms poll, `wait=0` returns `{held:true}` equal to a fast replica's answer (oracle); a slow replica with an older cut still names `behind` (`g1-m01`). The existing Ajv test of the policy against the schema covers the new field.
- Restaged from current live (the replica and test bases had drifted since the first TC1q).
- Proof, rerun after the coordinator restored `remoteExecutionAvailableMegabytesV1` on live (no stub anywhere; overlay rebuilt from live + TC1p stage, TC1q tree layered on top, all 3 TC1q bases equal live bytes; proof-slot.sh TC6): checkout-test tests + cad-budget 50 pass, 0 fail. With the replica file reverted to its base, the new vector fails (43 pass, 1 fail), so it guards the defect.
