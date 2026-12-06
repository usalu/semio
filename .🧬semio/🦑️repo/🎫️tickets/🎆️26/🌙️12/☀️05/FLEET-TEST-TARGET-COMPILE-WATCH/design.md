# 🩺 Design: Fleet Test Target Compile Watch

## Findings

- `repo fleet schedule` (module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health`) already plans one `repo cargo … -- check --keep-going --tests --message-format=json -p …` job per Cargo workspace and crate group (family `tests`) plus a wasm pass (family `wasm`), shares the jobs over idle fleet machines, yields to interactive work and publishes a compile health record per machine that `repo fleet status --section health` merges.
- It never produced a record:
  1. `runHealthCliV1` called `journalMachineV1` without settling the store gate first (`journalSettleV1`), so it always answered "This checkout has no fleet store" (every other fleet command settles first).
  2. Nothing starts it: `--watch` is only suggested in a text; no sidecar, service or timer runs it.
- No ticket is opened for a broken crate; the record keeps only the first error (400 characters).

## Decisions

| Concern | Decision |
|---|---|
| Scheduled fleet job | New sidecar role `health` of the build sidecar launcher (`🌐️remote-execution/🛰️sidecar`), declared as topology child `compile-health` for `member` and `server` (every machine). The replica daemon supervises it (lease, record, restart for new code, back-off); it runs `healthWatchV1` at background priority. Kill switch: `SEMIO_FLEET_SIDECARS` (existing) or child `enabled`. |
| On demand | `repo fleet schedule --now [--family=tests\|wasm]`: one round now on this machine, without the minimum round interval, without the idle gate and without sharing (every job not done for this revision runs here), still cancellable and at the lowest priority. `--family` also filters `--plan` and `--once`. |
| Tickets | After every finished job, the machine that ran it syncs one ticket per broken crate check (crate × family) through `repo ticket open\|reopen\|close` (client `claude-code`, goal `🎯runningframework`, no issue). Title `Repair <Crate Words> Test Build` / `… Wasm Build`; slug by the repo slug rule. The ticket folder gets `first-errors.md` (first `errorsPerCrate` rendered compiler errors, revision, command, blame) and `compile-health.json` (marker: crate, family, workspace, revision, first error). A crate that compiles again closes its open ticket; a closed ticket of a crate that breaks again is reopened. Blocked crates and job faults open no ticket. |
| Vocabulary | The ticket client is a closed enum shared by GraphQL, Go and Rust; adding a `repo` automation client is a follow-up, so the policy (`🏥️compile-health/🔣️.json` `tickets.client`) uses `claude-code`. |
| Tests | Language-agnostic fixture `🏥️compile-health/🧪️tests/🎫️tickets/🔣️.json` with a Python oracle (`🐍️.py`) for title, slug, ticket plan and error extraction; Bun test compares implementation, fixture and oracle. Command test for `--now`/`--family` parsing and the settled store. |
