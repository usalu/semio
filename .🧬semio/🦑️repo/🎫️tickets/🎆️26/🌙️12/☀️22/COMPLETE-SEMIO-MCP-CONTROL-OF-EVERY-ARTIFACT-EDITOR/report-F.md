# 📤️ Owner F: a one-block Note export spends its document-load budget

## Status
**Probable cause, fix in the shared tree, not yet measured.** Another worker (not F) wrote a fix, uncommitted, modified 2026-12-22 03:42: `RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS`, `runtime_live_cleanup_cycle_open`, `runtime_live_cleanup_pump_cycle` in `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`, and `moved` in `🧯️cleanup-pumps/🦀️.rs`. F measured the component published on 21 Dec, which lacks it. It stays probable until a rebuilt Note component has been measured with the probe. No test was run.

## Review of that fix (by reading)
It matches the trace: one caller event per turn and five per maintenance step give one progress turn in about five.

Under a document load one turn does run all five events: the first is unconditional, the next four need only a ready status, no cancellation, `!cx.should_yield()`, `items > 0` and `depth > 0`. The time slice does not gate them. A turn is 5 s with `2^30` work units, and the host driver policy grants 480 M operation items, so neither deadline, fuel nor items should end a cycle that costs about 11 M fuel.

What can still end a turn's cycle early:
- `cx.should_yield()`: turn deadline or fuel. `deadline_exceeded` also counts inside the retirement loan.
- `items == 0` or `depth == 0` after an event. Below `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` (16) the cycle runs but the archive unit starves.
- A status other than `Ready`: a maintenance fault (zero progress, clock, resume, checkout), or `maintenance_pump.try_lock` failing.
- Five events spent without a finished step: a job poll that is not `Outcome`/`Terminal`, or `acknowledge_outcome` returning false, each uses one event; the step then spans two turns.
- A step that ends its session: close, drop and re-admission need more than five events, and `further` excludes `pump.terminal`, so such a step spans two turns.
- Further cycles only: the step moved no item, or the slice (`max(2 ms, remaining / 16)`, about 312 ms) is used up. One interpreted pass costs about 7 M fuel, so expect one to two passes per turn, which is about 80 to 160 turns for this load instead of about 900. `pump.moved` is reset at each call, so a cycle whose acknowledge happened in an earlier turn takes no further cycle.

The outer loop in `drive_turn_retirement` can call the cycle again while its own slice is open; it is not needed for one cycle. `elapsed` now times a whole cycle; an overrun is only traced, not a fault.

## Before measurement
`probe-export-f.py`: live gateway binary (cargo `dev` profile) and published `note` component (built 2026-12-21 21:48), private copy of `os-mcp`, artifact `ctl-note-1`.

- `artifact_export`: `BUDGET_EXCEEDED` after 163.45 s, `910 polls in 150 s, last status Running 10241/10244`.
- One host poll is one guest turn (`poll-input` / `turn-output`, status `MoreWork`), about 0.1 to 0.2 s.
- **Progress arrives in one turn of about five or six.** Of 958 consecutive poll pairs, 765 add 0 units; most of the rest add 49, 64 or 73.
- Guest fuel: about 4.0 M in a turn without progress, about 11 M in a turn with progress. Around polls 497 to 511: four turns `du=0, dfuel=4.0 M`, then `du=73, dfuel=10.8 to 11.7 M`, repeating.

```
499 dt 0.2 du 73 dfuel 10764004
500 dt 0.2 du 0  dfuel 4014385
501..503         du 0  dfuel about 4.0 M
504 dt 0.2 du 73 dfuel 11564760
```

## What this says
About 80 % of the round trips move nothing, each costing about 4 M guest fuel plus a 3.5 KB turn result on the host. The useful work of a ladder pass is small; 10 000 units are about 150 passes.

## Ruled out
- The 32-pump cap (`LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN`): if it bound, every turn would hold several passes. F wrote a change lifting it, found this and reverted it.
- Sleeping between polls, unoptimised wasm (`opt-level = "s"`, thin LTO), per-turn fuel.

## Host side (secondary)
`sample` of the load thread at about 100 s: about 63 % in `KernelPollOutput::advance` (receiving the turn result), about 27 % in the guest interpreter, `_platform_memmove` 26 % self. Hot crates still at `opt-level = 0` in the `dev` profile: `semio-framework-value-native-receiver-protocol`, `-schema-engine`, `-schema`, `-intrinsic`, `-native-storage`, `-native-cursor-backing` (about 15 % of attributed self samples). Not changed, not measured.

## Tests (not run)
- The other worker's gate test `pump_cycle_laws` read `pump-cycle-cases.json`, which did not exist at 04:00, so the crate's tests could not compile. F added that file to match the test; the test code is unchanged. If the author adds their own version, theirs wins.
- F added `pump_cycle_load_laws` with `pump-cycle-load-cases.json`: turn upper bounds of a 10 244-unit load over the gate (161, 81, 6, 1281 turns; one event per turn would need about five times as many). The numbers were computed by an independent Python model. It models the gate, not `drive_turn_retirement` or the job session.
- Command (not run, F starts no build): `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-runtime-instances --lib pump_cycle`

## After measurement (not done)
1. `repo run @semio-tech/s-dev-composition:generate:prototype --output=stream`, then reconnect the `semio` MCP server.
2. `ps -axo pid=,command= | grep "[s]emio-os-mcp stdio"` gives `<pid>` and `<binary>`.
3. `python3 "<ticket>/probe-export-f.py" <binary> <pid> ctl-note-1` prints `seconds`, the reply and `loadPolls`; trace in `🗑️generated/F/trace.txt`. It copies the workspace itself and leaves `os-mcp` untouched.

Before: 163.45 s, `BUDGET_EXCEEDED`, `loadPolls` 959, one progress turn in five or six. Confirmed if almost every load poll adds units and the export succeeds. If progress still arrives every fifth turn, the cause is one of the early ends above or in `drive_turn_retirement`.

## Files
- F added: `probe-export-f.py`, `report-F.md`, `🗑️generated/F/{before.txt,trace.txt}` (ticket folder); `pump-cycle-cases.json`, `pump-cycle-load-cases.json` and the `pump_cycle_load_laws` module in `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/`.
- F changed no product behaviour.
- One `blocker_report` (g1-m14-385).
