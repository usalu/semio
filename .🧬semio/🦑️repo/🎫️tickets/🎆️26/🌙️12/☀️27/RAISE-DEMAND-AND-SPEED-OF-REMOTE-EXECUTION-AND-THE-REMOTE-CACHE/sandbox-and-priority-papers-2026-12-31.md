# 🧾️ Papers: a worker without its sandbox takes no units, and lent work runs behind the machine's own

31 December 2026, 06:28. Not complete yet.

| Order | Stage | Sum | Files |
|---|---|---|---|
| 1 | `a-worker-without-its-sandbox-takes-no-units-stage` | cccc979b… | 17 |
| 1b, directly after 1 | `the-sidecar-test-knows-a-confined-host-stage` | 05049244… | 1, test only |
| 2 | `lent-work-runs-behind-the-machines-own-stage` | 3564cd62… | 5 |

What both stood on is live since 06:06; every base of stage 1 equals live, stage 2 sits on stage 1's `👷️worker/🟦️.ts` on purpose. Tested on the four together (`sandbox-and-behind-CHECK-ONLY-on-four-2-stage`, 00e2a701…). The joint check of the two alone is `sandbox-and-behind-CHECK-ONLY-two-stage` (09722693…, 21 files), with the same texts byte for byte.

Land both close together: after the first step of stage 1 `auto` throws at once. If the second step fails, take the first back.

## Mended at 06:26: two type errors in `👷️worker/🟦️.ts`
fast-landings' check found `en` and `de` on type `never`: TypeScript does not see that a callback sets `lost`. A small function now reads it, and the line uses what it returns; same value, same moment. A holder object does not help (tried in a small file: the same two errors; with the function none). The sums before were c606cbca… and 96b0ef11…. Worker, behind-its-own, probe and sidecar run again in one run of `sandbox-behind-and-sidecar-CHECK-ONLY-2-stage` (206f4422…, 22 files); the results below are from before the mend. `a-worker-says-how-a-lent-unit-ran` (now 9b75f01d…) and `the-worker-lets-lane-images-go-by-itself` (now 3f1a8841…) carry the same two lines.

## On the mended text, all three stages together (206f4422…, 14:15)
- Worker 25 of 25, behind-its-own 2 of 2, probe 17 of 17.
- `🛰️sidecar/🧪️tests`: no result. The run ended at its memory limit (1,043 of 1,030 MB) while this file ran; my fault, four files in one booking without its figure. Queued again alone with 2,048 MB, first in the line.
- `🛰️sidecar/🧪️tests` alone, 14:25: 8 of 9. "the agent must join and report" passes now and the worker answers `absent` with `sandbox-unavailable`, as stage 1b expects; the cache role is green. The same case fails further down, line 86, `expect(facts?.cache).toBeDefined()`: the reader of `🚢️status/🟦️.ts` gives the cache 3 s, and the hub had a load of 85. Neither stage changes that reader (read). Inferred: the load. Live side and a second run are queued.

## Green on the four
- `🔒️sandbox/🧪️tests/🩺️probe`: 17 of 17, OFFICIAL yes
- `👷️worker/🧪️tests`: 25 of 25; `👷️worker/🧪️tests/🪜️behind-its-own`: 2 of 2 (run of 05:44, whose product text is the same)
- `🧪️tests/🌐️fleet`: 10 of 10, `🧪️tests/🔎️why`: 13 of 13, OFFICIAL yes (06:29, text before the mend; its workers take the ordinary way through the mended line, which the new worker run covers)
- `🧪️tests/🌐️fleet/🔁️restart`: 5 of 5; `🌐️remote-execution/🧪️tests`: 17 pass, 1 skipped

## Red on live, as it must be
- probe: 15 of 17 fail; the one that names the fault: "auto never falls back to the private root…", live does not throw
- behind-its-own: 2 of 2 fail; "one lowering for each task", expected 3, received 0

## Red on both sides, the same tests
- `🧪️tests/💽️disk`: 6 of 8 on both sides; the same two launcher cases reach their 20 s limit (live side 14:19)
- `⌨️command/🧪️tests`: unused message `status.progress`
- `🔒️sandbox/🧪️tests`: two cases start a sandbox of their own, refused inside ours (exit 71)

## Open
- `🪜️priority/🧪️tests`: 4 of 5; "only a compiler or linker adopted…" expects 10 and gets 20, because the light line itself runs at nice 19 or lower. Live fails with the same test.
- `🛰️sidecar/🧪️tests`: 7 of 9 on the four (06:20). Case 1, "the agent must join and report": it starts a real agent role and demands `idle`; inside the light line the own sandbox does not answer, so stage 1 makes it say `absent` with its reason (read, not yet confirmed by a run). Stage 1b makes the test accept exactly that answer there, and `idle` everywhere else. Case 2, the cache role's port: fixed limit of 30 s, live side queued. Stage 1b runs with both in the joint stage named above.
- First landing step of stage 1 (the schema nobody loads yet) is live since 06:17:18. Steps 2 and 3 are cut (e3a56d4b…; step 3 is cut anew after the mend) and wait. Condition of the coordinating session (06:25): the joint sidecar run is green, or every red case is red on live with the same words. Stage 1b lands together with step 3.
- types (joint check of fast-landings), would-promote

## After the landing, owed
- State at 13:37: ready to run. Proposed machine: g1-m10 (29.6 GiB, calm; dry run past its mark passes). NOT g1-m17: its agent runs code of an older state since 09:58 (`sidecar-code.json`: running 3fbb43c1…, on disk ab556fd9…, live 3ddc4e4d…) and has not started anew, so it would not show the new code. `prove-lent-work-is-lowered.sh` now refuses a worker whose agent does not run the code that is live on the hub; `--red` skips that for the run before the landing.
- `sh prove-lent-work-is-lowered.sh <worker>`: one tiny carried job whose compiler (read inside rustc by a macro), build script and test program each read their own nice value. Exit 0 only when all three are at least 10; else the test fails and names the three values. Source sent at 06:01, digest 6fb6463a…; not run yet.
- **Red side, g1-m10, measured at about 13:38:55, before the landing: compiler, build script and test program at nice (0, 0, 0)**, wanted at least 10 each; the test failed and Cargo ended with 101, as it must. The mark was off for 16 s, one job. The job itself did not come back: Cargo had ended, the hub showed it as "preparing" for almost five more minutes, and the five-minute limit cancelled it at 13:44 (command exit 130, gone from the machine). Probable reason, not proven: the hub's content store takes no uploads below 27.8 GiB of free disk, so the worker could not hand in its log. The values were read from the job's live output. The green side therefore waits until the hub has room. Log: `rce-logs/20261231/nice-proof-g1-m10.log.out`. For the green side send the source anew (`--send-only`), so that nothing comes from a cache.
- Then lean-builds' plugin build as the first real large job on g1-m10.
- One compile unit of another machine: its value is only to be seen once `a-worker-says-how-a-lent-unit-ran` is live.
- Way back: the two stages reverted in the opposite order; g1-m10 and g1-m18 stay closed until the proof is there.

## Sidecar test, state at 14:55

- **Live's own text: green, 9 of 9** (14:46, hub load about 45).
- **With the stages (`sandbox-behind-and-sidecar-CHECK-ONLY-2-stage`): 8 of 9 at 14:25**, red at line 86, `expect(facts?.cache).toBeDefined()`, hub load 85. That the load was the cause is inferred, not shown.
- **Repeat with the stages: running since 14:51**, `…-203cb43f-1798723532892`. Since live is green, step 2 is free only if this repeat is green.
- If it is red at a low load, the fault is searched in the stages first.
- **Result of the repeat: green, 9 of 9, OFFICIAL yes at 14:55:17.** Step 2 is free on the side of the tests; would-promote is still open.
- **Step 2 is live since 14:56** (fast-landings). Asked 15:00 with `arrived.py sandbox-step-2-givers-stage`: 13 of 15 awake workers have all 7 files. g1-m08 has 6 (keeps its own agent role text; no import of step 3 depends on it). g1-m03 has none (349 files in its queue): step 3 before step 2 there would keep its agent from starting until step 2 arrives.
