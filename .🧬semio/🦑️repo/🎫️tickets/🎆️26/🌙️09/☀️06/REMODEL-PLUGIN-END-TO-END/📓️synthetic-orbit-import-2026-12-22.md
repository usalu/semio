# Example import hang (`synthetic-orbit`, `demo-session`) — 2026-12-22

## Verdict

One guest `poll` call never returns. It is a hang (livelock), not slowness, and it does not depend on document size.
The served component was compiled from a source snapshot in which the live-cleanup pump loop of the reactor turn was unbounded. The working tree already has a bounded loop (all turn files dated 04:07, equal to `HEAD`). The served build is from 05:00 but used the snapshot `~/.l/3f08/c/e4514b6f8c10/.cache/w/92d4f2e3e6` (files dated 04:03).

## Measurements (headless system Chrome, port 60345)

| Probe | Result |
| --- | --- |
| Shard worker CPU, orbit and demo-session | one worker 100 % busy in every 10 s window (9.9–10.1 s of 10 s), all others 0 |
| Messages (demo-session) | last worker reply at 3.09 s; the host's last turn (no events, no command page) is never answered |
| Orbit, long run | worker still busy at the end of a 10 min run; a dev-server reload at ~317 s restarted the page once, so the longest uninterrupted stretch is ~5 min |
| Tasks window | "Document import · remodel", elapsed seconds only. The 33 % bar is the indeterminate style (`w-1/3 animate-pulse`), not a fraction |
| Guest stack, 80 debugger pauses | constant chain `poll` → turn → `drive_turn_retirement` → `plugin_step_live_cleanup` → live pump → worker job → `monotonic-clock.now` |
| CPU split of that worker | ~8.5 of 10 s under `plugin_step_live_cleanup`, ~5.5 s of it in the jco glue for `monotonic-clock.now` |
| Breakpoints per call site | the loop frame is never re-entered; the frames below it are entered again and again |
| Wasm shape | the loop's fall-through is an overflow panic (unbounded `RangeFrom`), matching `for pump in 0_usize..` in the snapshot |

## Cause

Snapshot version of `🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs`:

```rust
for pump in 0_usize.. {
    ...
    if !live_cleanup_pump_open(pump, LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN, urgent, ..., archive_slice_us, funded)? { break; }
```

`live_cleanup_pump_open` let a funded archive load pass the 32-pump limit for as long as its "slice" was open. The slice is 1/16 of the turn's remaining time, and the browser's original turn source lasts 31 536 000 000 000 µs (one year). The archive load stayed "maintenance runnable", so the turn never returned: no status reply, no progress, no cancel.

The snapshot was an uncommitted intermediate edit. Its own comment names what it tried to fix (910 host round trips for a one-block note). The current tree solves that differently: a bounded `for pump in 0..32` with up to 32 pump cycles inside one pump (`runtime_live_cleanup_pump_cycle`).

It is framework code, so every plugin component built from that snapshot is affected. Only the remodel component is built in `b/p/m/browser/prototype/modules` here.

`?example=demo` shows windows because it needs no document import.

## Change

The working tree was already bounded; this adds the law that keeps it so.

- `⏱️quiet-slice-turn/🦀️.rs`: `live_cleanup_pump_open` — one gate for the whole pump loop, never past the limit.
- `🪜️entry-lifecycle-and-retirement/🦀️.rs`: the loop asks that gate.
- `⏱️quiet-slice-turn/🔣️.json`: `livePump` rows (replaces the `archivePump` entry that no test read).
- `⏱️quiet-slice-turn/🧪️tests/🦀️.rs`: `a_turn_takes_bounded_live_cleanup_pumps_however_long_it_lasts`.

Progress and cancellation are unchanged: they need turns that return.

## Tests

| Command (repo root, `T` = this ticket folder) | Result |
| --- | --- |
| `python3 "T/🧪️live-cleanup-pump-oracle.py"` | 6/6 rows; without the limit both year-long rows take 1 turn instead of 595 (red) |
| `sh "T/🐍️cargo-framework-test.sh" …/⚛️reactor/🔄️turn/📦️packages/🦀️rust semio-plugin-reactor-turn quiet_slice` | compiles with the change; the filter matches 0 of 24 tests (the laws live in the companion crate) |
| that test binary with `RUST_MIN_STACK=33554432`, no filter | 24 passed, 0 failed (default stack: `presence_owners_close_after_paid_page_and_fault_release` overflows) |
| `RUST_MIN_STACK=33554432 sh "T/🐍️cargo-framework-test.sh" …/⚛️reactor/🔄️turn/🧪️tests/🧿️companion/📦️packages/🦀️rust semio-plugin-reactor-turn-tests quiet_slice` | **not run**: queued for machine memory for over an hour, then stopped |

## Not verified

- The new Rust law has never been compiled or run, neither red nor green. Run the last command above.

- No browser run of a component built from the current tree. Whether the load now completes, and how fast, is open.
- Each pump reads the clock many times and each read costs microseconds of jco glue. That is the likely next throughput limit; not measured per pump.
- The empty windows after `?example=demo` were not investigated.

## Before rebuilding

Check that the build takes a fresh source snapshot: the `.d` file of the component must not point at `92d4f2e3e6`, or that directory's `entry-lifecycle-and-retirement` must contain `0..cleanup::LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN` or the gate.

## Tools (kept in this folder)

`🐍️synthetic-orbit-probe.mjs` (status + CPU profiles), `🐍️synthetic-orbit-traffic.mjs` (page↔worker messages, guest trace), `🐍️synthetic-orbit-pauses.mjs` (debugger stacks and breakpoints), `🐍️synthetic-orbit-stacks.mjs` (did not work: worker imports are not routable), `🐍️profile-summary.py`, `🐍️profile-tree.py`, `🐍️wasm-locate.py` (names stripped functions by panic locations), `🐍️wasm-shape.py`, `🐍️wasm-names.py`, `🐍️cargo-framework-test.sh`.
