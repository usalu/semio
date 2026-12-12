# HLT Result

## Root cause
The health revision was `healthRevisionV1(landings)` = the newest rollback point in `landings.md` (FLEET-ONE-MACHINE... ticket, last written 12/08 13:07, newest `OPS1c-20261208T120747`). Nobody has run `repo land` since, so the revision never advanced: every origin kept reporting OPS1c, `current` records never changed, the round saw the old revision as "idle/done" (or limited), jobs were never re-run on the live tree, and broken rows plus the REPAIR-*-TEST-BUILD tickets fed from them stayed stale (RC1 verified 4 of those crates compile green).

## Done
- `healthRevisionV1(landings, nowMs?, limits)`: with a clock, the revision is the newest landing only if it is inside the current `revisionHours` window (UTC, aligned, same on every machine, no coordination); otherwise `tree-<window start>` (e.g. `tree-20261211T1200`). So a landing still starts a round at once, and with no landings the live tree is re-verified every window. New revision => records of the older revision no longer count as current, all jobs rerun, `healthMergeV1` replaces rows by crate/family (status ok when it compiles, the row of a fixed crate disappears) and the ticket sync closes tickets of crates now green.
- Policy `schedule.revisionHours: 12` in `🏥️compile-health/🔣️.json`.
- Callers: round (`🏃️round/🟦️.ts` line with `revision=healthRevisionV1(landings,now(),limits)`, one expression, not the job/timeout code TMO changed) and `--plan` in `⌨️command/🟦️.ts`.
- Tests: three assertions added to the revision test in `🧪️tests/🟦️.ts` (landing in window keeps its id; stale landing -> `tree-20261204T0000`; no landings -> `tree-20261201T1200`).

## Verified-by
`repo test .../🏥️compile-health/🧪️tests/🟦️.ts`: 9 pass, 0 fail (run 20261211T121125479Z-39085-07oyjc).

## Not done
- No live round run: a round is hours long (1757 jobs) and the sidecar must load the new TS first. INSTALL REQUEST (HLT): restart the health sidecar (TS only, no native change; same restart as TMO). After restart, the first round writes revision `tree-<window>`; `repo fleet status --section=health` then shows it, rows of the 4 RC1 crates should turn ok when their jobs finish.
- Re-verification is per window, not per-crate input digest; a finer scheme (job done-ness keyed by a digest of the crate closure sources) would avoid rerunning unchanged jobs. Jobs that time out/fail (862) are TMO's lane and are retried each window.
