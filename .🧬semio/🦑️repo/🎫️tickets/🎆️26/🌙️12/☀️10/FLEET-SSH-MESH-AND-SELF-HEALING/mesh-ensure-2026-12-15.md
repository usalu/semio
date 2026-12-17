# Mesh Ensure in the Native Repo Binary (2026-12-15)

## Findings

- Readiness stages (`READY_STAGES_V1`, `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`): `native` = `repo setup`, `repo-mcp` = `repo run repo-mcp:install` (both `greenSource`), `dependencies` = `repo dependencies sync --all`, `tools` = `repo tools setup all`, `workspace` = `repo run-many --projects=… --targets=build`. Every attempt runs the installed native `repo`; its TypeScript comes from the machine's own worktree, only the Rust binary comes from the fleet.
- Green records: `repo run repo-mcp:install` (script `💻️client/🔌️mcp/📜️script.ts`) publishes a signed receipt `<store>/v1/fleet/green/<triple>/<time>-<sha16>.json` after each successful install (`publishGreenRepoReleaseV1`); no separate promotion. A machine adopts only a receipt whose `contracts` hashes (4 contract files) match its own checkout, so the change touches none of them.
- A stage reruns only when its input digest or the installed generation changes (`readyBinaryStaleV1`) or after 7 days. A machine whose stages are all done and whose `workspace` stage keeps failing therefore does not fetch a new green generation by itself.

## Design

- Schema first: `🕸️mesh/🧬️schema/🔣️.json` gets `Policy.ensure` (interval 10 min, running bound 15 min, loopback probe, store snapshot rules, runtimes), four typed en/de notices `mesh.ensure-*` and the `EnsureFixture` definition.
- Pure rules (`🕸️mesh/🛰️ensure`): `🟨️.mjs` (+ `.d.mts`) and `🦀️.rs` twins, plus Python oracle, over fixture `🧪️tests/🧫️fixtures/🛰️ensure.json`: `decision` (unknown, ready, running, recent, run), `pick` (newest snapshot whose mesh program, required prefixes and all sealed sha256 hashes hold), `gate_version`.
- Runtime only in Rust (`ensure`): reads `.cache/f/machine.json`, probes 127.0.0.1:22977, the installed `mesh.mjs` gate version and the own roster entry; on `run` it picks the snapshot from `<store>/v1/bootstrap/code`, finds bun or node, and spawns `enrol --origin --store --worktree` detached from the snapshot's own mesh program (its closure lives in the snapshot, independent of the stale worktree). Stamp `fleet/ensure.json`, log `fleet/ensure.log` (JSON lines with typed en/de notice), at most one try per interval, a hung enrolment is killed after the running bound, never blocks.
- Hook: `⌨️cli/🚪️entrypoint/🦀️.rs`, after the consent gate, before dispatch (`mesh_ensure` module registered in `🧭️repo-cli/🦀️.rs`).

## Tests

- TS `🛰️ensure/🧪️tests/🟦️.ts` 6/6 (fixture valid against schema, rules, notices, Python oracle 27 checks).
- Rust `cargo test -p semio-framework-repo-cli --lib mesh_ensure` 4/4: fixture, NIST sha256 vector (independent third-party reference), notices, end to end against a temp store with a stub runtime (started, stamped, bounded, tampered file disqualifies the snapshot).

## Live outcome (until 2026-12-16 02:00)

- Code, schema, fixtures and tests are in the live tree; the native build that carries the hook was not finished: `repo run repo-mcp:install` queues behind another machine-wide install flight (pid 20660, started 00:31, still compiling at 02:00), and a direct run from here returned at once with no build (the flight dedupes per source snapshot). The tree's `🗃️bin/release` directory was being rebuilt. No green receipt with the hook exists in `<store>/v1/fleet/green/darwin-arm64` yet (newest: g1-m02 00:57, without it).
- Delivery caveat: m11's readiness worker has all stages done except `workspace`; it fetches a green generation only when stage `repo-mcp` or `native` reruns (input digest or installed generation change, or 7 days). Its tree no longer changes, so the new green reaches it only if that stage reruns.
- m11 changed meanwhile: its attest is fresh again with code fb8a8738 (a different lane got its daemon off the old code), so its own `fleet-mesh` sidecar may now provision it. At 02:00 no roster entry `g1-m11.json` and port 22977 closed (`nc -z -G 2 192.168.178.93 22977`).
- Next: when the flight ends, check `ls <store>/v1/fleet/green/darwin-arm64` for a receipt newer than 00:57 and that m11's `ready-log-repo-mcp.txt` names it; then `nc -z`, `<store>/v1/fleet/mesh/roster/g1-m11.json`, `repo fleet mesh call g1-m11 status`.
