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
