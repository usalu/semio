# 🎟️ One named job passes a drain mark

Stage `~/.local/share/semio/one-named-job-passes-a-drain-mark-stage`, live base for every file. Nothing was run; only single-file syntax checks, the Python model against the case table, `stage-reach.py` (clean: no contract, Rust, native or worktree file) and the sum:

`28c7d901fe4a1f706dea2059a8a1609e1418e1dba2998a7089dca5983feb295b 11 one-named-job-passes-a-drain-mark-stage`

Script: `T/one-named-job.py` (new; the existing scripts are unchanged). It refuses until the stage is live.

## Files (under RE)

New, `🗓️scheduler/🚰️drain/🎟️pass/`: `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/{🔣️.json,🟦️.ts,🐍️.py}`.
Changed: `🗓️scheduler/🟦️.ts` (call lines), `🗓️scheduler/🚰️drain/⌨️command/🟦️.ts` (`drain pass`, `show`), `🟦️.ts` (control property), `🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`, `👷️worker/🟦️.ts`, `🛰️sidecar/🗓️scheduler/🟦️.ts` (one line each plus import).

## How it works

- `drain pass <origin> --for=<1..10>m --reason=… [--by=…]` on the hub needs a mark on the machine, writes the row `pass.<origin>.<32 hex of SHA-256>` (no new field) and prints the token once. A new pass for a machine voids the earlier one.
- The client adds `semio-drain-pass=<SEMIO_DRAIN_PASS>` to the platform of a request tied to a machine. It is a control property, as `semio-origin` and `semio-peak-mb`: never matched against workers. The action of a remote operation already differs per request (nonce), so no cache result changes. The scheduler removes it from the platform on arrival and keeps the digest only, so journal, status and events never hold it.
- It counts only for a remote operation (`semio-operation`), submitted by a `-server` origin, pinned to that machine, under a mark not newer than the pass, before the ends of both, at most 600 s, on a worker that is not leaving, with no other pass job running there. Class marks and all admission checks stay. A class opened on that machine (`--class=`) works for the pass job, as on an unmarked machine.
- Used at hand-over: the scheduler creates `build-scheduler.drain.passes/<digest>` exclusively first (no write, no hand-over), then logs `scheduler passed: <job> goes to <origin> … : <reason>`. A restart finds the file.
- Workers advertise `semio-drain-pass-reader=1`; the scheduler lists them with its pid in `…drain.passes/readers.json`. `drain pass` refuses while the scheduler or that worker is old, so an old worker never sees the property (its refusal message would print the token).
- An older reader of the marks file sees one more row under an unknown name; every mark holds.

## Cases

Table (with the model): wrong token, no token, replaced token, second job with a used token, two machines, compile unit, checkout test, foreign requester, no mark, span, expiry, mark end, mark cleared, mark set anew, asking before the pass, old worker, restart (used and unused), one job at a time, class mark. Separate tests: token nowhere, older reader, no room, two queued jobs with one token, failed job, expiry while queued, leaving worker, command guards, client property.

Red on live: every test of the file (the module does not exist). The behavioural assertion is in `the scheduler gives every job of the case table the stated outcome`, case `named-job-passes`, step `named`: live answers `drained`, expected `assigned`.

## Tests to run (not run)

```
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🚰️drain/🎟️pass/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🚰️drain/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/⌨️command/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts
```

Also a type check: none was made.

## Overlaps (all against live; whoever lands second merges by hand)

| Unlanded stage | Shared files |
|---|---|
| every-lent-unit-leaves-a-line | scheduler (also the event stage union), sidecar scheduler, `🟦️.ts` |
| room-is-judged-at-the-units-size | scheduler |
| a-closed-machine-takes-small-units | scheduler, drain command |
| one-reading-operation-passes-a-drain-mark | scheduler, worker, client |
| an-opening-ends-with-its-watcher | scheduler, drain command |
| a-marked-machine-says-its-own-answer | scheduler |
| workers-offer-their-execution-program | scheduler, worker, sidecar scheduler |
| worker stages (lane images, lent work behind own, sandbox, upload) | worker |
| a-failed-type-check-shows-its-rows, any-machine-reads-files (both) | client |

Merge points with the two other openings: their `viewsFor`/`passesDrain`/`lentViewV1` and our `passedViews`/`passedPin` must be composed (our view applied over theirs, in `declinedByDrain`, the idle check and dispatch). Their dispatch replaces the `planDispatchV1` line we wrap: pass `this.passes.plan` their plan as `planned`. A pass job must keep `step.pass`, so it is used up before hand-over; a lent or small assignment has none.

## Order of landing

`stage-reach.py` asks for two steps: (1) `🎟️pass/🟦️.ts` and its schema; (2) the six changed files (tests with either). Then the scheduler sidecar on g1-server must restart, and the worker on each machine that shall take a pass. Order between those two is free. Until both run, `drain pass` refuses.

## Doubts

- The raw token lies in the action and command blobs of the content store, which the platform property requires. It is single-use, ends within 10 minutes and counts only for a hub submission.
- That `repo remote-execution run` hands `SEMIO_DRAIN_PASS` through to the client was not checked. If it does not, the job is declined as drained and the script exits 5.
- A queued pass job that a scheduler restart catches loses its digest (not journalled) and is declined as drained.
- A drained worker still gets no demand report, so its own automation does not yield to the pass job.
- A worker with 64 properties registers without the reader mark.
- Markers in `…drain.passes/` are never removed (a few hundred bytes per pass).
- A scheduler test or tool that compares the registered properties of a worker exactly would see the new one; none found by search.

Read by the coordinating session on 31 December, 06:25: no objection. Its tests have not run yet.
