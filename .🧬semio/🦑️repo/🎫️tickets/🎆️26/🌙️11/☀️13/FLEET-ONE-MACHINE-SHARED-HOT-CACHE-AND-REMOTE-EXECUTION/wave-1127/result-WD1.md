ready to land: WD1a + WD1b (queued after FX9b / A1l,G1n,WD1a, precheck OK): a stalled job is cancelled by its scheduler ticket with a typed reason and asked for again; the first stalled owner stays in the failure result. First vertical slice; the warden and graph-host producers are follow-ups.

# WD1 watchdogs that act

## Dedupe (first)
- SL1 (sidecar owner watch) and SW1 (sandbox owner liveness) cover orphan owners, not stalls; no shared files. G1n (queued, `lost` event with typed `cause` owner-gone|silent|warden, `lostRunnerErrorV1`) is the base: WD1 adds cause `stalled` and stacks on G1n/A1l/FX9b. Nothing queued or landed cancels a stuck job by ticket.
- The stall watchdog (`🐕️watchdog`) only ended its own process (exit 124); the scheduler learned later as `owner-gone`. Heartbeats keep a wedged-but-alive runner "alive" forever.

## Stage WD1a (4 files, /Users/ueli/semio-wave-sp/1205/WD1/a, after FX9b)
- Stall watchdog: `onScriptProcessStallV1` handler registry, `handleScriptProcessStallV1`, `scriptProcessStallOwnerV1` (oldest child's command name, `self` without child, `child` unreadable; policy keys in the schema). A stall is offered to the handlers first; one that took it over keeps the watchdog watching (re-armed), a decline or throw ends the process as before. No handler: identical old path.
## Stage WD1b (6 files, after A1l,G1n,WD1a)
- New member `🗓️scheduler/🛑️stall`: schema (policy grace 10 s, Source, Stall, en/de texts), `decideStallV1` (pure: `lost` event, cause `stalled`, detail `<source>.<code>.<owner>`, target = ticket or pid+start of the live runner), `cancelStalledV1(store,target,stall)` (the entry for the warden and graph-host producers), `runScheduledRequeuingV1` (registers the watchdog handler while the work runs: cancel own ticket, abort work, after the work ended within the grace ask again up to `maxResubmits`, else leave to the watchdog; exhaustion throws `SchedulerStalledErrorV1` naming the first stalled owner en/de; a watcher outcome carries `stalled` parsed from the finished reason).
- Scheduler schema: Lost enum + `lost.stalled` en/de. `runScheduledInvocationV1` now calls the requeuing runner and writes the en/de requeue line.

## Proof
- Direct bun via proof-slot in a mini overlay (live + forced scheduler `🟦️.ts`, chain state of A1l, FX9b): WD1a 7 pass (owner label vs Python model on 300 names and vs system `ps`; registry order; re-arm; decline ends once; no handler = old behaviour) and the existing watchdog tests green. WD1b 13 pass incl. heartbeat: reason code vs Python on 300 stalls, runner resolution vs Python on 200 generated states, real file store requeue (first run `runner-lost` with `lost:stalled:120:watchdog.tree-stalled.rustc`, second ok), real watchdog end to end, exhaustion with first owner `owner0`, watcher asks again, abort ignored -> handler false after the 10 s grace then requeue. Red before: the module does not exist.
- Overlay caveat: G1n's scheduler `🟦️.ts` has a chain conflict with live today (3 hunks, hand-resolved by me in the proof overlay only, `WD1/forced`); G1n's lost-cause test and ticket client were not in the overlay (G1n ticket conflicts with live), so only live's ticket client ran. G1n restage is needed before WD1b can land.
- Not run: stage-restricted tsc, `repo stage chain` (not landed yet).

## Follow-ups
1. Warden producer: on cancel call `cancelStalledV1` by pid (reason code = warden reason).
2. Graph-host liveness (`🕸️graph/🔭️read` stop rows) calls `cancelStalledV1` with source graph-host.
3. `repo scheduler stall <ticket|pid>` for coordinators.
4. Rust tick twin knows no `stalled` cause (as for G1n).
5. Print `outcome.stalled` in the CLI failure line.
