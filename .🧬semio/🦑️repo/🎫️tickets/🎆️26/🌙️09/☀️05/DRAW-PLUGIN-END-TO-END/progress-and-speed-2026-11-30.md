# Draw End-to-End: Progress, Outlook and Development-Speed Recommendations (2026-11-30, 12:30)

Details per area: [status-2026-11-30.md](status-2026-11-30.md), [feature-coverage-2026-11-30.md](feature-coverage-2026-11-30.md).

## 1. Progress

Three full build → stage → serve → journey cycles ran today (g30 05:14, g31 07:58, g32 10:44). Native results and journey rows on the latest build:

| area | state |
| --- | --- |
| Layers, clipboard, properties, arrange (37 rows) | green en + de on g30, g31 and g32 |
| Tools and keyboard (26 rows) | 23/26 en, 24/26 de when the guest survives; a trace-triggered exhaustion cascade still knocks out later rows |
| IO and viewer (20 rows) | every export except PNG green (PDF, SVG, DXF, DWG, TXT, JSON, archive), archive round trip, foreign-file refusal and viewer rows green; PNG export, SVG import and Demo→Blank are one open stall family |
| Viewer attestation | passed en + de (g30, g31) |
| Plugin acceptance test | rewritten to the current UI; every step green in en except Demo→Blank |
| Native editor laws | 134/138 (fixes for the remaining 4 are written) |
| Native write laws | 12/12 |
| Document-media idle laws, canvas-tool TS twin (three.js oracle) | green |

## 2. What was fixed

Infrastructure (unrelated to Draw, but blocking everything):
- **Memory warden cancelling builds:** the old retry scripts ran without a grant. Builds now run under `repo capacity run` with a 4200 MB grant, because the component unit needs about 3.4 GB.
- **Stale-build refusal:** staging refused every long build on the live shared tree. New `SEMIO_DEV_STALE_COMPONENT_POLICY=refuse|serve`; laws 62/62.
- **Runtime-entry image cap:** `repo cargo` failed because the image is 6.47 MB against a 4 MiB cap. The cap is now 16 MiB and the error reports the size.
- **Snapshot re-exec:** it dropped the leading `repo` word, giving `unknown command "cargo"`. Fixed.
- **Source budget:** `semio-plugin-instance-jobs` was over its source budget; `semio-plugin-instance-reserved` was carved out.
- **Test file:** a misplaced brace in the part-5 test file broke `semio-plugin-tests-09-2`.
- **Committed descriptor pair:** stale (53 vs 75 actions); replaced by the emitted pair.
- **Journey stability:** journeys are served with `SEMIO_VITE_HMR=0`, so peer edits no longer reload the pages under test.

Product and framework:
- **Eight concurrent nudges:** ordinary typed commands now start serially per instance; the grant is narrowed at the unit ladder.
- **Lost fault causes:** envelope load faults always carry a named cause now; they used to report `None`.
- **Archive wait:** the archive-wait witness was reset by unrelated progress; the 120 s ceiling and the 10 s stall diagnostic now work.
- **Guest panic:** `original completion alias reached Drop` is fixed by installing the authoring identity only after the fallible steps. No panic in g32.
- **Snapshot-read exhaustion:** applies backpressure on all four store issuers instead of faulting.
- **Trace after an image import:** restarts the job instead of refusing, and `useUtility` in the journey is now idempotent.
- **Inspector:** the path section (Node Edit simplify) is fixed and no longer windowed away.
- **Write-law fixture:** the store close loop was missing.
- **Journey rows:** viewer zoom and read-only, editFill, deleteSelection setup, attestation model path and stale policy.

## 3. Open problems and expected finish

- **Replacement stall** (Demo→Blank, SVG import, likely PNG export). Now pinned exactly. The window renewal waits for a cancelled `setCamera` whose granted publication retirement never completes. An agent is fixing that owner.
- **Snapshot-read rate.** Reserved actions take a fresh interaction read per input, and each costs 5–6 pump steps, so a trace job exhausts 1024 slots. An agent is moving this to one read per revision (or O(1) return).
- **Next cycle.** g33 starts as soon as both fixes compile, at about 13:30. Expected: built about 14:45, all journeys and native tests done about 17:00. If the stall fix does not hold in the browser, add one more cycle of about 3 h.

## 4. Resource use (honest)

- **Memory is the binding constraint, not agent count.** On this 16 GB host, after infrastructure (graph service 2–7 GB, MCP server about 1.8 GB, fleet about 1.7 GB, Claude about 1.8 GB), only one or two 4.2 GB cargo jobs fit at once. Up to 6 Sonnet and 2 Haiku agents ran in parallel, but their compiles queue behind each other.
- **Agents worked on analysis while builds queued.** They did source analysis and fixes with capped compile budgets, and I batched verification into full cycles.
- **Not used: fleet offload.** The inherited scripts set `SEMIO_OFFLOAD=never`, but one log shows `3 offloaded to other machines`. Offloading the framework units would cut cycle time substantially, so it is the next lever.

## 5. Clean long-term speed improvements

1. **Snapshot-pinned build and stage.** Build from an immutable source snapshot, stage the receipt with that snapshot id, and serve it as "fresh for snapshot X". Then report drift as information, never as a refusal. This removes the stale-build race for good; the stale policy is the first step.
2. **Churn-tolerant source capture.** Per-file content-hash capture (copy on read into a CAS) instead of requiring the whole tree to stand still. Snapshot binding failed repeatedly today (`39 of 44605 files changed`, exit 75).
3. **Trim the compiler runtime-entry closure.** It follows quoted string literals and bundles about 2,100 unrelated tooling files (6.47 MB). Restrict it to the resolved import graph; every `repo cargo` start pays this cost.
4. **Carve the Draw component unit.** At about 3.4 GB peak rustc and 45 minutes it dominates every cycle. Splitting it along the taxonomy (editor app, viewer app, io) lets the unit cache and the fleet parallelise it and lowers the grant.
5. **Default to fleet offload for heavy units**, with local fallback, and make capacity estimates learned per operation. Today staging asked for 3000 MB and needed under 500.
6. **No silent progress, as a framework rule.** Every `Progress(empty)` or wait branch must carry a named gate in a diagnostic record. A lint or source-order law would enforce it. Most of today's time went into making three silent stalls speak.
7. **Edit-time budget checks.** Run the rust source-boundary and maxActiveLines checks in the editor and repo MCP before a build, not 10 minutes into a build.
8. **Row-isolated, schema-first journeys.** A shared Draw journey runner with a fresh page per row, so one fault cannot cascade into 8 red rows. Selectors and labels come from the manifest schema, not hand-written ids; an HMR-off verification serve is the default.
9. **One shared verification cycle per ticket.** A repo service that batches all agents' fixes into one build → stage → journeys cycle every N minutes and publishes the results, instead of each agent queuing its own 4 GB cargo run.
10. **Keep framework test crates compiling at HEAD.** `semio-os-store-tests-02` and `semio-plugin-tests-09` do not compile against the current APIs. A nightly compile-only gate per test crate keeps them usable as regression nets.
