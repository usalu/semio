# Lane RD: supervised serve launches and readiness record

## Done
- Found: dashboard daemon already has `run <id> --detach --wait-ready` (ready URL, supervisor, logs, stop), but only behind `repo dashboard`, which agents must not use. There is no `repo dev` verb; dev servers were started from the agent shell (`repo run <p>:serve &`), so they died with the turn and wrote logs nowhere.
- New `repo serve start|wait|status|list|logs|stop` (TS verb, en+de, schema-first), module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/`:
  - `🧬️schema/🔣️.json`: policy, event, record, fixture schemas, bilingual texts.
  - `🥾️supervisor/`: detached supervisor (own session, no caller stdio). Creates the log first (unwritable -> `log-unwritable`), tees all output, heartbeat every 1 s, journals started/spawned/output/ready/failure-line/failed/exited; fails fast as `no-log` (default 60 s, `--first-log-timeout`), `ready-timeout`, `spawn-error`; ends the process tree on stop file or SIGTERM.
  - `🟦️.ts`: fold of the journal into one record (phase starting/building/ready/failed/stopped, url, firstFailure, failure reason, exit code, heartbeat). A running phase whose supervisor is dead or heartbeat older than 8 s reads as failed `supervisor-lost`, never running.
  - `⌨️command/`: `start [--wait-ready] [--name] [--timeout] [--ready-pattern]` (runs `repo run <target> --output=stream`, reuses a live same-command launch, refuses a different one), `wait` (one blocking call: exit 0 ready + URL, 1 failed/stopped + reason + first failure, 3 timeout, launch keeps running), `status/list` (`--json` = the record), `logs --tail --follow`, `stop` (stop file, then direct tree kill if the supervisor is gone).
  - State under `.cache/f/serve/<id>/` (events.jsonl persisted, heartbeat ephemeral, output.log).
- Wiring: catalog operation + flags (`⚙️operations/🔣️catalog.json`, schema enum, regenerated runtime + help runtime JSON, regenerated help snapshot fixture, requires fixture, scoping noteCount 58->59), dispatch in `📜️script.ts`, `serve` added to buildVerbs in `⌨️cli/🧬️schema/🚪️entrypoint/🔣️.json` and its test fixtures (verb list, route case, query-route rows).
- Tests: `🛰️serve/🧪️tests/🟦️.ts` (15 tests) + language-agnostic fixture + independent Python oracle (`🐍️.py`) + Ajv schema validation.

## Verified-by
- `bun test` (system bun 1.3.14 and bun 1.4.2 from repo tools): serve tests 15 pass/0 fail (real detached supervisor wait/status/stop e2e, no-log fast fail, ready-timeout, spawn-error, log-unwritable, reuse/conflict, exit codes 0/1/3, German texts, Python oracle).
- Operations tests (catalog schema, help snapshots en+de, flags both directions, notes, runtime generators): 27 pass/0 fail.
- `bun .../🚪️door/📜️script.ts serve list` printed "no serves" (TS path wired).

## Follow-up wave (coordinator items)
1. TCP probe: the supervisor emits `ready` for a printed address only after `probeServeAddressV1` (node `net.connect`, `0.0.0.0` probed as 127.0.0.1) succeeds, retrying every 250 ms; a printed address nobody listens on fails as `ready-timeout` with `url: null`. A `--ready-pattern` match without an address is ready at once.
2. Node: new dependency-free `🛰️serve/🧮️core/🟦️.ts` (policy, classify, journal, fold, liveness; node built-ins only) is the only import of the supervisor besides an optional dynamic import of `terminateOwnedProcessTree` (falls back to a local process-group / `taskkill /T /F` kill). The entry runs under `node` 24 strip-only types (test spawns `node` on the entry).
3. Migration: no `os/dev` script launches servers itself; the places that told agents to start servers (`🐾️pets/README.md`, `🎤️presentation/README.md` x2: `repo run <t>:dev --detach --wait-ready`, a flag `repo run` does not have) now say `repo serve start <t> --wait-ready`. `os-mcp` README line (`semio run tool:... --detach --wait-ready`) left: not a `project:target` form.
4. Docs where agents read usage: new note on `serve` and a note on `run` ("never background a long-running target; use `repo serve start ... --wait-ready`") in `⚙️operations/🔣️catalog.json` (en+de, flows into `repo run --help`, `repo serve --help`, help snapshots), plus rows in `🦑️repo/README.md` (en+de operations tables). Runtime/help JSON and help snapshot regenerated; scoping noteCount 61.
5. `## Wave 12/10` in coordination.md now holds "INSTALL REQUEST (RD serve verb)".

Re-verified (bun): serve 17 pass, operations 22 pass + requirements/runtime/help-runtime pass.

## Pending after install
- Installed binary still answers `Unknown command "serve"` (checked after the request was posted): verify `repo serve list` once IN2 installs.
- Rust entrypoint tests: `repo cargo -- test -p semio-framework-repo-cli --lib entrypoint` started, log `🗑️generated/rd/cargo-entrypoint.log` (see the Rust line below if it finished).

## Not done
- `repo test-file` runs queued >30 min under fleet load and were stopped; verification used bun directly.

## After install 80beca077db0
- `repo serve list` from the installed binary: works ("no serves").
- Round trip `repo serve start @semio-tech/semio-tech-play:serve --name=rd-roundtrip --wait-ready --timeout=480`: the verb, supervisor, log, journal, `status` from another shell and exit code 3 all worked (phase `building`, 6 KB log, the supervisor outlived the calling shell). The target never became ready: the host was loaded and the task sat in "Waiting for the repo graph service (324 s)". Result: NOT a ready round trip; no address was printed.
- Defect found by it: `--timeout` also set the supervisor's ready deadline, so the wait timeout (exit 3, "it keeps running") actually failed the launch (`ready-timeout`) and killed the tree. Fixed in `⌨️command/🟦️.ts`: the supervisor deadline is now always the policy value (900 s); `--timeout` only bounds the wait. Serve tests 17 pass after the fix; the installed binary runs the sealed snapshot, so the fix reaches it only after promotion.
- `repo serve stop rd-roundtrip`: "not running (failed)" (record already terminal).
- Rust entrypoint tests: foreground run started, still compiling at the time of writing (see next line if it finished).
- Rust entrypoint tests (foreground, after install): compile error in the `semio-framework-repo-cli` lib test target: `E0425 cannot find function policy_admitted in crate::repo_cli::capacity_observation` (a capacity-observation test helper from a peer lane, not serve). No entrypoint test ran. Rerun once that is fixed.
