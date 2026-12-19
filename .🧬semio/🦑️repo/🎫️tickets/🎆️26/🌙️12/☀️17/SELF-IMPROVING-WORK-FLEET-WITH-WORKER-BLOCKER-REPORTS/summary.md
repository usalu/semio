# 🚧️ Summary: Self-Improving Work Fleet

## Result

Blocker feedback from the fleet is now a first-class, event-sourced repo mechanism, so the
coordinator no longer gathers it by hand.

1. **Report.** Every worker agent reports a blocker together with a suggested long-term fix, in
   parallel to its work:
   - MCP: `blocker_report`;
   - CLI: `repo blocker report --severity --category --summary --suggestion --suggestion-kind --scope [--area --detail --evidence --ticket]`.
2. **Store.** Each machine appends only to its own `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`.
   - Records use the same `semio.event/1` format as `📡️events`, with sequence and checksum.
   - The replica copies the file to every machine in about a second. Because each machine writes
     only its own file, last-writer-wins replication cannot lose events, and offline workers keep
     appending.
3. **Deduplication.** A report with the same fingerprint confirms the existing blocker instead of
   creating a new one.
   - The fingerprint is built from the category, the area and the summary tokens.
   - A report or confirmation of a blocker triaged as `duplicate` counts for the blocker it
     duplicates.
   - The answer lists similar open blockers, so the agent can confirm one explicitly with
     `blocker_confirm`.
4. **Coordinator view.** `repo blocker list`, MCP `blocker_list` and the resource `repo://blockers`
   rank the blockers.
   - Order: untriaged first, then by priority.
   - Score: severity × occurrences × distinct origins × fleet scope × recency (72 h half-life).
   - The coordinator decides with `blocker_triage` (accepted with p0–p3 and a ticket, duplicate,
     deferred, rejected). Workers or the landing ticket close a blocker with `blocker_resolve`.
5. **Making it automatic.**
   - The repo MCP server `instructions` (English and German) tell every client to report in
     parallel to its work.
   - The `blocker_report` tool description carries the trigger.
   - The skill `.agents/skills/blockers/SKILL.md` describes both the worker and the coordinator
     role.
   - A new neutral hook event, `agent.tool.failed`, makes every failed tool call inject a reminder
     into the agent's context to report a blocker with a suggestion. Trivial failures and
     cancellations are skipped. It is installed for Claude Code through `PostToolUseFailure` in
     `.claude/settings.json` and can never block the agent.
6. **Protocol switch.** The coordinator brief and log of `26/12/08/CLEAR-WORKFLEET-BLOCKERS` now
   send workers to the blocker log instead of free-text `coordination.md` lines.
7. **Backlog imported.** 27 open blockers curated from the manual coordination files are in the
   log as origin `g1-server`, and a first triage is done:
   - p0: half-written peer edits in the live tree, replica last-writer-wins data loss, and no
     worker reaching ready;
   - p1: self-reinstall on the fold-safe partition, the CAS reserve, and old native daemons;
   - resolved: the compiler-custody build break, which landed meanwhile;
   - dogfooded: g1-server-38 (machine-local event lock) and g1-server-39 (domain verbs accept a non-repository cwd as root) were reported through the new CLI.

## Architecture

| Layer | Location |
| --- | --- |
| Schema (single source) | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧬️schema/🔣️.json` |
| Event kinds | `📡️events/🧬️schema/🔣️event-kinds.json`: `blocker.report`, `blocker.confirm`, `blocker.triage`, `blocker.resolve` |
| Domain (Rust) | `🚧️blockers/`: model, fingerprint, origin, store, replay gate, projection, wire |
| Independent oracle | `🚧️blockers/🔮️oracles/🐍️.py` (Python + jsonschema) produces `🧪️tests/🧫️fixtures/🔬️expected.json` |
| Language-agnostic tests | `🚧️blockers/🧪️tests/*/🥒️.feature`: dedupe, ranking, lifecycle, schema conformance, replay validation |
| GraphQL | queries `blockers`, `blocker` and `blockerWarnings`; mutations `blockerReport`, `blockerConfirm`, `blockerTriage` and `blockerResolve` |
| CLI | `repo blocker report, confirm, triage, resolve, list, show` (`⌨️cli/🧭️repo-cli/🚦️verbs/🚧️blocker-verbs`) |
| MCP | tools `blocker_report`, `blocker_confirm`, `blocker_triage`, `blocker_resolve` and `blocker_list`; resource `repo://blockers`; server instructions |
| Hooks | `agent.tool.failed` in `🧩️providers` and `🪝️hooks`, in both the Rust and Go implementations |

Origin resolution is the same as for file claims: `SEMIO_FLEET_ORIGIN`, then
`.cache/f/machine.json` `originId`, then the normalized host name.

## Verification

On g1-server, `repo cargo` refuses with `stale-binary-contract`, because the self-reinstall fails
on the fold-safe Rust partition. Everything below therefore ran on the native fallback described
in `native-cargo-fallback.md`.

- **Blockers crate:** 13/13 tests pass, and the Python oracle verifies the fixtures byte for byte.
- **GraphQL:** graphql-schema passes 2/2 (the SDL equals the real `render_sdl`), and graphql
  passes 15/15.
- **Library tests:** repo-hooks passes 6/6 and repo-providers 12/12.
- **Harness-only failures:** repo-graphql-fs and repo-mcp each fail only tests that need the `repo` harness's owned test-artifact directory, which native cargo does not provide; the new blocker tests in graphql-fs pass.
- **Binary build:** the `repo` binary (`semio-framework-repo-cli`) builds natively.
- **CLI smoke test:** report, dedupe (2x), confirm, triage, resolve, show and list (table and JSON)
  all work. MCP `blocker_list`, `repo://blockers` and the server instructions answer correctly.
- **Hook smoke test:** run through the Go hook command path, a `PostToolUseFailure` emits
  `hookSpecificOutput.additionalContext`.

## Rollout

Rollout does not wait for a fresh binary: blocker reporting already works on every worker.

- **TypeScript twin.** `🚧️blockers` has a TypeScript implementation that writes the same per-origin log, documented in `blockers-typescript-twin.md`. Stale launchers run it as a script, so every worker can report today:
  `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report|confirm|list|show …`
- **Verified on a stale launcher.** `list` shows the entries written by the Rust code, and `report` created g1-server-42.
- **Workers told.** The skill, the hook reminder text and the `CLEAR-WORKFLEET-BLOCKERS` brief and coordination log all point to this entry point.
- **Native CLI and MCP tools.** These reach workers once a `repo` built from this checkout installs. The install is still blocked by g1-server-3 and g1-server-42, the "Existing lease database required" install failure.

## Harness results

- **Unit tests.** `repo test-file …/🚧️blockers/🧪️tests/🔬️unit/🟦️.test.ts` passes: 8 tests pass and 5 native cross-tests are skipped.
- **Five blocker feature cases.** Each now has a Python oracle adapter, and in all five the TypeScript and Python rows agree with full parity (2/2, 1/1, 1/1, 2/2 and 1/1). The harness still marks each case FAILED, but only because "rust subject host preparation exited 2": the installed `repo` is older than the checkout's Cargo contract, which is blocker g1-server-3. The Rust side passes natively: 13 crate tests and an exact fixture match with the oracle.
- **Go.** In the event-kind catalog case, 4 of 4 runs pass with 2/2 parity, Go included. Rust subject preparation fails there for the same reason.
- **Fixes found by the harness:**
  - The TS store called `tryLock()` without a mode, which the physical lock now requires; it is now `tryLock("exclusive")`.
  - A repeated `--evidence` kept only its last value, because the command framework did not accumulate repeated list flags. It now accumulates them the way Go pflag does.

## Round 2: the fleet reports by itself

### Fresh `repo` installed fleet-wide
- **Install:** the install now succeeds on macOS through the peers' native fallback. g1-server installed and published two generations (71e53e7a, then 691b1e63), so `repo blocker …` and the MCP tools are native.
- **Fixed on the way, unrelated to blockers:**
  - `semio-os-store-sync-native`: `DocumentRecord::Pair` now records the pack and SPR (the document's two data fields) byte ranges.
  - Test-run retention: the bulky-child sweep retries a bounded, schema-declared number of times and then holds the run, so a straggler process writing into the folder (ENOTEMPTY) no longer fails a case that passed.
  - The cleanup command schema now declares `maximumInventoryMilliseconds`, and the missing `window.json` fixture exists. Without the key, every Rust subject host preparation panicked.
  - Rust cargo and test-rust sessions fall back to the plain native store on darwin hosts without the case-sensitive compiler partition. The decision is declared in the same schema as the install fallback. See `rust-compiler-custody-native-fallback.md`.
  - The workspace release build has 9 fewer errors (see `workspace-release-build-fixes.md`). The remaining one, the projection capture wire protocol, is blocker g1-server-187.

### Workers report automatically
- **Readiness reporter:** the worker readiness supervisor reports every failed stage (blocking) and every degraded readiness (degrading) as a fleet-scoped blocker for its own origin, in parallel to its work. It never blocks the supervisor. See `worker-readiness-auto-reports.md`.
- **Live result:** 10 workers (g1-m02, m03, m07, m08, m11, m12, m15, m16, m18, m20) now write `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl` themselves. The Node.js pin mismatch was confirmed by 6 workers through fingerprint dedupe alone.
- **Cause line:** the summary comes from the declared cause line (`First failure:`, `Internal error:`), not from the last log line. Run ids, pids and the German half of bilingual lines are normalized away. TypeScript and the Python model agree on the shared vectors (6 tests).

### Coordinator acted on the ranked output
- **Folding the noise:** 134 noisy auto-reports filed before the cause-line fix were folded with `fold-readiness-duplicates.py` into 11 real fleet blockers through duplicate triage.
- **Duplicate history:** a blocker's occurrences, origins and score now include every duplicate folded into it (Rust, TypeScript and Python oracle, plus a new `rollup` scenario). See `duplicate-history-rollup.md`. g1-m11-1 shows 68 occurrences.
- **Decisions:**

| Decision | Blockers |
| --- | --- |
| Accepted p0 | g1-server-42 (install lease database), g1-server-48 (Rust custody), g1-m15-16 (install fallback compile) |
| Accepted p1 | worker-status service, native storage placeholder, native image missing, leases partition |
| Rejected | g1-server-43 (wrong cause, disproven with `cargo tree`) |
| Resolved | g1-server-42, -46 and -48, and g1-m08-1 (Node pin, fixed by a peer) |

### Harness: all seven cases pass end to end
`repo test-file` now gives a plain **passed** for the five blocker cases and the two hooks cases. Each run includes the Rust, TypeScript, Go and Python adapters and full oracle parity. To get there, these fixes landed:

| Blocker | Fix | Report |
| --- | --- | --- |
| g1-server-48 | Rust compiler custody falls back to the native store | `rust-compiler-custody-native-fallback.md` |
| g1-server-189 | The hermetic host `Cargo.lock` is seeded from the workspace lock, so the yanked but pinned `serde` stays selectable | `hermetic-host-lock-seeding.md` |
| g1-server-191 | Writable Go module caches, sweeps that unlock read-only trees, and removal-only retention on full partitions | `full-partition-reclamation.md` |

Still open and recorded in the log for the coordinator:
- g1-server-187: the projection capture wire protocol, owned by a peer.
- g1-server-195: `repo cache gc` tools repair fails at a wasm-bindgen path boundary.
- g1-server-47: two cache-store tests fail.
- The accepted p1 worker readiness faults.

## Round 3: the coordinator works the ranked list fleet-wide

The coordinator read `repo blocker list` (ranked by score, duplicates rolled up), grouped the top families, and handed each family to one agent. Each agent root-caused the family, fixed it for every worker, and resolved or triaged its blockers. Every family has its own report in this folder.

### Reporting got sharper
| Change | Report |
| --- | --- |
| The fingerprint no longer depends on the readiness stage, so one cause folds across stages. Sizes, durations and inline JSON fold to `<n>` or to the JSON's `reason`. | `auto-report-dedupe-round3.md` |
| `repo blocker list` prints one language only. | `auto-report-dedupe-round3.md` |
| Every failed stage log ends in a declared cause line, and 67 "exit code 1" reports were re-derived into their real families. | `opaque-exit-causes.md` |
| A compile or import error in a recently edited file is `source-in-flux`: it is retried after the tree settles and folds to one blocker per file. | `source-in-flux-gate.md` |
| Stale-base overwrites found by the replica are named as findings. | `replica-stale-overwrite.md` |

### Fleet-wide fixes by family
| Family | Fix | Report |
| --- | --- | --- |
| Dangling `node_modules` links (`@iarna/toml`) | The bootstrap heal runs before any import, with sh and ps1 twins. | `iarna-toml-dangling-link.md` |
| Storage partitions, leaked images, APFS commitments | Reads use removal-only custody. Leaked `birth-*` and obsolete lane images are reaped, and sparse images are compacted. Dead holders' commitments are reclaimed. The rust cache image is sized to the host and falls back to a degraded native lane. | `worker-storage-faults.md`, `leaked-image-reclamation.md`, `apfs-commitment-faults.md` |
| Darwin compiler fence and lane paths | A private fence, and the lane moved to the short root `~/.l/<4hex>/x/p-<8hex>`. Path-budget offenders went from 456 crates to 0. | `worker-compiler-faults.md`, `compiler-lane-path-budget.md`, `compiler-lane-short-root.md` |
| Expired readiness and crash loops | An expired record restarts the agent, and crashes are recorded. The ready role falls back to a sealed snapshot when the live tree won't import. `ready.json` reports the repo generation. | `expired-readiness-workers.md`, `ready-role-sealed-fallback.md` |
| Dependency store | `dependencies lock` and publish are bounded and report progress. The ownership index is saved. Store generations are write-once, because the CAS reflink rewrite was removed. | `dependency-publish-progress.md`, `store-generation-rewrite.md` |
| Process leaks and load | Test runs carry a token and leftovers fail the run. Cargo sessions reap their whole group on cancel or parent death. | `test-process-leaks.md`, `cargo-orphan-reaping.md` |
| Snapshot slot races | Lane readers are registered, so retirement cannot pull a slot from a live reader. | `snapshot-slot-reclaim-race.md` |
| Memory admission | A request that doesn't fit is reshaped instead of refused, and the launcher no longer refuses forever. | `memory-admission-refusals.md` |
| Tool pins | wasm-pack, wasm-bindgen and node are probed and upgraded zero-touch. | `wasm-tool-pins.md`, `node-bazel-pins.md` |
| Install stalls | Frozen time is credited to the watchdog, and lease waits get their own budget. | `install-end-to-end.md` |
| Green generations | An elected heal install republishes a green receipt after every contract edit, and the `repo-mcp` stage waits for it. | `green-republish.md`, `heal-aware-repo-mcp.md` |
| Worker status and launcher | A silent first start is retried, and stage retries show the real fault. | `worker-status-and-launcher.md` |
| Stale overwrites | Earlier content found on resume is never republished. | `replica-stale-overwrite.md` |

### Fleet state
- **Installed generation:** g1-server runs 89f45bf6. Workers adopt published green receipts, and the heal watcher keeps one available.
- **Readiness:** the furthest workers have reached the later stages (m11 workspace 6/6, m10 repo-mcp). The rest sit on the families above, whose fixes reach them with the next promotion.
- **Need an operator:** m02 is powered down, m09 was never enrolled, and m19 is retired.

## Follow-ups (recorded as blockers or deferred audit items)

- Audit items 12 and 16 are deferred (request constructors; German MCP tool descriptions need a
  language dimension in `descriptions.json` for all tools).
- The `*.jsonl.lock` append lock sits next to the log; it is now ignored by git. A machine-local
  lock directory in `📡️events` `Store` would be cleaner.
