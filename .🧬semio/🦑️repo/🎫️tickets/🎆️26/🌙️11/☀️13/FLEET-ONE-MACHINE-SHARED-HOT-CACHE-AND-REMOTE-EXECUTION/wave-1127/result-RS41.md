restaged: CL1 -> CL1b (hardened against the cascade), N4d -> N4e (fixed its own tests); CL2 and D1 released (HOLD-RS41 removed, afters rewritten); precheck OK for CL1b, CL2, N4e, D1, N4b2, FX1d.

Method: both stages already had bases equal to current live (no rebase needed). Each proven alone with `repo stage test <stage>` (direct bun cannot run these files: they need the script-process envelope, "Original parent Script process invocation required"); pinned 3.14, nice 15. In the stage overlay the 3 live-red TS files (manifest app-definition, dev/cut, discovery) got `// @ts-nocheck` so the suite's strict tsc step did not mask the run.

## N4d -> N4e: FIXED (it caused the 2 named cargo reds)
- Cause: "Cargo execution preserves exact owner policy..." and "Cargo assertion retains its artifact..." drive `runCargoTestsV1` with a stub `node -e` cargo that prints nothing for `nextest run`. N4's new verdict reader correctly refuses an empty libtest stream as `no-matching-tests` (land log: CargoTestVerdictError thrown from the session `settle`). The first test and the unnamed one are its cascade ("Original process admission closed").
- Fix (test only, production behaviour kept): both stubs print one `{"type":"test","event":"ok","name":"owner-package$passes"}` line for the assertion run (stub programs run under node for every phase).
- Proof: micro oracle on the stage verdict module: empty stream -> `failed,no-matching-tests,0`, the stub line -> `passed,,1`. Full-file run through `repo stage test` NOT conclusive: at load 50-80 the first isolated cargo fixture ran 1080 s, exhausting the 300 s file funding, so all later tests fail "Original isolated file funding exhausted" (same shape as the land's first run) and the second suite (the single assertion test) never ran. Not verified: full file green; rerun on an idle host.
- N4b2 (RS42) is already based on the edited N4 test tree (base hash equals the new tree file): nothing to rebase; its after names N4e.

## CL1 -> CL1b: innocent by logic, hardened
- Alone, unchanged CL1: closures file 27 pass, 0 fail (886 s at load 50).
- In the land (load 82, six stages) `inference` (admitted worker) hit "Original resource loan deadline exhausted" after 51 s; since CL1 runs the non-refusal scenarios in one shared process, that failure closed the Original and every later scenario failed (CL1's own noted risk 3): one live-red turned into 18.
- Fix: `inference` joins the refusal scenarios in an isolated child (`isolatedScenariosV1 = refused + inference`); the other 9 keep the shared process. Expectations untouched.
- Proof: closures file alone 27 pass, 0 fail (733 s). Harness and isolation test unchanged, so CL2's bases (CL1 tree) stay valid.

## Requeue
CL1b before CL2; CL2 after CL1b; N4e before D1; D1 after N4e,U5,R7d (its gate file 3-way merges clean onto live); N4b2 after N4e. FX1d (after CL2) unchanged. Titles 138/125 chars.
