# Worker faults, round 6 (fleet state 2026-12-19 03:40 to 05:10 CET, receipt 3cb14858 published 03:21)

## Adoption of 3cb14858 (from `ready.json` of the store)

| Runs 3cb14858 | Still on an older generation | No generation |
|---|---|---|
| m03, m10, m13, m14, m15, m17, m20 | m02 `3a8b8781`; m06 `80cb0e85`; m07, m11 `b47919bf`; m08, m12 `9b591e1e`; m16 `96c2b1eb`; m18 `41120b42` | m01, m04, m05, m21 |

Workers adopt at a stage boundary once their native stage passes; the ones on old generations sit in stages that have not finished (m07 and m11 workspace 6/6, the others native or dependencies), so they adopt when that stage ends. No mesh `adopt` is involved: that verb installs sealed replica code, not repo generations.

## 1. g1-m13, g1-m17 (and now g1-m10), stage tools: root cause found and fixed

Fault: `invalid caching.bootstrap.declared-runtime-provider-missing {...}` for package `@semio-tech/print` (`workspace:*`, declared by `♻️mit-bestand/package.json`) in dependency generation `j/07c216e0176dc54f1c7e`. Same generation id on all three machines. The generation exists and is complete on the coordinator (`node_modules/@semio-tech/print` links to the print package), so the generation of those workers lacks or dangles that link (their own store state; `.cache` is not replicated).

The loop was designed for exactly this (H360: `readyProviderRerunV1` discards the `dependencies` receipts and generations once per digest so the store is built again), but it never fired: the logs of m13 show no `dependencies` run after the tools failures (last `dependencies` run 01:48Z, the failures at 02:38Z and 03:52Z).

Writer and reader drifted apart:
- Writer: `RepoErrorV1.message` is the machine line `<code> <key> <json>` ("renders nowhere but at the CLI boundary"), so the stage output carries `invalid caching.bootstrap.declared-runtime-provider-missing {"fault":"{\"package\":...}","package":...}`.
- Reader: `readyProviderFaultV1` searched the prose `Required declared runtime provider missing` (`Policy.providerMissingPattern`, EN and DE) and a regex for an unnested `{"package":...}` object. Neither matches the machine line, so `lacking` was always false: no rerun, no repeat count, no typed `provider-missing` refusal, only the blind back-off (13 attempts on m17).

Fix (schema first):
- `ready/🧬️schema/🔣️.json` Policy: new `providerMissingKey` = `bootstrap.declared-runtime-provider-missing`.
- `ready/🟦️.ts`: `readyProviderFaultV1` recognises the prose in both languages and the key; new `readyJsonObjectAfterV1` reads the first JSON object after the marker with balanced braces and strings (the machine line nests the fault as an escaped string), so package, range and manifest are named.
- Tests `🧪️tests/🧩️provider-missing`: new evidence row (the real m13 line, schema Policy loaded by the Python oracle `🐍️.py`, which got the same balanced reader and the key) and a test that builds the real refusal with `refuseJavascriptDependencyProviderMissingV1(...).message` and requires the parts. 11 pass; the main ready test file 75 pass.
- Effect after the workers adopt the next generation: one `dependencies` rerun with the receipts and generations of the digest discarded, then a typed `provider-missing` refusal naming `@semio-tech/print` if the rebuilt store still lacks it (no silent spin).
- Not observed: that the rebuilt generation repairs m13. The worker's physical link state could not be read (mesh `listing` and `read` take their paths on stdin, which `repo fleet mesh call` does not pass; gap noted below).

Blockers: g1-m10-395 accepted p1 (fix in tree, waits for adoption), g1-m17-129 duplicate of g1-m10-395. The m13 id of the same family stays open until a worker passes tools on the new code.

## 2. g1-m08 "No coherent authenticated partition group" (g1-m08-77)

- m08 still runs `9b591e1e` (old). Its `native` stage (a bootstrap-driven repo command without the stage marker) therefore still ends with the old sealed text; its `dependencies` stage already ends with exit 75 and the new non-counting text ("no sealed group covers its kernels ... nothing ran (exit 75), the command starts again"), so the fresh code is there on its roles.
- Why no group exists: the live tree cannot be promoted on m08 because its replica copy of `🏃️process/🦀️cargo/🎟️admission/🟦️.ts` is the pre-12-17-12:56 version, without the export `cargoProfileConfigurationV1` that `💻️os/🔌️plugin/🏗️build/🧩️driver-stages/🪪️peak-profile/🟦️.ts` imports. The coordinator's file has had that export for 40 h. Attestation of m08: `manifestJudged` missing 25, extra 5, drift audit checked 11 of them in over 2 h, apply latency p50 33 s; `lost` holds 595 rounds. So the cause is replica divergence on a swap-bound 16 GB machine, not a code bug: the drift audit has to restore the 25 files, then promotion succeeds and the stage adopts 3cb14858.
- Not done: another `rebaseline` (already done before, 3687-style loss of rounds), because the audit is progressing and a rebaseline costs a full re-apply on this memory-bound host.
- Open code gap: the promoter refuses a tree on one stale file; the missing-export message names the file, but nothing triggers the drift audit for exactly the files the promoter named. Worth a follow-up (promoter hands the named files to the audit).

## 3. g1-m14 "Case-sensitive host filesystem required for a directory partition"

The last occurrence (04:41) is in stage `workspace`, task `framework-rs:generate:prototype`, with the line before it: "No funded case-sensitive compiler lane is born on this Mac, and this command may not birth one. Run `repo tools setup all`". The lane is born by the tools stage; m14 passed tools without a lane being funded and the nx task then opens the rust cache partition on the case-insensitive volume and refuses (`refuseCase`, `nativePlatformImageBackendV1(canonical) !== directoryBackend`). m14 is running 3cb14858 and its `workspace` stage is running again (attempt 7, no fault at 05:10). The ready degraded loop (`🩹️degraded`) already classes this as `case-capability` with its own retry, so the failure is retried, not counted. Left as is; if it repeats on 3cb14858 the fix is to make the tools stage fail when the lane stays unborn (instead of passing and failing later).

## 4. g1-m15 "Original source cut required"

Not current: m15 runs 3cb14858 and is in workspace running (attempt 3, no fault); the newest failure (04:00) is an nx performance report in the workspace stage. No code change.

## 5. g1-m06 placeholder directory

The fix (`📁️directory/📈️grow/🦀️.rs`, 12-18 21:13) predates the 03:21 receipt, but m06 runs `80cb0e85` and has not adopted: its native stage is killed (stage process vanished, memory pressure) and it is a cold joiner (100k incoming earlier). No code fault; it adopts after one native stage completes.

## 6. m21 and others "refused by the launcher check (stage-failed)"

m21 (`ready` state backoff, native, no generation, 104 attempts): the stage process vanishes without exit file or signal (05:07), the same as m06: a SIGKILL by memory pressure or restart. The hole is in the stage log: "no signal recorded" is the only cause. Not a code fault of this round; m21 also still needs the snapshot jump (blocker g1-server-1070).

## 7. Expired records (m01, m04, m05)

Unchanged: m01 needs the operator to switch the roles on in its service env (g1-server-1071); m04 (linux) and m05 (windows) are receive-only on sealed fallback code with stale files and need to finish their rebaseline. No mesh verb applies.

## Door split leftovers

Done by a sub-agent: `door-leftovers-round6.md` (typecheck error at `🧭️selection/🟦️.ts` fixed; startup help 126 429 to 107 232 bytes by lazy loading the progress module, budget tightened; pinned-graph boundary cut at five edges with a new closure-law test).

## Gaps found (not changed)

- `repo fleet mesh call <origin> listing|read|sweep-lost` cannot pass the stdin JSON the gate verbs need, so a path on a worker cannot be inspected from the coordinator. A `--paths` option that forwards the JSON would have shown the print link state directly.
- The promoter's refusal should feed the named files to the replica drift audit.
- Stage `tools` should fail when no funded case-sensitive compiler lane exists on a darwin worker, so the later `workspace` refusal is not the first sign.
