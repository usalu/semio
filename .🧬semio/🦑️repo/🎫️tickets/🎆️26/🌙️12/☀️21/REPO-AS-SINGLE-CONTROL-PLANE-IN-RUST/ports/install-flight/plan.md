# Install flight: a background job never holds a deliberate one up

## Fault (2026-12-22, 14:05 to 14:19)

- The heal of a stale call starts `repo run repo-mcp:install` with `SEMIO_REPO_INSTALL_SOURCE=heal`.
- The TypeScript trampoline admits that install child with `immediate:true`: no memory means exit 75, "does not queue and tries again at a later idle moment".
- The Rust holder reads 75 as transient and sleeps 30 + 60 + 120 + 240 + 300 s inside the flight lock.
- The progress record only exists while a child runs, so a waiter could only count seconds.
- A deliberate install started at 14:12 waited until attempt 5 failed at 14:18:56, then took over and installed.
- Not the flight: the `repo cargo` call that ended with exit 2 after 300.5 s (run 20261222T130542749Z-77447). The Rust cargo path never waits on the flight lock. 300000 ms is `boundedWaitMilliseconds` of `tool-query`/`tool-format` (cargo metadata queuing for memory). This is an inference: that run captured no output.

## Design

| Holder | Deliberate request | Effect |
| --- | --- | --- |
| background: preparing, settling, queued, pausing | arrives | holder ends at once (`Yielded`), request takes the lock |
| background: installing | arrives | holder finishes; the request then runs its own install (never side by side, never trusts an adopted or older result) |
| background without demand, refused or queued 60 s | none | releases the lock, pauses outside it, at most 5 pauses and 900 s, then says so and records `deferred` |
| deliberate | second deliberate | unchanged: one install, the second observes it |
| dead | any | the system frees the lock; the request installs |
| any | cancelled | demand lock is dropped, the holder goes on |

- Demand: shared advisory lock on `reinstall.demand`, freed by the system with its process.
- Phase: `reinstall-state.json` (pid, background, phase, started, phase since, last output line). A waiter appends one EN and one DE sentence to the unchanged door line (the supervisor's wait patterns still match).
- A background flight never waits on another flight.
- A later stale call says that the last background reinstall got no memory, and starts again after the usual interval.

## Files

- New: `✈️flight/🚦️turn/` (rules, policy and texts, shared cases, Rust and TypeScript tests), `✈️flight/🧪️tests/turns.json`.
- `ports/install-flight/flight.patch` (apply with `patch -p1` from the root, after "install captured"): flight, reinstall door, flight tests, reinstall.json description.
