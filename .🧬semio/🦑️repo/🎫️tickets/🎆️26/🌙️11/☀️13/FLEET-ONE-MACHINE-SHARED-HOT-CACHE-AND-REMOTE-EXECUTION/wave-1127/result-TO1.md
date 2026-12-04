ready to land: /Users/ueli/semio-wave-sp/1203/TO1/stage

# TO1 (wave 1203): load timeouts are judged by identity, the typecheck owner test runs on fixtures

Depends on `U3b,K1` (the gate file is the three-way merge of live + U3 + K1 + TO1; baseline files are U3's versions + TO1).

## Root cause
- The 60 s is not a bun default: the test declares `,60000` itself. Under load 60-80 it walked every `📋️project.json` under the producer roots of the live tree (`readWasmProducersV1(root, ...)`) and read the live taxonomy: 73 s.
- Why the gate stayed red after "41/41": the green rerun in `land-U3.txt` (line ~1804) was the baseline run on the LIVE tree. The gate never reran a named timeout against the same stage (only nameless crashes were retried), so a timeout at load was "green on live: caused by this stage". A second, independent red also counted: `typecheck/🏃️local` ran with 0 pass / 2 skip and is judged failed (not resolved here: live baseline ran 3 tests, 1 pass; likely env `SEMIO_TEST_NATIVE_TYPECHECK` or reduced grant 1026 of 1425 MB; U3b/K1 do not touch it).

## Fix
1. Test: the real-tree test is removed; `🔬️typecheck/🧪️tests/🏭️generated-owners/` holds fixture inputs (the real contract rows and wasm declarations, copied), 8 cases, a Python oracle (`🐍️.py`, independent path/prefix logic). Runs in ms.
2. Gate policy (schema-first, baseline `Policy.loadTimeoutPerCpuMinimum` = 2, texts en/de): `LandTestFailureV1.timedOut` (names that failed by per-test timeout, parsed from the runner output). In `landBaselineSplitV1` a red whose failing tests ALL timed out, not shared by the live tree, is
   - host load/CPUs < 2 (measured via `os.loadavg`, injectable `ports.host`): refused, "timed out while the host was not loaded";
   - loaded: rerun on the same stage; passes -> green but reported as warning `load-timeout` (en/de, in the gate lines and `split.loadTimeouts`), never silent; fails again -> refused "timed out again".
   Mixed failures (a timeout beside a real failure) and live-shared reds follow the old rules. Why not a runner-wide `--timeout`: explicit per-test timeouts (like this `60000`) win over it, and a larger default hides hangs; the declared bound stays with the test.
3. Tests: `📒️baseline/🧪️tests/⏱️load-timeout/` (table + Python oracle: 11 verdict vectors, 5 output parses; split behaviour en/de, quiet host, repeat, mixed, live-shared, no retry port).

## Timeouts in land logs (`T/🗑️generated/H403/land-*.txt`, `this test timed out after`)
| log | time | test | duration |
|---|---|---|---|
| land-U3 | 12-03 17:05 | typecheck GENERATED INPUTS (real tree) | 73 s of 60 s -> FIXED (fixtures) |
| land-H481b | 12-03 05:46 | component-pass jobs: 4 child-process tests | 60-120 s each; workspaces-overlap 120 s -> now rerun-classified by the gate rule; real child spawns, not rewritten here |
| land-H488 | 12-03 08:29 | shimmed build script pool test | 600 s (a hang, not load) -> not fixed, owner H488 |
| land-H456 | 12-02 16:00 | sqlite ledger "initial collection ..." x3 | 58.7 s (gate passed) |
| land-H446a/H421br/H421bc | 12-02 | `actual receiver timeout 0` 2 s; H421bc concurrency law 300 s | the 2 s lines are the child-fixture output of the receiver harness (expected); concurrency law 300 s older than 24 h |
Only U3's test was a pure live-tree walk; the rest are child processes or hangs, covered by the policy for the load case.

## Proof (overlay `~/.l/3f08/boot-TO1`, bun, nice 10, load 45-75)
- New tests: 4 + 1 pass (incl. Python oracles). Baseline tests + retry + typecheck tests file: 60 pass 0 fail. Land `🧪️tests/🟦️.ts` + capacity-not-run: 75 pass, 1 fail (capacity-not-run hit the 240 s bound while sharing the process; run alone 2/2 pass in 3.6 s).
- Stage-restricted typecheck: 1 error, pre-existing (`🔬️typecheck/🧪️tests/🟦️.ts` TS2769, `expected` shape), none in new code.
- Not run: `repo land check`.
