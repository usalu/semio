# DET drain drafts (flight 90, det-drain)

Final home: B/🏡️resident/🛡️drain/ (B = 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build). Mirrors it: 🟦️.ts, 🦀️.rs, 📦️packages/🦀️rust/Cargo.toml (add to root Cargo.toml members), 🧬️schema (en/de texts), 🧪️tests (fixtures shared by TS, Rust and 🐍️oracle.py).

## Where the kills come from
1. 🏛️service/🌐️host/🟨️.mjs `supersededDrainDueV1`: ends a superseded service after 5 min with an idle client (socket destroyed between two requests) and after the stall bound with a plan in flight.
2. same file `drainCutDueV1`/`drainAndExit`: non-reload drain cuts consumers after 5 s; reload cuts after the stall bound.
3. `reapStalePredecessorV1` (wired in ⌨️command/🌐️host/🟦️.ts:35 via `olderBusyServiceV1.reap`): a younger generation SIGKILLs a busy older one with a progress stamp older than 60 s. The promotion SIGKILL on in-flight builds.
4. 🚪️client/🛰️plan/🟨️.mjs:264 `handle.abandon()` (SIGTERM then SIGKILL): the run that started a service ends it on abort/timeout, though other runs use it ("killing a run killed its service").
5. ⌨️command/🌐️host `stop`: SIGTERM to every pid regardless of clients.
`planDaemonHandoverV1` has no production caller. Sealed promotion has no kill call. Service spawn already goes through the detached relay (🪂️detach).

## Wiring after FLIGHT 89 LANDED (each turns one live-red test green)
- machine-daemon: `DaemonProcessV1.clients`, `planDaemonHandoverV1` delegates to `drainVerdictV1`; update oracle and schema.
- service host: `supersededDrainDueV1` = grace passed and no connections and no plans (drop the stall/idle params and policy key `supersededIdleConnectionMilliseconds`); `drainCutDueV1({reason})` cuts only for stop|memory|access-denied|SIGTERM|SIGINT|cancelled or no consumers; descriptor gains `clients` (`lane@pid`) and status reports `stuck`; rewrite 🔀️supersession-drain and 🚰️drain-consumers tests.
- `stop`: `stopVerdictV1`, refusal text to stderr (exit 1), `--force` signals.
- ⌨️command/🌐️host/🟦️.ts: drop `reap`; `predecessorVerdictV1` reports stuck, younger waits to its bound.
- client plan abort path: `abandonVerdictV1({others})` from descriptor clients; unknown keeps.
- run cancel: `killScopeV1` over the ps table; service record `ownerKind:"service"`.
- sealed GC/budget: `retainedGenerationsV1` with live run records and descriptor clients.

## Not run
`repo test-file` exits 75 at the sealed front door (live tree not promotable: 🟢️green/🟦️.ts imports missing green-generation exports; SEMIO_INSTALLED_DRIFT typescript 5.9.3 -> 1.0.0). TS tests and Rust twin are unrun; the Python oracle against the fixture ran with 0 mismatches.
