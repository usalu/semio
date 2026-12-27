# 🧪️ Three reds of the unit-cache suite in the `5a5-1` gate (agent `growth`, 26 December, 22:30 to 22:45)

Each test was run alone by name (`repo tools exec bun -- test <file> -t <name>`), niced, one at a time, host load 47 to 53. Staged state: overlay `~/.l/3f08/warm-1` of the landing (its `core.ts`, `script.ts` and test file equal the stage).

| test | alone on live | alone on the staged state | in the whole file under load |
|---|---|---|---|
| build script runs are shared between lanes | pass, 106 s | pass, 116 s | 240 s timeout |
| focused crate compiles incrementally | pass, 65 s | pass, 24 s | empty `incremental` folder |
| cache hits are reported to the build broker | pass, 45 s | pass, 30 s | 0 units at the broker |

- No test is red because of the batch when run alone. No fix stage was made.
- Build scripts: load. The later "expected 0, received 1" and the unhandled error follow from the killed processes.
- The other two also failed in three whole-file runs earlier today on 5a3 + 6a (with and without `remote-charge-stage`). **Not measured:** the whole file on live. So load against order dependence (from the file or from 5a3) is not settled for them.
- The discriminating run is the whole file once on live (about 11 minutes).

## Cause, confirmed (23:00 to 23:25)

- Under the test-file runner the test's compiles were offloaded to the real fleet. Instrumented whole-file run on `5a5-1`: `miss leaf2 … incremental:lane offloaded:semio-g1-m08` and `…m16`. The local `incremental` folder exists and stays empty. `SEMIO_UNIT_CACHE_REMOTE=off` stops the remote cache, not offload.
- Lane `f1` has one `incremental` folder only; the empty one of lane `f2` is outside the `find`.
- Alone and after the 12 earlier tests through `repo tools exec`, the test passed: those runs did not offload.
- Fix in `5a5-1-stage/tree`, test file only: every test session sets `SEMIO_OFFLOAD=never`. `common-batch-7-stage` does not write the file.
- Whole file with the fixed stage: see the count below.
- **Open, not fixed (product):** the wrapper has no rule that keeps the focused crate here, so a focused build can be offloaded and then keeps no incremental session. Proposed: `offloadAllowed` refuses a unit with `-C incremental` whose crate is in the focus (`📜️script.ts`, `📜️core.ts`), with its own test that leaves offload on.
 30 pass  0 fail 