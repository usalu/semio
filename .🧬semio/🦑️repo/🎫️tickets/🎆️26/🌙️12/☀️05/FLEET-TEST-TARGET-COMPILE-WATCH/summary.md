# 🩺 Summary: Fleet Test Target Compile Watch

## What changed

- **Scheduled fleet job.** New sidecar role `health` (`🌐️remote-execution/🛰️sidecar/🏥️health`) and topology child `compile-health` for `member` and `server`.
  - The replica daemon supervises it with lease, record, restart for new code and back-off.
  - It runs `repo fleet schedule --watch` at background priority.
  - Each round compiles every crate with its tests per Cargo workspace (`repo cargo --store=shared --configuration=prototype -- check --keep-going --tests`) plus the wasm family.
  - It runs only while the machine is idle and shares the jobs over the idle machines.
  - The restart scope is own code; foreign changes give 6 h, 24 h and 6 h.
- **Store gate fix.** `repo fleet schedule` now settles the fleet store gate before it reads the machine. Before this it always answered "no fleet store", so it never produced a record.
- **On demand.** `repo fleet schedule --now [--family=tests|wasm]` runs one round now on this machine. It skips the minimum round interval, the idle gate and the sharing.
  - It still skips a job another machine finished for the same revision meanwhile (`job.taken`).
  - It stays cancellable, and the cancel signal now also reaches the snapshot step.
  - It ends with the fleet's broken crates.
- **`--family` filter.** `--family` filters `--plan`, `--once`, `--watch` and `--now`. Bad combinations and unknown families are refused before the store is touched.
- **Tickets.** After every finished job, the machine that ran it syncs one ticket per broken crate check through `repo ticket open|reopen|close`.
  - Ticket settings: emoji 🩹, goal `🎯runningframework`, client `claude-code`, no issue.
  - Title: `Repair <Crate Words> Test Build` (or `Wasm Build`).
  - Each ticket folder gets `first-errors.md` (up to 8 rendered compiler errors, revision, command, blame) and the marker `compile-health.json`. Both are written only when the error digest changes.
  - When a crate breaks:
    - with no ticket yet, a ticket is opened;
    - with an open ticket, the ticket is updated;
    - with a closed ticket, the ticket is reopened.
  - When a repaired crate has an open ticket, the ticket is closed.
  - Blocked crates and job faults open no ticket.
- **Job faults.** A job that fails without a compiler message now keeps the line that names the error plus the last line (`healthFaultV1`). Before, it kept the last three stderr lines, which for a Bun crash are only stack frames.
- **Docs.** The `fleet schedule` synopsis and summary in the operations catalog (en/de), the help snapshots and the build guide (en/de) are updated.

## Tests

- **`🏥️compile-health/🧪️tests/🎫️tickets`** (language-agnostic fixture + Python oracle + Bun).
  - Covers: slug, ticket key, first errors, ticket plan, facts, sync against a temp ticket tree, the demand round (incl. a job taken by a peer), command refusals, the sidecar role and fault extraction.
- **Passing:**
  - compile-health 9/9
  - topology 76/76
  - sidecar restart scope 32/32
  - `repo typecheck --local` over the 8 changed TS files (35 files, passed)
- **Sidecar priority test:** 11 pass, 1 fail. The Python oracle needs `jsonschema`, which this machine lacks (environment issue, not this change).

## First run

- The local `--now --family=tests` run was stopped at the draw session's request: this 16 GB machine is memory-critical. `fleet run` accepts only declared operations, so the round goes through the fleet sidecar instead.
- The sidecar already runs on 6 machines (g1-m05, g1-m11, g1-m12, g1-m14, g1-m18, g1-server) at revision `TG1b-20261205T183331-92decd`, with 815 jobs planned.
- **0 jobs done, 43 failed.** Every job ends with `repo cargo` crashing in Bun inside the source snapshot (`[eval]:256`), before cargo reports anything. `repo fleet status --section health` shows this as one `(cargo)` row.
- **No crate list yet, so no tickets.** There is no list of broken test crates yet. As designed, a job fault opens no ticket.
- **Local repro.** A cheap repro (`repo cargo … -- --version` inside the local snapshot `bench-b`) fails another way.
  - It fails in the build door before cargo, with `Internal error: Bounded physical current reset intent required: partition leases entry <snapshot>/.cache/b/l/image.json is link nlink 1`.
  - Cause: `repo` started from inside a snapshot root treats the snapshot's own `.cache` lease partition as the live one.
  - Both failures show that `repo cargo` cannot yet run with a snapshot root as its working directory.
- **Next step:** with `healthFaultV1`, the next sidecar round (restarted for the new code) records the crash cause.

## Follow-ups

- Make `repo cargo` run with a source snapshot root as its working directory: the fleet machines crash in Bun at `[eval]:256`, and the local repro fails on the snapshot's `.cache/b/l` lease partition. This blocks every compile health job. Alternative: let the round call `repo cargo` from the live root and pass the snapshot through `SEMIO_SOURCE_SNAPSHOT` only.
- Add a `repo` automation client to the ticket client enum (GraphQL schema, Go launcher, Rust), and switch `tickets.client` to it.
- Declare compile health as a `fleet run` operation, so an on-demand round can be sent to a worker.
- Run `--now` under the scheduler's background band, instead of only at the lowest OS priority.
- Install `jsonschema` for the sidecar priority oracle, or make the oracle validate without it.
- The operations help snapshot drift (`test-rust` row, note count 58 vs 57) comes from concurrent edits by other agents.
