# Result H129: landing train v3 (started 14:21, 11/28)

Ready at start: 11 of 14 (fleet status 14:21).

| item | time | rollback id | Ready before/after |
|------|------|-------------|--------------------|
| 1 H124 stage-A (H114+H95) LANDED | 16:09 | stage-H114-20261128T150950-4a9794 | typecheck 461 s, tests 265 s green (started 15:51 so the check ended inside the slot) | 11 / 11 |
| - | H124 stage-A first checks (14:25-14:50) | - | - | green: typecheck 342 s, tests 335 s; waited for the 15:00 slot; live files changed during the wait -> recheck ran concurrently with the stage-C check on the loaded host (load 118) and went RED on load only: typecheck timeout 600 s, tests "a concurrent reader never sees a torn file" (reads 40 < 50) and "actual lease admission refusal retains bounded context" (51 s). Not landed. Retry alone, timed so the check ends inside the 16:00-16:10 slot. |
| H124 stage-C check (15:00-15:17) | - | - | RED on load only: typecheck timeout 600 s (ran beside stage-A check), tests same torn-reader load test (reads 36 < 50). Not landed; rerun alone. |

Finding: slot-bound (build/manifests) stages need a check shorter than the 10-minute slot or a start timed so the check ends inside it; any wait for the slot triggers a full recheck when peers touched live files. Never run two checks at once on the coordinator.

| 2 H130 (H126 owner-pool backoff + deterministic virtual-clock tests, 11 files) LANDED | 17:11 | stage-20261128T161101-0732d4 | typecheck 205 s, tests 93 s green | 11 / 12 |
| - | H142 stage-worker 16:24 | - | REFUSED: rebase conflict (live checkout-test worker/client changed 16:23: verdict directory + typed fault flow); H142 must restage. Reported in coordination.md |
| - | stage-C rechecks 16:40/17:00 | - | green once (typecheck, tests 90 s) then waited for slot; slot wait triggered a full recheck (live churn) and I stopped it to let H130 finish |

Method note: a slot-bound landing only works when the check ends inside minutes 0-10 (the 10th minute counts); start the land about 8 min before the hour (H130 needs ~8 min, H114 ~13 min). Waiting for the slot always rechecks because peers touch live files.
| - | H131 stage-H112 check 17:11-17:29 | - | typecheck green (192 s); tests RED 1: invocation 'native bootstrap issues the selected authored workflow' ENOENT .../♻️mit-bestand/🧺️demonstrator/📋️project.json in overlay = the overlay gap stage-C fixes. Land C first, then recheck H112 | - |
| 3 H142 slice 1 (stage-worker, 8 files, worker side of the fleet gate) LANDED | 18:05 | stage-worker-20261128T170523-a2271f | typecheck 30 s, tests 97 s green | 12 / see below |

## H169 real-worker proof (18:28-18:42, SEMIO_WORKSPACE_ROOT=checkout, proof slot-4)
`bun T/🧰️scripts/H142/remote-check.ts SP/H169/stage SP/H127/stage --lane H129 --rebase` (H127 stage rebased by 3-way merge on unit-cache schema).
- Without SEMIO_WORKSPACE_ROOT in the caller's env: "no-endpoint: no fleet checkout is known (SEMIO_WORKSPACE_ROOT)" for typecheck (run locally). Set it for the proof/for `repo land` callers.
- With it: both gates were "sent to the fleet (3 / 2 file(s))", but NO worker verified: typecheck `queue-timeout: queue`, tests `no-idle-machine: No other machine has headroom` -> local fallback. So the dispatch happens but no worker executed the slice-1 overlay path in this run (fleet busy / no headroom; 12 Ready). Not proof of a defect in H169/H142 code, but the real-worker proof is NOT demonstrated.
- Local fallback verdict for the H127 stage content: tests passed (349 s); typecheck FAILED with 2 errors in files NOT in the stage (live drift, same class H125 part B / H88 fixes): `native-build/🎟️admission/🟦️.ts(634,163)` TS2345 `{crate,target}|null` not assignable; `unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🟦️.ts(27,167)` TS2769. Live typecheck is red on these two now, so any stage whose typecheck counts them is refused ("errors elsewhere not counted" appears to count them toward failure). This blocks every typecheck-gated landing until fixed (owner: H125 part B / H88 restage).
| 4 pool admission test typing fix (my stage H129/stage-pooltest: cast row.expect, clears TS2769 in unit-cache pool tests) LANDED | 18:58 | stage-pooltest-20261128T175833-f7fe6a | typecheck 36 s, tests 4 s | 12 / - |
| - | native-build admission/🟦️.ts(634) TS2345 fix (H129/stage-typefix: parts !== null) | - | typecheck passed 81 s but tests RED: real Cargo admission test fails on the coordinator (no cargo-orchestration grant; H125 part B class, 18/0 on m10). Not landed; needs the fleet gate/worker proof. Live typecheck stays red on that 1 error for importers of the admission file |
| 5 H124 stage-C (overlay copies owner-registry manifests) LANDED | 19:02 | stage-H124c-20261128T180217-377907 | typecheck 46 s, tests 55 s | 12 / (see line above) |
| - | H131 stage-H112 recheck 19:02-19:16 (after C live) | - | typecheck green 54 s; tests RED 1: unit-cache tests 'cache hits are reported to the build broker ...' real-cargo test timed out 240 s under load (baseline class, 'job-token pool not inherited' notes); invocation overlay test now green. Needs a worker run | 12 / - |
| 6 H143 stage-1 (2 files, remote-execution) LANDED | 19:33 | stage-1-20261128T183304-89c41a | gates green | 12 / 12 |
| - | H143 stage-2 19:43 | - | RED typecheck: resident/🧪️tests/🪪️request-owner/🟦️.ts TS2769 + TS2322 (2 errors; the H112 resident typing drift, fixed by H131 stage-H112); land after H112 |
| 7 H111 stage2 (1 file, host-capacity) LANDED | 19:46 | stage2-20261128T184609-075d30 | green | 12 / 12 |
| 8 H106 (2 files, land) LANDED | 20:04 | stage-20261128T190402-88afe2 | typecheck 15 s, tests 26 s (slot recheck after wait) | 12 / (pending) |
Next (coordinator 19:5x): H172 s1 -> s2 -> s3 via train2 (log W/🗑️generated/H129/train2/train.log); H172/s2 contains the native-build admission null fix (supersedes my stage-typefix).
Train script: SP/H129-train.sh <logdir> <stage>... (sequential `repo land --rebase`, max 3 landings per clock hour, 3 min Ready check, stops if Ready drops).

H129/s2a (SP/H129/s2a, running its check since 21:08): H172/s2 with exactly ONE file left out: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts (the heavyUnit null check; it triggers the real-Cargo admission test that cannot pass on this host). Everything else of s2 (24 other files) unchanged, title shortened (stage.json title was >200 chars, invalid), lane renamed H129s2a. H188: if s2a lands, rebase s2 remainder = only that admission file; take s2/s3 from your paths afterwards.
- 21:20 H129/s2a typecheck FAILED (150 s, no diagnostic printed: likely typecheck without the admission fix, or compiler cap) -> abandoned; H188 owns s2. s1 now.
| 9 H188/s0 (land gate overlay holds .storybook as real folder; unmet-needs file reported "not verified") LANDED | 22:09 | s0-20261128T210903-5a64ea | typecheck 183 s, tests 54 s (slot wait + recheck) | 12 / (train checks) |
| - | H172/s1 20:10 and 21:31 | - | red on a stage that changed under me (gismap dry-run test; then 'H159 needs' test expected cargo-nextest got rust+condition) - s1 was CHANGED 21:20 by H188; train6 re-checks it now |
| - | H172/s2 (46 min run) | - | red only the real-Cargo admission test (26 s fail + 902 s timeout); H188 declared its need in s1/s0 -> recheck after s1 |
| - | H129/s2a | - | abandoned (typecheck failed w/o the admission fix, 150 s) |
Train6 (log W/🗑️generated/H129/train6/train.log) continues: H172/s1 then H172/s2 (stop on Ready drop). H172/s3 needs both live; H169, H131 stage-H112, H124 stage-B, H151 remain, plus W/landing-queue.md.
| 10 H172/s1 (per-file tool needs + verdict channel, memory-headroom need, gismap dry-run fix; 18 files) LANDED | 23:05 | s1-20261128T220502-021529 | typecheck 19 s, tests 115 s (slot wait 42 min + recheck) | 12 / 12 |

## RETIRED 23:07 (context). State
LIVE from this lane: H124 stage-A (H114+H95) 16:09, H130 (H126 owner pool) 17:11, H142 slice 1 18:05, pool-test typing fix 18:58, H124 stage-C 19:02, H143 stage-1 19:33, H111 stage2 19:46, H106 20:04, H188/s0 22:09, H172/s1 23:05. Ready 12 throughout.
IN FLIGHT: train6 (nohup zsh SP/H129-train.sh, log W/🗑️generated/H129/train6/train.log) now checking H172/s2 (starts 23:08, may die with my turn; the generated dir H129 is left in place for it, successor deletes it). 
NOT LANDED, exact reds: H112 (SP/H131/stage-H112): unit-cache real-cargo broker test 240 s timeout under load (typecheck + invocation test green after stage-C). H143/stage-2: resident request-owner test typing (TS2769/TS2322) fixed only by H112. H169 (closure admission, batch): real-worker proof never ran on workers ("no-idle-machine"/"queue-timeout" -> local fallback, twice), not landed. H124 stage-B, H151, H172/s3, H127, H98/H87/H109/H86/H91/H99/H100/H78/H105B/H121-H90/H94/H116/H119/H125B and everything in W/landing-queue.md: not attempted (no capacity for checks: a slot-bound check needs ~8-13 min and a slot wait forces a full recheck).
Live typecheck red: native-build/🎟️admission/🟦️.ts(634,163) (fix is inside H172/s2).
Method for the successor: start `repo land` ~8 min before the hour so the check ends in minutes 0-10; train script SP/H129-train.sh <logdir> <stage>...; set SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio for fleet-gate proofs; lane name in stage.json must be unique (overlay "in use" refusal).
