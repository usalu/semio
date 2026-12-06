ready to land: FV1a2, FV2a2, FX5a2 (queued, HOLD-RS45 removed, precheck OK for them and for FV2b, FV2c2, FX1b, FX4a, FX5b, FX5c, FX6a); FX2a dropped (live already does it).

# RS45 (12/05): restage of the four HOLD-RS45 stages

- FV1a -> **FV1a2** (`1204/FV1/stage-a`): 3-way merged `run/🟦️.ts`, `test-file/🟦️.ts` (clean) and `tests/🌐️remote/🟦️.ts` (one hunk: live added `expect<string>(actual.status,...)` on the long remote-receipts line; kept it together with the stage's zero-case row and status cast). Bases re-recorded on live.
- FV2a -> **FV2a2** (chain on FV1a2): its two chain paths (`test-file/🟦️.ts`, `tests/🌐️remote/🟦️.ts`) rebased onto FV1a2's tree (clean). Successors rebased by 3-way: FV2b (`run/🟦️.ts` onto FV1a2, `test-file/🟦️.ts` onto FV2a2), FV2c2 (`run/🟦️.ts` onto FV2b's new tree). `after` of FV2a2, FV2b, FX1b, FX4a now name FV1a2/FV2a2.
- FX2a: **dropped**. Live now exposes `stage lock` (execute) and `stage cargo` (exposed, not excluded) in the MCP asset, with fixture vectors for both; nothing of the stage is left (and it chose the opposite for cargo). Line removed, nobody had it in `after`.
- FX5a -> **FX5a2**: `🛰️plan` and `🧯️failure` `.d.mts` already declare `lostCauseV1` / `registryChangedOfV1` on live (merged result equals live), so both files are dropped; 5 files stay (coordinates, reap, messages, assembly d.mts and mjs, bases unchanged on live). Title updated. FX5b, FX5c, FX6a share no path with FX5a; no rebase needed.

## Proof (one overlay `boot-RS45`, nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned 3.14.4; overlay deleted)
- Composite of FV1a2 + FV2a2 + FX5a2 (22 files). Tests: remote-truth, aggregate, remote, overlay-policy: 37 pass, 0 fail.
- `remote-operation/command` test: 3 pass, 1 fail ("direct test-file requires verified worker results", "no worker could take the operation: g1-m04"); the same test fails identically on live, so it is not the stage (it hides FV2a's zero-case vectors).
- Declaration drift law: 52 -> 4 rows (host x2, observation, format-stamps arity), exactly what queued TC1i declares.
- Stage-restricted tsc over the 10 .ts files: 0 errors in the stage's changed files; errors only in the untouched command-test fixtures (as FV2 reported), `🛠️dev/📸️cut` and `📸️snapshot/📜️manifest` (importers, not stage lines).
- Not proven: FV2b and FV2c2 trees (rebased clean, precheck OK, but they need WC1/FV1b predecessors); no land check; live not edited.
