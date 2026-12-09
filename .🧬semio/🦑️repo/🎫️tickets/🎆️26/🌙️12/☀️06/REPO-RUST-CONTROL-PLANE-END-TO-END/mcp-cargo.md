# MCP `cargo` tool always failed

## Root cause
The Rust MCP server (`🔌️mcp/🔨️build-runner/🦀️.rs`) spawned every build tool child from `std::env::current_exe()`: the generation frontend the long-lived `repo mcp` process started from (here `~/.local/share/semio/repo/g/8162...`, installed Dec 5). A shell call runs the stable installed entry `~/.local/bin/repo`, which dispatches to the currently active generation (`d3471...`). The pinned, older generation did not serve `cargo` natively; its call fell through to the TS door, which spent the capacity grant and a source snapshot and then refused with `command.cargo-native-only` (`Cargo runs only through the native repo binary`). The same pinning applied to every operation with native handlers.

Reproduced: the `8162` generation run directly with the MCP argv/env goes to `[implementation] Promoting ...` (TS door); `~/.local/bin/repo` and `d3471` print the native `Run ... kept on this machine` line.

## Fix
- Catalogue owner: an operation is native-owned when its `nativeHandlers` is non-empty (`⚙️operations/🔣️catalog.json`). `Operation::native_owned` reads it; `BuildTool.native` carries it (also for derived fleet tools).
- `build_runner::executable` picks the installed native entry for native-owned tools, the server's own executable otherwise (stage, graph, show, inputs). The agent session open (`session open`, native-owned) also uses the native entry. No capacity or snapshot work happens in the MCP before the hand-off.
- `installation::installed_entry()` publishes the stable entry path; `serve_native_mcp` passes it through `serve_workspace`/`serve_client_workspace`/`workspace_server` (new `native` parameter). Without an installed entry the server's own executable is used.
- Not changed: the legacy Go server (`💻️client/🔌️mcp/*.go`) still spawns its own executable; it is not the server `repo mcp` runs.

## Files
- `🔌️mcp/🏗️build-surface/📜️policy/🦀️.rs`, `🏗️build-surface/🦀️.rs`, `🏗️build-surface/🚢️fleet/🦀️.rs`
- `🔌️mcp/🔨️build-runner/🦀️.rs`, `🔌️mcp/🚀️entrypoint/🦀️.rs`
- `💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`, `.../🧬️generation/🦀️.rs`
- `⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp/🦀️.rs`
- Test: `🔌️mcp/🧪️tests/🏗️build-surface/🦀️.rs` (`every_native_owned_operation_is_dispatched_through_the_installed_native_entry`), vectors `🔌️mcp/🧪️tests/🧫️fixtures/build-native-owner.json`.

## Activation
A running MCP server keeps its old binary; restart it (and reinstall) to pick the fix up.

## Follow-up 1: `🏗️build-surface` suite contract
- The suite was a vitest file plus plain Rust tests, not a case in the test-platform sense, so the contract phase reported four breaches.
- Rust adapter: `🧪️tests/🏗️build-surface/🦀️.rs` is now a real adapter (`pub fn adapter()`); the former in-crate wire tests moved to `mod build_surface` in `🧪️tests/🔬️unit/🦀️.rs` (they need crate-private items such as `build_runner::executable`), and the `build_surface_tests` module was dropped from the crate root.
- TS adapter: `🟦️.ts` keeps the independent catalogue/policy derivation and the Ajv 2020 validation as `defineTestAdapter` oracle scenarios.
- Oracle capability: the registry keys oracle trust per owner (a reuse of print's `ajv` would edit another owner's survey), so the MCP owner registers `ajv-repo-mcp` with capability `mcp-build-surface` in `🔮️oracles/🔣️.json`; the feature tag is `@oracle-ajv-repo-mcp`.
- Fixture: the feature named `shared://📚️library/🏗️build/⚙️operations/🔣️catalog.json`, which is not under the owner's `🧪️tests/🧫️fixtures`. The catalogue is the production file, read by both implementations directly; the feature text no longer names it as a fixture URI.
- `BuildTool::plan_text` (JSON text in, invocation out) lets an adapter drive planning without a JSON library in the generated host.
- New scenarios: `native-owner` and `lease-priority`.

## Follow-up 2: is the Go MCP server under `💻️client/🔌️mcp/` still used?
Not deleted: it is still depended on.
- Go module `github.com/usalu/semio/repo/mcp` (`💻️client/🔌️mcp/go.mod`) is a `go.work` member.
- Go adapters import it: `🔌️mcp/🧪️tests/📞️tool-call-roundtrip/🐹️.go` and `🔌️mcp/🧪️tests/🔗️event-log-chain/🐹️.go` (the Go subject of those parity cases); `🔌️mcp/README.md` documents the module.
- `⌨️cli/📦️packages/🐹️go/📜️script.ts` builds the Go backend from `💻️client/🔌️mcp` (`runCanonicalGoBuild`) and the native entry hands over to the installed `repo-build` backend (`⌨️cli/🚪️entrypoint/🦀️.rs`, `backend()`); `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts` names the `:go:release` owner.
- `📚️library/🔣️taxonomy.json` (go.mod path pattern), `⌨️cli/README.md`, the `go-layout` and `go-plan` discovery tests and the `test-install` target reference its paths.
- The directory also holds the live `repo-mcp` project (`install`, `build`, `test-install`, installation generation crate), which must stay.
Retiring it needs the `repo-build` backend handoff removed first, then the two Go adapters, `go.work`, taxonomy rows and those tests together.

## Follow-up 3: snapshot-root Cargo path gate (partial)

Root cause: `repo cargo` resolved its source root from the live workspace (`SEMIO_WORKSPACE_ROOT`), while the test-file host manifest and its path dependencies live under the snapshot root (`~/.lv/o/<id>/s/repo-N`). The generated-sources closure check (`closureEscapes`, "A Cargo path dependency leaves the repository") therefore saw snapshot paths outside the live base. Observed via a wrapper: cwd = snapshot, `SEMIO_SOURCE_SNAPSHOT_RECEIPT` set, `SEMIO_WORKSPACE_ROOT` = live.

Fix (source done, tests green, NOT yet live): `snapshot_root` in `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` derives the repository root from the snapshot identity (receipt: version 1, mode root, liveRoot equals the live root, named after and beside its snapshot, launch cwd inside the snapshot). `source_of` uses it before the overlay rule.
Tests first: `🧪️tests/snapshot-identity.json` + `a_snapshot_receipt_selects_the_snapshot_root_only_when_it_is_genuine` (6 vectors, passes); `a_snapshot_rooted_closure_admits_dependencies_inside_the_snapshot_and_refuses_those_that_escape_it` in generated-sources (25/25 pass).

Blocker: the installed generation behind `~/.local/bin/repo` predates the fix, so `repo test-file` Rust subjects still refuse. A new generation must be installed (forbidden for me: `repo run repo-mcp:install`).

Also fixed: `📡️events/🧪️tests/📇️event-kind-catalog/🟦️.ts` used Ajv2020 for a draft-07 schema; now `Ajv`. Rerun: TS oracle and Go subject pass (4/4 executed, parity 2/2); only the Rust subject is blocked by the stale generation.

Not done: Go MCP retirement (repo-build handoff port, Go adapters, go.work, taxonomy rows, `:go:release`, `test-install`). Dependents are listed in Follow-up 2.

## Follow-up 3 (c): Go MCP retirement, done in source

- Both Rust adapters (`📞️tool-call-roundtrip`, `🔗️event-log-chain`) already existed; the four `🐹️.go` adapters under `🔌️mcp/🧪️tests/` (plus handshake and capability-listing) are removed.
- `repo-build` handoff: `⌨️cli/🚪️entrypoint/🦀️.rs` no longer looks for the Go `repo-build` binary (`backend()` removed); build/script/workspace fall back only to the retained launcher.
- Removed from `💻️client/🔌️mcp/`: all Go packages, `go.mod`, stale `mcp` binary, `dist`, 14 Go-only test dirs. Kept: the live `repo-mcp` project (installation, release, ui-inputs, fixtures, schema).
- `go.work` member removed; taxonomy row `repo-mcp-go-module` removed (also in the transaction-taxonomy snapshot fixture).
- `:go:release` / `:go:<mode>` owners renamed `:native:…` (script, release, installation test).
- `repo-mcp:test` target (Go tests) and the `goToolchain` input removed; `test-install` no longer lists the go-layout/go-plan tests (source-roster fixture updated).
- Dependents of the Go build also removed: `repo-cli` Go package `build` target/script, `nativeRepoGoArtifactPathV1`, the repo-owner row and MCP spawn in the executable-owners test, the MCP ticket-resource test in go-layout.
- Not removed: the installer's optional backend staging (`backendName`, `backend_digest`), which is tied to the installed layout, its schemas and tests.
- Verified: `repo cargo check -p semio-framework-repo-mcp -p semio-framework-repo-cli --all-targets` exit 0; MCP crate tests 42 passed. TS tests and test-file reruns pending the new generation.

## Follow-up 4: installer backend staging removed

Schema first: `📥️installation/🧬️schema/🧬️generation.json` (`Pair` and `ReleasePair` lose `backend`) and `🧬️schema/🔣️.json` (`backendName`, `Receipt.backendDigest` removed). Then Rust (`🧬️generation/🦀️.rs`, `🚪️dispatch/🦀️.rs`: `filename()` is the frontend only, `InstallSource.backend_digest`, `Generation.backend`, `Progress::Backend`, the sibling-backend checks gone; the generation id is now `sha256(domain\0platform\0frontend)`), TS (`✅️verification/🟨️.mjs`, `📚️library/🧪️testing/📦️installed-frontend/🟦️.ts`, `🧪️tests/🟦️.ts`) and tests (`🧪️tests/🦀️.rs`, `🧪️tests/🔣️.json`: identities recomputed, backend interruption phase dropped, `Source::new` takes no backend).
Verified: `repo cargo test -p semio-framework-repo-installation` 25 passed; `check -p semio-framework-repo-cli --all-targets` exit 0. TS installation tests pending the new generation.
Caveat: receipts written by the previous format (`pair.json` with a `backend` key, old generation ids) are refused by the new reader; an already-installed old generation must be reinstalled from scratch (remove `~/.local/share/semio/repo/{g,current.json,dispatch*.json}` first if the install refuses).

## Follow-up 5: self-healing publish and reruns on generation 841f37a5

- Self-heal (no migration, nothing read or converted): `Store::discard_unreadable` (generation/🦀️.rs) removes every digest-named generation directory the current schema cannot read and a malformed or dangling `current.json`; `mend` (dispatch/🦀️.rs) drops malformed or dangling `nativeDispatch.json`, `dispatch-pending.json` and `dispatch.json` and keeps their digest only to decide whether the installed executable was ours. Called under the installer lock by `publish` and `install_generation`. Tests: `an_install_discards_old_format_generations_and_the_records_naming_them` (old `pair.json` with `backend`, stray garbage generation, dangling `dispatch.json`; afterwards only the new generation exists) and `an_unreadable_activation_or_generation_is_discarded_and_published_over` (replaces the old "foreign is never replaced" test). `repo cargo test -p semio-framework-repo-installation`: 26 passed.
- `test-file` on 841f37a5 (path gate fixed): `📇️event-kind-catalog` green, parity 6/6. `🏗️build-surface` green, parity 7/7 after: oracle honours `allowEmpty` argv words and the "no switch in a pattern-less operand" rule (`🟦️.ts`), and the golden fixture repaired (a duplicate-key corruption in `test-no-files`, already in HEAD, made Rust and TS read different vectors).
- Installation TS tests (`test-file` on installation, release, ui-inputs): 17 pass, 1 fail: `recovery publishes only the verified Rust command` fails with `relative is not defined` because the working-tree `💻️client/🔌️mcp/🟦️.ts` (another agent's uncommitted change, `relative(repoRoot, manifest)`) uses a name the test's evaluation harness does not provide. Not caused by the backend removal. `repo run repo-mcp:test-install` itself could not run: native image attach timeout (`fixed.dmg`) on this host.

## Follow-up 6: fixture provenance and the publication test

- `test-no-files` (`🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json`): `git log -p`/`git show` over every revision of the fixture show the entry was never intact. It entered history in revision 765 (a849835cc0c) already merged into `claim-add-files` (duplicate `id`/`tool` keys, no arguments). The restored entry is therefore derived, not recovered: the `test` tool is the `test-file` operation whose positional `files` argv is required (policy `🖼️assets/🏗️build-surface.json`, catalogue `test-file`), so `{}` is invalid (`valid: false`), like its sibling `test-file-no-files`. Rust and TS agree on it (parity 7/7).
- `recovery publishes only the verified Rust command` (`📥️installation/🧪️tests/🟦️.ts`): the evaluation ports now come from the module's own import list (`importPorts`): `node:path` names from the platform path API, mocked names from the case, any other import throws "Unmocked import" when used; dynamic imports are routed through one `loadModule` by path suffix, with new mocks for the source-closure, built-artifacts and fleet-fetch modules the build now loads. Installation, release and ui-inputs test files: 9 + 7 + 2 = 18 pass, 0 fail.
