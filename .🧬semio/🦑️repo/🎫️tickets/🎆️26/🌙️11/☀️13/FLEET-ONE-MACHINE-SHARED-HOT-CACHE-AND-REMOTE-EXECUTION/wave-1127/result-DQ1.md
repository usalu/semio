ready to land: CM4b, CH1a (in flight in B125132 at 13:00), L2e, MM1f1r queued with precheck OK; MM1d1, MM1f1, LT2c dropped or re-pointed; PS1a is now gated by LT2d, which itself needs a restage (see below).

# DQ1 (12/07): dependency ids that were neither queued nor landed

Method: every dep id of `queue.txt` without a `DONE|END <id> rc=0` line and not queued, found by script (only the six named ids plus the in-flight GP1a, AP1a, RC1b, TG4 and, after my edits, the in-flight CM4b/CH1a). Stage dirs from `~/semio-wave-sp`, queue history, `train.log`, result files. All proofs through `repo capacity run --memory=... -- repo stage test <proof stage>` on a union stage that merges the stages onto live (no live file edited).

| id | case | evidence | action |
|---|---|---|---|
| CM4b | (b) stage dir gone, content lost from the lane dir, gates were green | B154327 row `checked` (passed alone: run 4 `CM4b,N7g passed`), refused only with the batch apply failure; `1206/CM4/b` swept (live holds 4 empty dirs under `host-capacity/🛂️classes`). The five files exist byte-identical in `1206/CM2/proof6/tree` (sha256 e6f0941e, 6f140cad, e83d9842, 4b9fa993, a49293e4 equal the `after` hashes in `land-B154327.json`). | Rebuilt `1206/CM4/b` from them (new files only, title shortened under 200 chars), test `classes/🧪️tests/🟦️.ts` 7 pass 0 fail, precheck OK, queued before CM4a. Picked up by B125132. Unblocks CM2f, CM2h, CM4d. |
| CH1a | (b)+(c) stale on both bases, red in batch | B154327: `snapshot/🧪️tests/🟦️.ts` 23 failing in the cumulative run, caused by stale bases (snapshot `🟦️.ts`, door `📜️script.ts` both moved on live). 3-way merge of both files onto live is clean; on the merged stage `snapshot/🧪️tests` 44 pass 0 fail, `snapshot/🧷️origin/🧪️tests` 14 pass 0 fail. | Requeued as `1207/DQ1/CH1a-live` before DG1d (precheck CH1a, CH1b, DG1d OK). Picked up by B125132. A tip-based rebase behind SC1a/SH1a was tried and dropped (it inherits their own chain failures). Unblocks DG1d, CH1b, OPS2c, OPS2d. SH1a's door `📜️script.ts` was already `no-base` and now names CH1a: SH1 has to re-merge; the CH1a hunk is one line, `(await import("../📸️snapshot/🧷️origin/🟨️.mjs")).snapshotAdoptOriginV1(root,process.env);` before `machineStateStartV1`. |
| L2e | (b) stale, stage dir swept (`1205/RS49`) | refused stale on `👁️observation/🟨️.mjs`; original `1203/LND/L2` (L2d) still on disk. | Re-did the RS49 restage: 3-way merge of the 7 L2d files onto live (owner-discovery import hand merged: `createRoundTableV1` plus live's `selectIgnoredOutputContractsV1`), plus new `round-release` test. Stage `1207/DQ1/L2e`. Tests: observation main 70 pass 0 fail (one 20 s timeout under load in the first run, green alone), exhaustive-hold 3/0, round-release 4/0, script-inputs 4/0, owner-discovery observation 4/0, inference 5/0, admission-memo 17/0. Precheck OK, queued before N9c. Unblocks N9c, H476d. |
| LT2c | (d) superseded by LT2d (RS76 restaged it as LT2d) | no log line, no stage dir; `result-RS76.md` | PS1a dep `LT2c` -> `LT2d` (order only; only overlap is `operations/🔣️catalog.json`). NOT green: LT2d itself conflicts (live `trampoline`, chain `operations`/`schema` against JH1e). A trial rebase of LT2d on the queue tip (clean except one import hunk) re-surfaces the JH1e chain conflicts, so I left LT2d untouched. PS1a stays blocked on LT2d and CB1c; owner LT/JH has to restage LT2d on JH1e. |
| MM1d1 | (d) superseded | RS84: live `daemons/🟦️.ts` (202 lines, equals MM1f1's module) and schema already landed; MM1d4 imports only exports that live has (`recordHelperRetirementV1`, `censusHelperDaemonsV1`, `systemHelperPortsV1`, `readHelperRetirementsV1`). | Dropped `MM1d1` from MM1d4's deps (now `MM1b7`); precheck MM1d4 OK. |
| MM1f1 | (b) half landed | live carries the module and schema, but its tests, Python oracle and shared fixture (the fixture MM1f2d's Rust test `include_str!`s) are missing. Copies in `1206/RS83/proof-full` (sha 3ed5d85a, 193043a9, 1943e27f). | New stage MM1f1r with those 3 files. The real-daemon test failed in an overlay (socket path over the 104 byte limit under the long `$TMPDIR`); made it use `/tmp` on macOS when the temp dir is long. 12 pass 0 fail. Queued before MM1f2d, whose dep `MM1f1` -> `MM1f1r`; precheck OK. |

Other missing deps: none. After the edits the only non-landed, non-queued ids are the in-flight GP1a, AP1a, RC1b, TG4 (as instructed) and CM4b/CH1a (in B125132).

Notes
- `repo capacity run` at 2048 MB gets SIGKILLed (rc 137) around the big observation test; 3584 MB passes. More than 4056 MB cannot be granted on this host.
- Queue edits were atomic (`os.replace`), idempotent, re-read before writing.

## Follow-ups (12/07, later): restages onto live and OV2a

All stage dirs are under `/Users/ueli/semio-wave-sp/1207/DQ1/<id>`; the queue lines point there (atomic, idempotent). Final precheck of the real `queue.txt`: N3h, JH1e, LT2d, SH1a, SH1b, SH1e, SN1d, OV1b2, TP1b, ST1 all OK.

| id | what | evidence / choice |
|---|---|---|
| N3h, JH1e, LT2d | chain restaged in order on successive tips (LT2d after JH1e,SI1g) | trampoline: tip's `../🔀️partition/📌️retention/🟦️.ts` import kept plus LT2d's `catalogue` import (replaces the `door` import). |
| LT2d catalog `inputs` (ambiguous) | tip has `"nativeGraphRequests": ["pinned-inputs"]`, LT2d had `"needs": "graph"` and `["pinned-inputs","current-graph"]` | chosen: `"needs": "graph",` plus live's `"nativeGraphRequests": ["pinned-inputs"]` (live behaviour plus LT2d's addition). |
| N3h/JH1e/LT2d `check`, `job` | live schema now requires `effect` on every operation; LT2d requires `needs` | `check` effect=query (read-only), `job` effect=command, `check` needs=build (no door entry exists for it; keeps today's full route). Judgement calls, change if the owner disagrees. Bases of the next stage in the chain updated. |
| N3h | admission law: every catalogue command classified exactly once | `check` added to the `ungated` list of the admission fixtures (reason: read of files, takes no capacity); LT2d base re-derived on top. |
| JH1e | help snapshot and scoping `noteCount` | help snapshot regenerated from the real renderer (`--root` typecheck lines, check, job), `noteCount` 59 -> 60 (job note). |
| LT2d | warden read `doorPolicy.light`, which LT2d removes | warden now derives the light door commands from the catalogue (`needs: light` with an `entry`); fixture `doctor is light` corrected to `doctor takes capacity` (doctor stays `build`, no door loader). Land test: `door.light` assertion replaced by the catalogue assertion (3-way merged onto current live). |
| SH1a | door `📜️script.ts` re-merged with the one-line CH1a hunk | tip file with the SH1a block spliced; CH1a (CH1a-live) is queued ahead. SH1b/SH1e re-chained on it. |
| SN1d | root of the OV1b2 chain conflict | OV1b2's base is SN1d's output (it imports `👯️directory-clone`, which only SN1d adds), but the queue had no such dep. OV1b2 now depends on SN1d (so it waits for SN1b/SN1c); SN1d restaged (import hunk next to OV2a's `landOverlayCloneV1` import: kept both). OV1b2 itself is unchanged (its base now equals the tip). |
| ST1 | stage-run conflict with OV2a | OV2a's volume block (`ensureLandOverlayVolumeV1`) kept after ST1's chain-composition lines; imports merged; ST1 points to `1207/DQ1/ST1`. |

Proofs (`repo stage test`, 3584 MB, live-based union stages):
- ST1 on OV2a: stage-run tests 11 pass, chain apply tests 22 pass.
- SN1d on OV2a: directory-clone tests 6 pass.
- N3h+JH1e+SI1g+LT2d: door needs, trampoline, door, admission (7 of 8), job x2, profile, file-check, operations, land tests green except five operations/admission tests that fail on live as well or need predecessors the union lacks: admission law (`doctor` unclassified on live), documented flags (`snapshot`), scoping (`--queued-since` missing in live fixture), latency help (live budgets list vs catalogue), help snapshot (needs TY1i/SA1j `--root` typecheck lines, stages queued before JH1e and not in my union). Not green-proven beyond that.
- SH1a+SH1b+SH1e (on CH1a): machine-state protection 11 pass, namespace health 15 pass; the migration test (10 of 13) fails only because the overlay path is too long ("would exceed the path budget"), not run green here. Go launcher tests cannot run here.
