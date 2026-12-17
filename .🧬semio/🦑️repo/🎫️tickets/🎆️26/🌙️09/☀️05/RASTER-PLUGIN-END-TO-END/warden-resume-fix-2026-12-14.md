# Warden resume left a process stopped (2026-12-14)

## Evidence (live host)
- `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`: pid 98628 has two `resume`/`calm` alarms 212 s apart (616 MB, then 1308 MB: it ran in between) and no `suspend` alarm. Same pairs for pids 92405, 97677, 46217. Last `suspend` alarm of the whole file is days old; state counters `suspended:0`.
- So the stop did not come from the warden's suspend path. The only other SIGSTOP sender is the slice pool (`createProcessHoldsV1` in `slice-pool/🟨️.mjs`, signals the worker's process group). A stopped worker with `claim.stopped=false` is classified by the warden as a plain stopped subject and "resumed" at calm; a worker the pool still holds is stopped again.
- pid 98628 is again `Ts` at the time of writing.

## Root causes
1. Slice pool leaked a `parked` hold: in `judge`, `parked=false;grow(...)` cleared the flag without `pauses.lift("parked")`. The count never reached 0, so later lifts returned `own` and no continue was ever sent by the owner; `unpark()` and `finish()` skip because the flag is false.
2. Slice pool claim refresh wrote `stopped=false` while parked (`claim(growing||holding!==undefined)` missed `parked`). The warden then saw a stopped, unclaimed process and resumed it against the owner's hold; the pool stopped it again: a resume/stop fight (the flap).
3. The warden recorded a resume from bookkeeping alone: one SIGCONT per pid, never read back, `counters.resumed++`, `resumedAtMs`/flap hold set, and the no-record resume path (`signalTree` with `SIGCONT`) never verified either. A SIGCONT lost to a racing SIGSTOP (POSIX stops are not counted, but a later stop wins) left a stopped process behind with a "calm" `resume` alarm.
4. `createProcessHoldsV1.reconcile` only acted on a deferred continue, so a hold lost, leaked or raced never healed.

## Fix
- `warden/🔁️loop/🟦️.ts`: `verifyContinueHostWardenV1` (new) reads the real state after SIGCONT (`ports.stopped`, default `wardenProcessStoppedV1` in production), repeats, from the second attempt also signals the group where the process leads it, and returns what is still stopped. `resumeHostWardenSuspensionV1` returns that list and uses it; the no-record resume path is verified too. The loop keeps unverified pids in `stranded`, re-continues them every tick (unless an owner claims them stopped or a live suspension holds them) until they really run, and writes `stranded` into the state.
- Admission derives from real states: `stranded` is counted into `wardenHeldSubjects` (TS `hostWardenHeldSubjectsV1`, Rust `gate/🚪️selection/policy.rs`); schema `State.stranded` added (EN+DE).
- `warden/⏯️resume/🟦️.ts`: optional `stopped` and `attempts`; every continue is verified and repeated; `reconcile` continues a really stopped process that no own hold and no warden record holds.
- `slice-pool/🟨️.mjs`: `unpark()` instead of `parked=false` before growing; claim refresh includes `parked`; holds get the real `stopped` check.

## Tests (`repo test-file`)
- `warden/🧪️tests/🟦️.ts`: 88 pass (5 new): fixture `continues` + python oracle `--continues` vs `verifyContinueHostWardenV1`; real child stopped twice then resumed ends running; real child with a stop racing the first two continues ends running; unreachable process is reported in the returned list; real child with leaked/lost hold healed by `reconcile`.
- `warden/⏯️resume/🧪️tests`, `resident/🧪️tests/📈️grant-growth`, `🛟️claim-refresh`: pass.
- Not run: Rust gate (`repo test-rust`); the `policy.rs` change is one added term.
