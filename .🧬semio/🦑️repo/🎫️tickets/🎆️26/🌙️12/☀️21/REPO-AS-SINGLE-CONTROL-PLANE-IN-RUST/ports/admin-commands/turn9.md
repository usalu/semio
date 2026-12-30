# Turn 9: administrative commands

State: four ports written, **no Rust compiled**. Run from the repo root, in this order.

## Already in the tree
The exit codes of the TypeScript routes (`exit-twins.py`, applied 22 Dec, not to be run again); every Bun test below is green.

## 1. Before
- Workspace member and lock entry of `semio-framework-repo-outcome` exist (turn 8).
- `python3 <this folder>/fleet-wiring.py`, then `mkpatch.py wiring-1-service-stop.json wiring-1-service-stop.patch` and `mkpatch.py wiring-2-fleet.json wiring-2-fleet.patch`; `git apply --check` both.

## 2. Apply
- `git apply wiring-1-service-stop.patch wiring-2-fleet.patch`
- `python3 <this folder>/turn9-twins.py` (the texts and TypeScript route that promised `repo affected --dependents`)
- Rewrite the dependents answers from the changed route: `SEMIO_WRITE_VECTORS=1` on `B/🦀️rust-change/⌨️command/🔭️dependents/🧪️tests/🟦️.ts` (the usage text changes).

## 3. Test
- `ntc.sh` crates: `repo-cli-resident-client repo-cli-fleet-command repo-rust-change-command`
- Bun: the `🟦️.ts` beside each new Rust test (stop, hostname, call, dependents, interface digests), plus `B/🚢️fleet-status/🧪️tests`, `B/🚢️fleet-status/🕸️mesh/🧪️tests`, `B/🏡️resident/🧪️tests/{🔭️all-generations,🛡️consent-service}`, `B/🦀️rust-change/🧪️tests`.

## `scheduler run` (same turn, after the above)
`git apply wiring-3-scheduler-run.patch`, then ntc crates `process-job-limit repo-scheduler-command`. Bun: `termination/🧱️job-limit/🧪️tests/🟦️.ts` (13/13 before wiring), `scheduler/⌨️command/▶️run/🧪️tests/🟦️.ts` (9/9 before wiring).

## Schedule and sweep planning (same turn, after the above)
`git apply wiring-4-planning.patch` (two workspace members, nothing dispatches to them), then ntc crates `repo-broken-sweep repo-compile-health-plan`. Bun (both 1/1 before wiring): `💥️broken/🧪️tests/⚖️parity/🟦️.ts`, `🏥️compile-health/🧪️tests/⚖️parity/🟦️.ts`; the inputs come from `build-cases.py` beside them, the answers are pinned with `SEMIO_WRITE_VECTORS=1`.

## Oracle results before the wiring
| Suite (Bun) | Result |
| --- | --- |
| service host stop cases | 12/12 |
| hostname cases | 16/16 |
| mesh call cases | 34/34 |
| broken dependents answers (13) | 1/1 |
| interface digest vectors | 1/1 |
| `🚢️fleet-status/🧪️tests` | 52 pass, 2 skip |
| `🚢️fleet-status/🕸️mesh/🧪️tests` | 16/16 |
| resident `all-generations`, `consent-service` | 4/4, 31/31 |

## Not ported
- `scheduler run`: needs a native job limiter (watchdog, cgroup, job object; `B/🧱️job-limits`) and a native capacity grant for a nested `repo` command.
- `fleet schedule`, `fleet broken sweep`: need a native snapshot lane (`B/📸️snapshot`) plus the compile-health (30 KB) and broken (60 KB) logic.
- `service host run`: the TypeScript graph service itself.

## Lane-independent pieces (added after wiring-4 was first written)
wiring-2 now also adds the root member `🦀️rust-change/📦️packages/🦀️rust`. With wiring-4 also build `repo-rust-change-graph`, `repo-broken-sweep`, `repo-compile-health-plan` tests. TypeScript oracles: the `🟦️.ts` in `🦀️rust-change/🧪️tests/🕸️graph`, `🦀️cargo-closure/🧪️tests/🩹️tolerant`, `💥️broken/🧪️tests/{⏱️watch,📥️records}`, `🏥️compile-health/🧪️tests/{🏃️round,📥️records}`.

## Before wiring-4
Run `stage/apply-ports.sh` once (header says how); wiring-4 lists the package it creates, wiring-3 exports the scheduler's `directory`. Then also test `repo-compile-health-ports`.

- After the turn's patches, before the first build: `cargo update --workspace --offline` (Cargo.lock lacks the new crates and edges; reported by ad7ab4b1254445e3c from the rehearsal). `stage/apply-ports.sh` must run before wiring-4.

## repo-cli dependencies (23 Dec, fixed in the sources)
`repo_cli` mounts the fleet command and the resident client by `#[path]`, so wiring-1 now gives it `semio-framework-repo-resident-drain` and wiring-2 (`fleet-wiring.py`) `semio-framework-replica-sidecars`. Add `repo-cli` to the ntc crates of step 3. `fleet-wiring.py` is the only source of `wiring-2-fleet.json`: never edit that file by hand.
