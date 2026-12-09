# test-contract g6-dashboard

Status: every case was rewritten to the contract (feature tags, adapters, oracle registry, legacy deleted, fixtures moved) and statically reviewed twice. **Nothing was compiled or run**: the host capacity gate (2048 MB per probe, 4096 MB per typecheck, 44+ requests queued, 0 MB provisionable) never admitted the contract probe, `repo typecheck` or `test-parity` runs of this group. Every case is therefore *unverified*; a parent-written static linter (tags, oracle/profile/capability match, adapter entry points, fixture URIs incl. trailing-dot URIs, Outline `id` columns, description prose) reports OK for all cases. Probe output, if it arrives, is in `🗑️generated/test-contract/g6-dashboard/probe1.txt`.

Parent fixes after the forks: footer-hints fixture moved to `🧪️tests/🧫️fixtures/⌨️footer-hints/` (owner-level copy deleted, terminal runtime-audit path repointed); feature prose ending a `shared://` URI with a period made a bogus unresolved fixture (controls, preferences) and was reworded; dispatch Outline lacked an `id` column and got one.

Known coverage reductions (to port later): panes 7 scenarios, control-plane ~17 of 21 (stale/watcher/Nx/launch-wrapper), sessions 5 of 7, preferences 4, controls (Windows code page, TUI scenarios); execution moved to `📚️library/⚡️caching/🧪️tests/🧊️dashboard-execution/` (dashboard ships only Rust). Follow-ups: append new oracle ids to `oracleIds` in root `🔒️dependencies.json`; shared Rust harness lives in `🌀️daemon/🧪️tests/🧰️harness/` (cross-case, README prefers per-case helpers); pyte not available for replay (no-oracle decision).

## Per case

# command-tree-projection
- Oracle: existing registered oracle of the case (feature tags kept); Rust subject handlers in `🦀️.rs` build the workspace from `shared://🌳️command-tree-projection/🏗️workspace.json` and call `command_tree::tree_json_text`, a reversed-order property, and the playground renderer outline (react, wgpu-wasm, wgpu-native) through `Registry::build` + `resolve_with`.
- Legacy: `🛝️playgrounds.feature` folded into `🥒️.feature` as an Outline with an `id` column; stale Rust path fixed; `🛝️playgrounds.feature` deleted.
- Verification: NOT verified. `repo tools exec bun -- contract-probe.ts <case>` never ran: the host was capacity-gated ("not enough free memory", 44 requests ahead; the registry probe was killed after 244 s at exit 143, the earlier command-tree-projection probe stayed queued). No Rust compile, typecheck or test-parity run happened for any code written in this group.
- Remaining breach: unknown until probed; risk is Rust API assumptions (Facts struct literals, ctx.input_json URIs).


## Static review

Static review: every crate API used by the Rust adapter (command_tree::tree_json_text, Facts, PlaygroundFacts, Registry::build, Request, resolve_with, playground_target, Launch processes) exists and is pub with the field names used. Not compiled or run.

# 🌀️control-plane

- Oracle: dashboard-node-child-process (Node 24 child_process/net/http, native, executables node)
- Scenarios: 4: start-with-cwd-and-environment, detach-and-reconnect, no-orphans-after-shutdown (unix), task-environment-boundary
- Adapters: 🟦️.ts oracle, 🦀️.rs subject; shared://🌀️control-plane/child.mjs (new Node child program); shared Rust harness 🌀️daemon/🧪️tests/🧰️harness/🦀️.rs, Node child fixture
- Deleted legacy: legacy 🟦️.ts (223-line Bun test; copy kept as f2/legacy-control-plane.ts). Dropped 17 stale/ unportable scenarios: source-watching, per-renderer watchers, descriptor rebuild, Nx/launch wrappers, named-pipe gap, endpoint hash (no XXH3 library available), delivery/launch-recovery tables (private module), input backpressure
- Registry: fragments f2/oracles-1.json, oracles-2.json merged via merge-oracles.py

## Verification
STATUS-PLACEHOLDER

## Static review

Read against the daemon crate and the Node oracle: the boundary fold (`supervisor::child_environment`) matches the oracle's object semantics, order included. Remaining risks: `shutdown` shells out to `kill -0` (unix only, as its platform tags say); the oracle's `alive` can see an unreaped zombie only if Node does not reap, which libuv does.

# 🕹️control

- Oracle: dashboard-node-child-process
- Scenarios: 4 (titles unchanged): launch-ready-address, member-ends-before-ready, cancelled-run, logs-without-daemon
- Adapters: 🟦️.ts oracle, 🦀️.rs subject; shared Rust harness 🌀️daemon/🧪️tests/🧰️harness/🦀️.rs, Node child fixture
- Deleted legacy: none
- Registry: fragments f2/oracles-1.json, oracles-2.json merged via merge-oracles.py

## Verification
STATUS-PLACEHOLDER

## Static review

Checked: `semio-framework-repo-dashboard-launch` has a `subjectHostPackages` row and the identifier is named in the adapter; `control::{run,tasks,act,logs_offline,Wait,Action,RunError,Started}` and `SpawnGroup::from_launch` match. Remaining risk: `readyUrl` is the printed address without its trailing slash plus the declared path (`🟢️ready` `finish`); the oracle strips the slash itself, so both agree only while the matcher ends before the slash.

# ⌨️ controls
- Oracle `dashboard-ajv-controls`: Node readline (byte decoding), Ajv 8.20.0 (shipped keymap and footer-hint vectors against their schemas), Bun `stringWidth` (cell widths). Adapters: `🟦️.ts` (oracle), `🦀️.rs` (subject over `AnsiParser`, `spec_of`, `Keymap`, `fit_hints`).
- Scenarios (3, differential): leader-key-opens-settings, unicode-survives-decoding, notice-takes-room-from-hints.
- Deleted/replaced: legacy 242-line Bun test in `🟦️.ts` (rewritten as the oracle adapter).
- Dropped from the feature, still covered by unit tests: listing from keymap+catalogue (labels/panes), the TUI journeys (moved to panes: tasks list, menu, confirmation), the Windows code-page scenario (cfg(windows) only, `🪟️native-windows` unit tests).
- Verified: NOT yet. Probe and `test-parity` runs were queued behind host memory capacity ("not enough free memory", past the 300 s wait limit); nothing compiled.
- Remaining breach: unknown until probe/run; root cause of non-verification is host capacity.

# 🗺️ coverage
Verification: not run to completion. The host reports "not enough free memory… waiting", so no probe, Rust compile, typecheck or `test-parity` result exists for this case yet. Every claim below is by construction only.

- Oracle: `dashboard-ajv-registry-coverage` (Ajv 8.20.0 plus an independent TypeScript resolver, moved to `🔮️oracles/🗺️registry-resolver/🟦️.ts`), capability `dashboard-coverage`.
- Adapters: `🦀️.rs` (inventory + registry crates; launches normalised), `🟦️.ts` (oracle). 8 scenarios, seven differential, one property (ports).
- Fixtures: `shared://🗺️coverage/🔣️.json`; reuses F3's `shared://🎮️registry/🏗️workspace.json`.
- Deleted: `🗺️coverage/🔮️oracle/` and the legacy bun test. References repointed: repo package.json export, `🧰️direct-tool-spawn` ledger, F3's registry test import. The "coverage" battle suite was removed from `🛤️task-routes`.
- Remaining breach: none known; unverified.


## Static review (round 2)

Rust subject APIs (discover_with_catalog, entries, entry_json, launch_plan_json, resolve, Request::with_parameters, graph_unpublished, problems, check) and all eight handler ids match feature and TS oracle; Context<'_> matches the host. The oracle resolver lives at 🎛️dashboard/🔮️oracles/🗺️registry-resolver and is exported as @semio-tech/repo/modules/dashboard/testing/coverage/oracle in the repo package.json; its relative imports resolve. Not compiled.

# dispatch
- Oracle `dashboard-toml-dispatch`. 12 scenarios with ids (3 new: installed journeys/load entries, static feature proofs, terminal silence). TS-only: the routes are TS task routes with no Rust equivalent, so the real route code runs inside the TS oracle handlers and no Rust subject exists.
- Legacy: `📜️source-proofs/` merged in (fixture → `🧫️fixtures/📜️source-proofs`, schema → `🧬️schema/📜️source-proofs`). Dropped the side-effect import of library runtime-selection tests (other owner).
- Open item: the Outline Examples table still needs an `id` column check/rename (unconfirmed).
- Verification: NOT verified. `repo tools exec bun -- contract-probe.ts <case>` never ran: the host was capacity-gated ("not enough free memory", 44 requests ahead; the registry probe was killed after 244 s at exit 143, the earlier command-tree-projection probe stayed queued). No Rust compile, typecheck or test-parity run happened for any code written in this group.


## Static review (round 2)

Handlers exist for all eleven scenario ids; the Outline base id resolves via the outline fallback and the id column is present. Mismatch errors now carry name AssertionError (local failure helper replaces every throw new Error), so the host reports failed, not errored. Imports (@iarna/toml, bun:sqlite, ajv, typescript, relative schema/fixture/task-routes paths) resolve. Doubt: the owner ships no TS package and the case has no Rust subject, so only the oracle role runs; the feature is oracle-only in practice.

# 🧊️ execution
Verification: not run to completion. The host reports "not enough free memory… waiting", so no probe, Rust compile, typecheck or `test-parity` result exists for this case yet. Every claim below is by construction only.

- Moved to the library owner (the code under test is the TypeScript bootstrap library; the dashboard owner ships only Rust): `📚️library/⚡️caching/🧪️tests/🧊️dashboard-execution/` with fixtures under `⚡️caching/🧪️tests/🧫️fixtures/🧊️dashboard-execution/`.
- Oracle: `dashboard-ajv-sqlite-execution` (Ajv + in-memory SQLite + SHA-256 + iarna TOML), capability `dashboard-execution`, registered in the dashboard manifest (global registry).
- Adapter: single `🟦️.ts`; 21 scenarios, subject handlers drive the library on frozen fixture trees below the work directory and a private repository copy; oracle handlers restate projections via Ajv/SQL/SHA-256.
- Deleted: legacy `🧊️execution/` (feature, ts, 🚀️launch, 🛠️bootstrap, 🧾️compiled, ❄️cold-start) and the old fixtures dir. References repointed: `📋️project.json` runtimeSourceEntries, source-roster fixture, store callers, authority imports; stale per-file counts removed from two fixtures.
- Reductions: the real cold launch (live build, Nx SDK, tools store) is now a hermetic decision-table check; the live cold-launch acceptance is no longer exercised.
- Breaches: task-routes `test cold-start|source-freshness|execution` now throw a message pointing at the parity runner (targets `test-source-freshness`/`test-cold-start` remain declared). Subject handlers use bun's `expect`, unverified outside bun.


## Static review

Moved to the caching owner (case 🧊️dashboard-execution). Fixed the validator import path and the fixture URL (../🧫️fixtures), relocated oracle dashboard-ajv-sqlite-execution (ajv 8.20.0, ordered-json-v1) to the caching owner manifest, and repointed the dashboard README. Residual risk: subject handlers use bun expect, so failures are not named AssertionError; nothing was compiled or run.


## Static review (round 2)

Round 2: bun expect wrapped in a proxy so mismatches carry the name AssertionError.

# 🧩️ groups
- Oracle `dashboard-node-process-groups`: independent Node `child_process`/`net` orchestrator over the shared `child.mjs`, readiness by TCP connect. Adapters `🟦️.ts`, `🦀️.rs` (daemon harness, `control::run/tasks/act`, `SpawnGroup::from_launch`).
- Scenarios (6, titles unchanged): services-first, reuse-running-service, members-in-order, stop-together, member-fails-to-become-ready, cancel-starting-launch. Hermetic reduction: a daemon on a thread of the host, no real daemon process.
- Verified: NOT yet (capacity queue). Risk: the subject uses guessed fields (`started_ms`, `group`, `pid`, `Started::ready_url`, `RunError` variants) that compile checks will confirm.

## Static review

Checked against `control`, `SpawnGroup::from_launch` and the `late` child mode (its printed address with a closed port stays unready because the daemon probes HTTP). Remaining risk: `reuse-running-service` and the reuse part of the control case rely on the daemon matching a service by command identity, not by the `.rN` session id that differs per group; verified only by reading the group start path, not run.

# ✉️ipc

- Oracle: dashboard-ajv-daemon-protocol (Ajv 8.20.0 draft-07 + Node Buffer)
- Scenarios: 6 (titles unchanged: valid-vectors-survive, invalid-vectors-refused, vectors-cover-schema, frames-carry-same-bytes, refusals-are-loud, skew-is-described)
- Adapters: 🟦️.ts oracle, 🦀️.rs subject; fixtures shared://✉️ipc/handshake.json, skew.json; shared Rust harness 🌀️daemon/🧪️tests/🧰️harness/🦀️.rs, Node child fixture
- Deleted legacy: none (feature-only before)
- Registry: fragments f2/oracles-1.json, oracles-2.json merged via merge-oracles.py

## Verification
STATUS-PLACEHOLDER

## Static review

Fixed by reading: the `refusals-are-loud` subject sent `Spawn` with a `SessionCommand` of zero columns and rows, which `validate()` refuses as `invalid` before the daemon checks the greeting, so `missingGreeting.code` could never be `hello_required`; it now sends 100x30. The "other build is served" check also read the first greeting's replies only after a `Hello` that has no reply, so it always waited out the read and came back false; it now keeps the opening `Attached`, sends a `Ping` after the `Hello` and requires the `Pong`. Remaining risk: the `foreignProtocol.disconnected` flag depends on the daemon closing the socket within the second read of `Raw::controls` (about 12 s); not provable by reading.

# 📜️ journal
Verification: not run to completion. The host reports "not enough free memory… waiting", so no probe, Rust compile, typecheck or `test-parity` result exists for this case yet. Every claim below is by construction only.

- Oracle: `dashboard-python-json-sqlite-journal` (CPython json + sqlite3, python adapter), capability `dashboard-journal`.
- Adapters: `🦀️.rs` (subject on the wire crate's `journal`, `ipc`), `🐍️.py` (oracle).
- Scenarios (all fundamental, differential): projection with torn line and compaction, bounded retention (128), interruption of sessions alive without a daemon.
- Fixture: `🧫️fixtures/📜️journal/🔣️.json`. Registry: oracle plus `subjectHostPackages` row for the wire crate.
- Deleted: legacy .test/.ts/.json assets of the case.
- Remaining breach: none known; unverified.


## Static review (round 2)

Rust subject (wire crate: journal::Journal::open/append/offline/interrupt/RETAINED_SESSIONS, ipc::event_log_path, SessionInfo/SessionCommand fields, SessionStatus::live) matches the crate source; the Python oracle uses semio_repo_test Adapter/Outcome as the host defines them and mirrors the retention order and compaction constants (128/4/64). Doubt: ties in ended_ms are broken by id in Python and by start order in Rust; the vectors have distinct ended times. Not run.

# ⌨️ keymap
- Oracle `dashboard-ajv-keymap`: Ajv 8.20.0 on the shipped keymap and schema plus independent parse/label/clash/build/resolve, Node readline for terminal bytes. Adapters `🟦️.ts`, `🦀️.rs`.
- Scenarios (5, titles and order unchanged for `assert_proved`): key-spellings, keymap-is-data, customizations-fold, every-action-reachable, terminal-bytes.
- Deleted: none needed (case held only the feature).
- Verified: NOT yet (capacity queue). Typecheck and parity run not completed.
- Note: new oracle ids need appending to the baseline `oracleIds` in `🔒️dependencies.json` (not edited).


Static review (R2): no compile was possible. Keymap oracle row construction was typed explicitly (tuple typing for Object.fromEntries). Residual risk: the ctrl+space probe and the `armable` regex rely on the TS reader matching the Rust KeySpec for the shared vectors only.

# 🌐️ labels
- Oracle `dashboard-python-catalogue`: CPython 3.13 stdlib (`string.Formatter`, `unicodedata`, `re`, `json`) reading the `dashboard_labels!` macro rows straight from the Rust source. Adapters `🐍️.py`, `🦀️.rs`.
- Scenarios (6, titles unchanged): labels-complete, actions-have-text, catalogue-follows-language, no-hard-coded-text, command-line-follows-preference, caption-keeps-state.
- Verified: NOT yet (capacity queue).


Static review (R2): not compiled. Residual risk: the oracle reads the label macro rows from Rust source with a regex, so a catalogue row that spans lines or carries a literal brace would diverge from the compiled catalogue.

# 📋️ panes
- Decision `dashboard-panes-view` (no oracle; rationale and substitutes registered): all 8 scenarios are `@mode-conformance`, and the subject drives the real dashboard (testkit feature) and throws on mismatch. Adapter `🦀️.rs` only.
- Scenarios: tasks-list-keeps-selection, usage-text-follows-keymap, hints-fit-eighty-columns, confirmation-by-mouse, repaint-is-incremental, right-button-menu, discovery-does-not-block, preferences-preselect-parameters.
- Removed from the feature (no handler built; unit tests remain the only coverage): keyboard help lists bindings, text-editor cursor, shared caret editing, one-click start action, glyph width policy, pending action before footer status, restore before first snapshot. This is a real coverage reduction to port later.
- Verified: NOT yet (capacity queue; the testkit API use is ported from the unit harness but uncompiled).


Static review (R2): the subject calls the trait methods handle, frame and footer_hints of the dashboard, so the `Controls` trait is now imported from `testing`. Residual risk: no oracle by decision; the discovery scenario walks a real temporary workspace and may be slow on a loaded machine.

# ⚙️ preferences
- Oracle `dashboard-ajv-preferences`: Ajv 8.20.0 with the preference schema plus independent journal (revisions, 1 MiB compaction), flag application, chooser state machine and language resolver from the language protocol JSON. Adapters `🟦️.ts`, `🦀️.rs` (scripted `TerminalBackend` drives the language chooser).
- Scenarios (5): starting-without-preferences, layered-preferences, customization-survives-reopening, prefix-and-bindings-by-events, language-chain.
- Four scenarios moved: "language follows the preference everywhere" (covered by labels), "discovery does not block interaction" and "preferences pre-select" (now in panes); "keyboard and mouse use the same command selection" is NOT carried by a feature scenario (needs the launcher unit harness; stays covered by `journeys_match_the_shared_vectors`). The `assert_proved` table and extra `include_str!` entries in the unit test were trimmed accordingly.
- Verified: NOT yet (capacity queue).


Static review (R2): the adapter imported the AppearanceName from the crate alias `ui_styling`; the host links the package `semio-ui-styling`, so the import is now `semio_ui_styling`. Residual risk: the language-choice scripted terminal depends on `TerminalBackend` keeping its current nine methods.

# registry
- Oracle `dashboard-ajv-registry` (Ajv 8.20.0, independent resolver `🔮️oracles/🗺️registry-resolver`, Bun XXH3, bun:sqlite for project-aliases and catalogue-publication models). 13 scenarios (11 legacy + project-aliases + catalogue-publication); Rust subject adapter drives inventory/registry in process on the fixture workspace; legacy CASES moved to `🧫️fixtures/🎮️registry/🎯️launches.json`; stray fixtures-dir `🥒️.feature`, legacy TS test body and `test_inventory.py` removed; stray unindented scenario fixed.
- Gaps: CLI-only behaviour (exit status 2, silent stdout, `--param`/`--env` parse messages) has no in-process seam, so the Rust verbs handler checks the usage texts and dispatch only; the TS oracle verbs/ports/refusals handlers model the vector, not a full independent re-derivation. No Python adapter was written (SQLite runs in the TS oracle). Aliases/publication have no Rust subject handler.
- Verification: NOT verified. `repo tools exec bun -- contract-probe.ts <case>` never ran: the host was capacity-gated ("not enough free memory", 44 requests ahead; the registry probe was killed after 244 s at exit 143, the earlier command-tree-projection probe stayed queued). No Rust compile, typecheck or test-parity run happened for any code written in this group.


## Static review

Static review: all shared:// URIs resolve; TS relative imports exist; inventory/registry/launcher crate APIs verified (discover_with_catalog, entries, parameters, check, entry_json, launch_plan_json, graph_file, usage consts, Locale). Doubt: the usage constants and run_selected come from the dashboard sut crate, which needs a matching subjectHostPackages row if not already the owner crate. Not compiled.


## Static review (round 2)

Round 2: mismatches named AssertionError; verbs oracle now derives refusal codes and usage checks from the usage table fixture and the usage reference source instead of constants. The two scenarios without Rust subjects (project aliases, catalogue publication) are marked in the feature as judged by the independent SQLite model only; their Rust counterparts are inventory unit tests on the same vectors (the fold and the job have no public seam). Remaining modelled-not-derived oracle values: listing hub/printer ready addresses and shell parameters, launch stop/group. All crates used by registry/repo-domain/coverage/journal/source-discovery have subjectHostPackages rows.

# 📼️ replay
Verification: not run to completion. The host reports "not enough free memory… waiting", so no probe, Rust compile, typecheck or `test-parity` result exists for this case yet. Every claim below is by construction only.

- Oracle: none. `@no-oracle-repo-dashboard-replay` (decision registered): pyte is not in the locked Python environment, so a differential half is impossible; expected preambles/separators are committed vectors derived from the xterm control sequence reference and the subject throws on mismatch. Substitutes: specification-vectors, metamorphic-laws.
- Adapter: `🦀️.rs` (subject on the wire crate `replay` plus the daemon harness via `#[path]`). 14 scenarios (conformance, one property; six are `long`).
- Fixtures: `🧫️fixtures/📼️replay/{🔣️.json,burst.mjs}`.
- Remaining breach: no differential oracle. Root cause: no terminal-emulator library installed. Follow-up: add pyte to the locked Python environment.


Static review (R2): not run. Residual risk: the daemon scenarios need node on PATH and real child processes; the alternate-screen check is asserted on unix only; the stalled-view scenario can take up to two minutes.

# repo-domain
- Decision `repo-dashboard-repo-domain` (no-oracle; substitutes specification-vectors, metamorphic-laws; fragments f3/decisions-repo-domain.json). Scenarios: repo-actions-run-in-process-against-the-domain-crates (conformance), every-action-has-a-distinct-key-the-registry-grammar-accepts (property).
- Rust handlers over `RepoAction` (`execute`, `action_key`) and `CommandId::parse`. subjectHostPackages added: inventory, registry, repo-domain, launcher, preferences, semio-ui-tui-widgets.
- Verification: NOT verified. `repo tools exec bun -- contract-probe.ts <case>` never ran: the host was capacity-gated ("not enough free memory", 44 requests ahead; the registry probe was killed after 244 s at exit 143, the earlier command-tree-projection probe stayed queued). No Rust compile, typecheck or test-parity run happened for any code written in this group.


## Static review

Static review: RepoAction variants, execute, action_key and CommandId::parse exist as used; the registry crate must be listed in subjectHostPackages. No oracle by design; assertions are committed expectations. Not compiled.

# 📡️sessions

- Oracle: no oracle: decision dashboard-sessions-vectors (specification vectors, conformance)
- Scenarios: 2: reconnect-backoff, daemon-errors-in-language (5 dropped: need the whole terminal Dashboard; still proved by terminal unit tests)
- Adapters: 🦀️.rs subject only; fixtures shared://📡️sessions/backoff.json, errors.json; shared Rust harness 🌀️daemon/🧪️tests/🧰️harness/🦀️.rs, Node child fixture
- Deleted legacy: none
- Registry: fragments f2/oracles-1.json, oracles-2.json merged via merge-oracles.py

## Verification
STATUS-PLACEHOLDER

## Static review

Checked: `Link::{next_attempt,backoff}` are `testkit`-gated and the oracle row for `semio-framework-repo-dashboard-terminal-core` enables `testkit`; `labels(locale).error`, `ErrorCode::ALL` and the committed notices equal the catalogue strings; the `no-oracle` decision exists. No open risk found.

# source-discovery
- Oracle `dashboard-ajv-source-discovery` (Ajv 8.20.0 + TypeScript parser + fast-glob + lodash). Five scenarios (search, boundaries, shared index/cancellation, choosing a source, open form adopting the registry), each with Rust subject (inventory/registry/launcher driven in process) and TS oracle handler; legacy bun:test file replaced.
- Reduced projections / documented gaps: Windows reparse-attribute table has no public seam; suggested flags, focus, entry, released are not projected in the launcher scenarios.
- Verification: NOT verified. `repo tools exec bun -- contract-probe.ts <case>` never ran: the host was capacity-gated ("not enough free memory", 44 requests ahead; the registry probe was killed after 244 s at exit 143, the earlier command-tree-projection probe stayed queued). No Rust compile, typecheck or test-parity run happened for any code written in this group.


## Static review

Static review: Suggestions/Suggestion fields, suggestions, release/cancel/refresh_suggestions, LauncherState and stage exist; launcher and preferences packages are in subjectHostPackages. Not compiled or run; the Windows reparse-point table remains covered only by crate unit tests.

# 🧠️supervisor

- Oracle: dashboard-node-child-process
- Scenarios: 8 (titles unchanged): task-exit-and-replay, restart-same-log, title-and-screen, environment-of-the-asking-view, stop-escalates (unix), input-in-full, selected-deadline, signaled-receipt (unix)
- Adapters: 🟦️.ts oracle (+ 🌀️daemon/🧪️tests/🧰️harness/🟦️.ts), 🦀️.rs subject; shared Rust harness 🌀️daemon/🧪️tests/🧰️harness/🦀️.rs, Node child fixture
- Deleted legacy: none
- Registry: fragments f2/oracles-1.json, oracles-2.json merged via merge-oracles.py

## Verification
STATUS-PLACEHOLDER

## Static review

All daemon APIs used (`control::logs_offline`, `supervisor::selected_process_budget_ms`, `process_budget_expired`, `ClientMsg::{StopRun,Kill,Stop,Restart}`, `ErrorCode::as_str`) match their definitions. Remaining risks: the `environment-of-the-asking-view` subject calls `std::env::set_var`, which is safe only on edition 2021 (the generated host writes 2021); `signaled-receipt` expects exit 3 from `process.exit(259)`, which is true on unix only and is platform-tagged accordingly.
