# Graph plan: what the 3,449 s consisted of, and what was fixed

Log read: `host-ce57d8eccc96.log` (service 98917), phase clock `[graph-phase]`, `[owners]`, `[selected-exchange]`, `[owner-vouch]`, `[graph-owner-heavy]`.

## 1. Evidence (corrected attribution)

| Part of the plan | Measured | Source |
|---|---|---|
| Attempt 3 total | 1,841 s (t=3814..5655) | `still running after` clock |
| of it: waiting to grow the reservation 2031 -> 6572 MB (84 of 203 waits here) | most of the first ~1,150 s alongside discovery | `[capacity] ... grow the reservation` |
| `admission-discovery` | **1,019.6 s** (14 owners discovered, 622 from memo) | `[graph-phase]` |
| `graph-original-inference` (634 owners, 630 local) | **701.8 s** | `[graph-phase]` |
| admission-memo / memo-write / membership-hash | 20 s / 8 s / 8 s | `[graph-phase]` |
| `selected-exchange waitedMilliseconds=1830647` | **not a wait**: outcome `read`, `held 0`, `published true`; the field was `now()-started` taken after the own read and publish, so it is the whole read (1,841 s). `[fleet] ... 0 waited for another machine`, no `waiting` line anywhere | `[selected-exchange]`, `[fleet]` |

So the "30.5 min wait in the fleet selected-exchange" never happened. The machine claimed the head itself (no other claimant), read for 30 min and published. The metric was misnamed. A real wait (another machine holds the claim) was bounded only by `waitMaximumMilliseconds = 1,500,000` (25 min) though.

Discovery of 14 owners cost 1,050 s in attempt 3 (`owner-vouch` t=3834..4884): norm-din4108 160 s, norm-din4108-rs 70 s, repo-mcp, dsl-derive-rs (258k rows) 230 s, framework-rs (child) ... Three of the four giant owners fell back from the heavy child to the parent with `Command import escapes workspace: <live checkout path>` (`script-inputs/walkNodeV1`), the fourth with "memory plan leaves no room for a child of 4096 MB". The same 14 owners were discovered in attempt 2 as well (`owner-checkpoint written 1..14` in both): `[owner-vouch] ... memo 622, checkpoint 0, discovery 14` of attempt 3 says that the restart reused 622 of 636 owners through the memo/vouch and **none** of the 14 through the progress checkpoint, although the packs exist on disk (two scopes, 15-17 packs, 76 MB largest, below the 128 MB pack limit). Checkpoint recovery calls `hold(recovered.rows)`; for those owners it fails. The command-import rows name files of the live checkout (outside the frozen source snapshot `/Users/ueli/.l/3f08/s/repo-2`), which other agents edit all the time, so the recorded rows cannot hold across two attempts 15 min apart. This is the strongest candidate for "restart loses work"; not yet proven (see Open).

Owner records of the fleet: `adoption: 1410 listed, 2538 looks, 4 adopted, 2045 stale (-), 475 faulted (unavailable 426, transport 49)`; the "(-)" means no stale row kind was ever recorded, and there is not one `[graph-stale]`/stale-row line in the whole log although 2,045 looks were stale. Cause found in code: with a farm child as verifier (`verdictFinal`) the reader dropped `said.staleRow` of a `stale` verdict (`observation/🟨️.mjs`, `lookup()`, empty `{}` branch), so the report callback `stale(row)` was never called. The stale reasons existed in the farm verdict and were thrown away. That is why the cause of the 2,045 could not be named from the log. The key itself is not workspace-wide: `projectRecordStateV1` = digest of (record key text = record stamp + the project's own key, platform tag, fleet tooling digest); a record of another stamp is a miss, never a stale fetch. The rows the record carries are its own observations **plus the producer's module-load authority rows** (`authority=[...loadObservations.values()]` in `observeInferenceComputationV1`): every record of a producer holds the files of the tool code that process loaded, so a taker whose tool sources differ in content from the producer's (50 machines, constant edits of the tooling) finds every record stale. That is a hypothesis consistent with 2,045/2,538 and with the 14 owners; the next run names the kinds (fix 3).

Peak memory: 3.8-4.3 GB heap, census at 4,150 MB: managed 2,083 MB, external 1,397 MB, 14.7 M objects (6.9 M strings, 3.1 M objects, 1.1 M WeakRefs). The 6,572 MB grant is the plan ceiling (`SEMIO_GRAPH_PLAN_CEILING_MB`), the reservation grows 1,758 -> 6,572 MB in steps behind swap pressure.

## 2. Changes

### 2.1 Selected exchange: bounded grace, honest timings (done)
- Schema `selected-exchange/🧬️schema/🔣️.json`: `Policy.waitGraceMilliseconds = 90000`; texts `reading-after-grace` (en/de).
- `selected-exchange/🟦️.ts`:
  - the wait for a claimant is `min(waitMaximumMilliseconds, waitGraceMilliseconds)` (input `waitGraceMilliseconds` overrides it): when the grace ends and the holder still renews, this machine says `reading-after-grace` and reads beside the holder (outcome `read`; before: `unreachable` after 25 min). A holder that publishes inside the grace is still taken (`waited`).
  - `SelectedOutcomeV1.waitedMilliseconds` is now the real time spent waiting for a holder (0 when none was waited for); the new `elapsedMilliseconds` is the whole call (look, wait, read, publish).
- `selected-exchange/🔌️attempt/🟦️.ts`: the `[selected-exchange]` line and the slice report carry both.
- Not done: aborting the own read when the holder's head lands during it. `port.attempt()` takes no signal (the attempt is closed over the invocation); the race therefore ends at the grace, not at "first finished". Follow-up: give `attempt` an abort signal and take the head on a late `stored`.

### 2.2 Stale reasons of fleet owner records (done, diagnostic and prerequisite for item 3)
- `observation/🟨️.mjs`: a final `stale` verdict of the farm child now reports its `staleRow` once through `stale(row)` (same callback the in-process verdict uses), so `[graph-stale]`, `adopt.staleKinds` and the `adoption: ... stale (kinds)` line name kind, path and recorded/current digest. `other`/`missing` report nothing.

## 3. Tests
- `selected-exchange/🧪️tests/🟦️.ts`: the two existing bound tests now expect `read` + `reading-after-grace` (was `unreachable`); new test: grace bounds the wait whatever the maximum, `waitedMilliseconds` excludes the own read (own read 400 ms, `elapsed >= waited + 350`), no wait gives 0.
- `observation/🧪️tests/🚧️final-verdict/🟦️.ts`: new test: the stale row of a final verdict reaches `stale` exactly once; `other` and `missing` stay silent.
- `repo test-file`: selected-exchange 28 pass; real-server 3; idle-claim 3; wiring 3; attempt 8; final-verdict 4; stale-row 3. No failures.

## 4. Not done, with the evidence for each
2. Resume without restart: the machinery exists (`owner-vouch` memo, progress checkpoint, sibling seed, process memo) and carried 622/636 owners over the restart. The loss is the 14 owners (about 1,050 s) whose checkpoint rows do not hold. Next step: one run with fix 2.2 now logs why; if the rows are the command-import files of the live checkout, record them against the snapshot root (their content equals the snapshot's) or key their digest by content so they hold across attempts, and make the heavy child resolve imports against the snapshot root so the three giant owners no longer fall back to the parent (`script-inputs` `walkNodeV1`: `{workspaceRoot}/../`).
3. Owner memos: if the stale kinds name module-load authority rows, replace the per-record authority rows by one tool-code digest in the record key/header (an owner then goes stale only for its own inputs); that changes the record format (`inferenceRecordIdentityV1`) and the fleet revision, so it needs its own change and a `repo bench`/two-machine check.
4. Peak memory: no clear single win from this log (managed 2.1 GB plus external 1.4 GB, 14.7 M objects of which 6.9 M strings). Candidates: shed the 1.1 M WeakRefs and string-share per owner page; measure with `[graph-owner-heavy]` children first.
- Host contention (swap 7.1/8.2 GB, 7-9 concurrent jobs) set the reservation waits (203); no code change helps there except 2.1 and fewer restarts.

## 5. Expected effect
- A machine behind a slow holder no longer idles up to 25 min; at most 90 s, then it reads (the cost of this plan stays that of its own read, no longer misreported as a wait).
- The next log shows real wait vs elapsed and the kinds behind every stale owner record, so items 2 and 3 can be done from evidence instead of inference.
