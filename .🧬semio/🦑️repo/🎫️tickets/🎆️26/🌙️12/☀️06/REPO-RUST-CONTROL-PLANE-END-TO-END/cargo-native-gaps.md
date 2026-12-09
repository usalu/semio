# Native `repo cargo`: status and gaps

Crate: `semio-framework-repo-cargo-native` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native`). Source size 154,794 of 262,144 bytes. The big admission and unit-cache schemas are no longer embedded; `🧬️schema/🔣️.json` carries the `Admission` and `UnitCache` policy subsets, and `the_embedded_policy_subsets_equal_the_full_schemas` proves they equal the full schemas. Test fixtures are read from disk.

## Verified (this session)

- `cargo test -j2 -p semio-framework-repo-cargo-native`: 17 passed. TS vectors for lanes, pool, broker laws and availability corpus; `jobserver` crate round trip; unix socket broker (admit, queue, done, history, `beyond-host` refusal); `df` volume oracle; `sysctl` host memory.
- `repo` builds (`semio-framework-repo-cli --bin repo`), no Bun.
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-io-ordered-json`: exit 0, jobserver and broker budget line printed, phase ledger rows written (store, capacity, child), unit history appended.
- `--fresh-lane` cold build with memory holds enabled: exit 0 on the third attempt, no deadlock, new lane created and removed.
- Earlier: SIGINT exits 130 and kills the cargo/rustc tree, with cleanup.

## Flaky, not caused by this work

Roughly two in three runs end `Custody(Kind(InvalidData))` or a capacity refusal (`own capacity decision`, host load about 14) from the capacity gate before cargo starts. It also happens with pool and broker off.

## Done in this round

- Broker: component-final and sibling forecasts, available-memory holds, warden state, `beyond-host` and `parent-memory` refusals, stall rescue.
- Lanes: real disk-size measurement (`statvfs`, `GetDiskFreeSpaceExW` FFI), lane size record, owner, flavour, capacity.
- Windows: named-pipe broker transport behind the same `serve` interface, named-semaphore jobserver, `tool_admission` enabled on windows. Compile-checked for `x86_64-pc-windows-gnu` for this crate only; not run, and the whole repo-cli cannot be cross-checked (libsqlite3-sys needs a C cross compiler).

## Open gaps (not done)

1. Growth and fleet holds: need the capacity growth server and fleet transport.
2. Image shards and recovery.
3. Seeded lanes, retention receipts, generated sources, lock ensure.
4. Unit-ceiling carving (`heavy`; `budget_bytes` is `None`).
5. `stage cargo` still uses the TS launcher. Its consumers (capture, inventory, observation, session, graph, tests) are live, so the TS cargo command cannot be removed yet. Package `script.ts` files use the `🧪️testing/🦀️cargo` runners, not the launcher; migrating them is a separate large change.
6. Windows end-to-end run (named pipe, semaphore, `GetDiskFreeSpaceExW`) on a real Windows host.
7. The capacity-gate flakiness above.

## Changed files

- `🛤️native/🧬️schema/🔣️.json`, `🦀️.rs`, `⏱️ledger/🦀️.rs`, `🎰️jobserver/🦀️.rs`, `🛤️lanes/🦀️.rs`, `🛰️broker/🦀️.rs`, `🧪️tests/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` (new crate)
- root `Cargo.toml`; `⌨️cli/📦️packages/🦀️rust/Cargo.toml`; `⌨️cli/🧭️repo-cli/🦀️.rs`; `⌨️cli/🚪️entrypoint/🦀️.rs`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs` (`pub fn main`)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs` (`Session` hook)
- `<library>/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`, `<library>/🏗️build/⌨️command/🦀️cargo/🦀️.rs`, `<library>/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`
- ticket: `build-until-green.sh`, this file

## Second round (coordinator follow-up)

### Closed

- Unit-ceiling carving: `unit_ceiling::carved(crate, target)` and `unit_ceiling::budget_bytes(key)` added to the shared module (`🎟️admission/🏔️ceiling/🦀️.rs`, reached through crate `semio-framework-capacity-run-request`). The broker now marks carved units `heavy` (never two at once), passes the class budget as the cold ceiling, and lifts a strict native link without history to at least its budget, as the TS does. Test: `the_unit_ceiling_budgets_and_carvings_equal_the_policy` (18 tests pass; `semio-framework-capacity-run-request` 12 tests pass).
- Windows cross-check: `libsqlite3-sys` (rusqlite `bundled` in repo-cli) compiles `sqlite3.c` in its build script and needs the target C headers (`stdio.h` missing with plain clang; no mingw-w64 or zig installed). There is no feature gate in repo-cli that avoids it. Workaround: `cargo check --target x86_64-pc-windows-gnu -p semio-framework-repo-command-build` (the crate with the Windows session code) passes, as does this crate. A full repo-cli check needs `brew install mingw-w64` or zig as `CC`.

### Not done, with the reason

- Growth holds: the TS port (`createGrantGrowthPortV1` in the host-capacity `🟦️.ts`) is built on the TS capacity-gate client (`withHostCapacityV1`, `requestHostRebuildCapacityV1`, the queue directory). Rust has the decision (`decide_growth`) but no client that files a supplementary reservation in the gate's fair queue. That client is a subsystem of the capacity gate and another agent is changing the gate now.
- Fleet holds: only meaningful together with growth (they choose between queueing for a larger machine and refusing); the fleet memory mirror reader is small but has no consumer without the growth acquire.
- Image shards and recovery, seeded lanes, retention receipts, generated sources, lock ensure: each is wired into the 62 KB TS launcher (`🚪️launcher/🟦️.ts`: compilation-graph capture, receipts, `withSeededLaneV1`, `prepareGeneratedSourcesV1`, `ensureRepositoryCargoLockV1`) and its capture/consume path. They port only together with the launcher's graph capture.
- `stage cargo` routing and deleting the TS launcher: the importers (capture, inventory, observation, session, graph, tests) consume the launcher's capture and receipt contract, which the native verb does not produce yet.
- Package runners: 96 `📜️script.ts` call `runAdmittedCargoTestsV1` with the test policy (level budget, extra args). `repo cargo` has no test-level policy yet; migrating by hand now would drop that behaviour.

### Changed files (second round)

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🦀️.rs`
- `🛤️native/🛰️broker/🦀️.rs`, `🛤️native/🧪️tests/🦀️.rs`, `🛤️native/📦️packages/🦀️rust/Cargo.toml`
- this file

## Growth and fleet holds (Growth agent)

### Closed

- Supplementary-reservation client: new crate `semio-framework-capacity-growth-client` (`🎫️gate/🌱️growth-client`). It reuses the existing Rust growth worker (`repo --hold-capacity-growth-v1 <id> <extra> <floor> [<session> <weight>]`, which owns the gate queue, rows and writer), validates its `GrowthReady`/`GrowthStop` frames against the ledger schema, files an operation `cargo-growth` request (batch, fixedMegabytes = the extra, label `unit-growth` or the parent-grant label), waits up to `waitMilliseconds` with progress lines, supports cancellation (stdin closed, worker waited for, killed after `commandTimeoutMilliseconds`), attests the grant row of the ledger and hands back a `Held` (`release`, `take_revoked`, non-blocking `Drop`). 8 tests.
- Broker side: new crate `semio-framework-repo-cargo-growth` (`🛤️native/🌱️growth`): `decide` and `holdable_megabytes` (`decideGrantGrowthV1`, `hostHoldableMegabytesV1`), `Policy`, the bilingual `[admission] en / de` lines, `grow_parent` (8 rounds, progress and `waiting` heartbeat to the client, guard `wait + grace`, late grants released, revoked watcher), `Account` (mutable allowance, waits listed for `repo capacity status`) and `Stage::settle` (overhead growth, serial rule, final refusal reasons `parent-memory`, `beyond-host`, `no-host-fits`). The broker `serve` now follows the TS flow; `Config.growth: Option<Growth>` takes a `Port` trait object so tests inject a fake. `Broker::growth_waits()` lists units that wait.
- Fleet holds: `Native` (port) reads `<SEMIO_FLEET_STORE_ROOT>/v1/origins/<origin>/memory.json` through the store gate (`probe_observed`, `read_bounded`), drops mirrors older than `fleetStalenessMilliseconds`; an unreadable fleet is `None`, which queues (`beyond-host`) and never refuses. Host facts come from the capacity policy (`hostCapacity.memory`) at the measured total.
- Session wiring: `growth_of` in `<library>/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` builds the native port from the launch environment (`SEMIO_HOST_CAPACITY_GRANT`, `_PLAN`, `_DIRECTORY`, the fleet store); `host_capacity_policy()` exported from the host-capacity command module.
- Behaviour change on purpose: the old Rust broker ran every non-strict unit above the grant serially; it now follows the TS rule (serial only for cold units that did not wait), so a non-cold unit above the grant is grown, queued or refused.

### Tests

- Growth crate (8): law vs the 10 TS vectors `🎟️admission/🧪️tests/📈️growth/🔣️.json` and vs the independent Python oracle `🐍️.py` (full verdicts, `python3 -I`), holdable arithmetic, en/de placeholder parity, schema subset equals the admission schema, host facts vs the capacity policy, fleet mirror from a temp store incl. staleness.
- Client crate (8): frames vs the ledger schema, id and label contract, the 10 TS vectors `🌱️growth-worker/🧪️tests/cases.json` with `sh` fake workers (unix), grant-row attestation, cancel and timeout withdraw the worker, revoked notices, Authentication vs retry, worker operands.
- Broker socket tests (9, unix, fake port, `🛤️native/🧪️tests/🌱️growth`): grow granted and given back on `done`, within grant asks nothing, beyond-host (fleet unknown or a larger machine) and no-host-fits, timeout, authentication, guard timeout, waiting heartbeat and client-leaves cancellation, no port or no host facts, grant shrinks then grows again, revoked callback.

### Gaps and decisions

- `nonCompiler` is 0 in Rust, so the overhead-growth branch is wired but never taken; `rescueStalled` is not ported.
- A worker that fails beside a parent grant is `Authentication`; elsewhere it is retried until the deadline.
- The attestation checks the grant row fields, not the full ledger schema; the zero-megabyte parent-scope attestation is not implemented.
- The revoked custody (settle of the unit) is only a callback; the session passes none yet.
- No beyond-host log line beyond `beyondHost`; `Growth.log` defaults to `eprintln!`.
- `liveParentMemoryAllowanceBytes` (following the parent allowance live) is not ported; a client half-close counts as gone.
- Real end-to-end growth against a live gate was not run; only the fake port and `sh` fake workers.
- Source-size gate: growth lives in its own crate because the native crate closure was already near the limit from peers; the native crate was not measured with the gate itself.

### Changed files

- new: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-client/` (`🦀️.rs`, `🧪️tests/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`)
- new: `<library>/🏃️process/🦀️cargo/🛤️native/🌱️growth/` (`🦀️.rs`, `🛤️port/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧬️schema/🔣️.json`, `📦️packages/🦀️rust/Cargo.toml`)
- new: `🛤️native/🧪️tests/🌱️growth/🦀️.rs`
- changed: `🛤️native/🛰️broker/🦀️.rs`, `🛤️native/🧪️tests/🦀️.rs`, `🛤️native/📦️packages/🦀️rust/Cargo.toml`, `<library>/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`, `<library>/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs`, `/Users/ueli/Documents/semio/Cargo.toml`, this file

### Verification

Env: `CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=<scratch>/t nice -n 10`
- `cargo test -j2 -p semio-framework-repo-cargo-native`: 54 passed (run twice)
- `cargo test -j2 -p semio-framework-repo-cargo-growth`: 8 passed
- `cargo test -j2 -p semio-framework-capacity-growth-client`: 8 passed (earlier run)
- `cargo check -j2 -p semio-framework-repo-cli --bin repo`: exit 0

## Test policy (`repo cargo test|lint`) / Testrichtlinie

Status: implemented, not migrated. Crate `semio-framework-repo-cargo-test-policy` (`🛤️native/🎚️test-policy`), schema `🛤️native/🧬️schema/testPolicy.json`, executor `⌨️command/🦀️cargo/🎚️test/🦀️.rs`, census `cargo-test-callers.md`, oracle `cargo-test-policy-oracle.ts`.
Verified: `cargo test -j2 -p semio-framework-repo-cargo-test-policy` (17 pass, TS vectors); `repo cargo test --packages policy-example --level fundamental --runner cargo -- --lib` on a no-dependency crate: exit 0, 1 test passed (`example-run-cargo-test.log`). One attempt hit the known `Custody(InvalidData)` flake and passed on retry.
Gaps: package-to-workspace manifest selection (`cargoPackageSelectionsNearV1`); dependency preparation before `--offline`; `--cargo-metadata` capture optimisation; budget contention stretch (`watchTestBudgetV1`); grant-share and learned worker ratio; python provisioning and `SEMIO_CARGO_TEST_POLICY` transport; `build_request::read` refuses in script-process env; `js_number` not every JS edge; `llvm-cov` planned and vector-tested but not run; nextest runner not run (not installed; admission of `nextest`/`llvm-cov` subcommands unverified); Windows unchecked; no Python second implementation yet.


## Launcher capture and receipts (Launcher-capture agent)

Map: `cargo-launcher-map.md`. Schemas: `🛤️native/🧬️schema/capture.json`, `receipt.json`. Code: `🛤️native/📸️capture` (observer, capacity observer, attesting command, result), `📸️capture/🕸️graph` (graph reader, projection, flags, plan), `🛤️native/🧾️receipts` (encode/decode, leaves, Merkle, transport), session wiring in `⌨️command/🦀️cargo/🛤️session/🦀️.rs` and one hook each in `⌨️command/🦀️cargo/🦀️.rs` (`take_capture`, `capture_requested`, `launch.arguments`, `finish_with`).

Done and vector-tested against TS: graph reader on three real unit graphs, receipt document byte identity (decode then encode equals the TS text, and the TS decoder re-encodes the Rust live receipt identically), leaves, Merkle, rows digest, paths, dep-info parsing.

Open:
* Receipt observation is partial: build-script resource witnesses, compiler (proc-macro) resources, staged artifacts are not observed.
* Capacity refusal (`CapacityObserver`) is ported but not fed live: it needs the child's stderr, which the native tee owns; `capacity` is `"none"` in native captures and exit 3 (NOT RUN) is not applied.
* Planning uses `cargo metadata --locked --offline`; a workspace whose crates are not all downloaded (here `accesskit_atspi_common`) yields `graph: null` with `planUnavailable`, exactly like the TS port would. No plan memo (`cargoPlanMemoV1`).
* Planning runs after the Cargo child ended and outside the capacity grant (metadata and unit-graph are not compiling).
* Receipt transport (`SEMIO_CARGO_RECEIPT_REQUEST`) is ported as pure functions only; the native ingress refuses the owned-child environment, so nothing calls `receipts::launch` yet.
* The record tee does not see captured stdout (the pipe replaces it); the Run record keeps stderr only.
* Observer limits/invalid rules are tested by hand cases, not a TS observation vector.
* Environment note: the shared capacity ledger returned `Ledger(Kind(InvalidData))` for baseline `repo cargo` runs at one point (not caused by this work); a later retry succeeded.


## Launcher lanes (Launcher-lanes agent)

Hooks for the session: `cargo-lanes-hooks.md` (exact calls, in launcher order). Schemas: `🛤️native/🧬️schema/lock.json`, `generated.json`, `retention.json`, `shards.json`, `seed.json` (each definition equals its TypeScript schema definition, a test proves it). TS oracles in this folder: `lanes-lock-oracle.ts`, `lanes-generated-oracle.ts`, `lanes-retention-oracle.ts`, `lanes-shards-oracle.ts`, `lanes-seed-oracle.ts` (each dumps `🧪️tests/🧫️fixtures/🔣️.json` beside its module); `lanes-test.sh` runs the crate tests.

Closed, all vector-tested against the TypeScript modules:
* `🔒️lock` (`lock::ensure`): receipt, stale/missing-crate/missing-path-manifest detection, dedup, bounded diagnostics, per-workspace try-lease, real `cargo generate-lockfile --locked` behaviour as the second implementation. 10 tests.
* `🏭️generated-sources` (`generated_sources::prepare`): producer selection and refusals for 7 manifests and 12 failure shapes, locale-compare order, a Rust port of the workspace-scope manifest closure (equals `manifestClosureV1`), a real node child process regenerating a source. 7 tests.
* `🛤️lanes::retention`: ledger plan, publish-by-content (hardlink, copy fallback, never replacing a name, digest verified), bilingual reports, destination marker, `with_lane_retention` with body/retention/both failures. 10 lane tests (retention + namespace).
* `🖼️image-shards`: shard keys/ids, sizing, growth target, capacity, selection (with commitment budget), ledger events/fold/read/append (byte-identical lines, torn last line), birth event, layouts on both path flavors, path budget, aggregate, admission, volume facts, partition lookup, rule validation (own anchored-pattern matcher, checked against the `regex` crate), lifecycle command templates; image relief (clamp, right-size, shrink, pressure, backoff, `retry_on_image_full`, critical-host guard, bilingual texts, GiB rounding as `toFixed(1)`); launcher recovery (`retry_when_full`, lane growth decision/retry budget/typed signal, `lane_full_verdict` over the growth crate's plan, `run_pass_attempts`, source-snapshot recovery as a port world). 23 tests; the Python-oracled shard and relief corpora are read from disk.
* `🌱️seeded-lane`: fingerprint and closure id (also recomputed with `sha2`), closure record wire bytes (hand protobuf: byte-identical to `encodeProtobufV1`), record parse, action-result decode, manifest address, local record, observed slots, prefetch against a deterministic fake fleet (13 scenarios incl. second run, local CAS, stale/missing/faulty units, deadline, cancel), end-of-run publication (8 scenarios), run report, lines in both languages, `SeededFleet`, `with_seeded_lane` (incl. a panicking body). 14 tests.
* Fixed on the way: `lanes::target_namespace` hashed sorted keys (`t-5c641f87`) instead of the TS key order (`t-ce555540`), so native and TS lanes would not have shared a pool; pinned by a test.

Verified: `cargo test -j2 -p semio-framework-repo-cargo-native`: 107 passed (this crate in full, incl. peers' modules), no warnings from the five modules.

Open:
* `retainRemovedLaneV1` (evidence scan of a removed lane): when the recorded destination changed, receipts move to the previous ledger instead of porting the full evidence scan.
* hdiutil lifecycle (`createNativeImageShardDarwinLifecycleV1`), `ensure/grow/retire/dismantle/repair/reclaim` of shards, measurement (`statfs`, `diskutil`) and the kick/reclaim due rule (`nativeImageShardReclaimDueV1` over the kick rule): only decisions, layout, ledger and command templates are native; the effects are not run. The macOS image growth cycle exists in the Growth crate (`semio-framework-native-image-shard-growth`).
* `snapshotPruneBackingV1` (source-snapshot prune of the backing) stays TS-only; `SnapshotWorld::prune` is its port. The recovery swallows a failing collection exactly like the TS `.catch`, including a cancellation inside it (the next measurement still refuses).
* Seeded lane: the fleet client, the unit-manifest store (`obtainManifestV1`) and the local CAS are ports (`seeded::Fleet`, `Fleet::obtain_manifest`, `seeded::Cas`), not ported; the action-result decoder does not read the slot/worker metadata (the prefetch does not need it). A slot key that is no digest is refused as absent (the TS would join it into a path). The seed prefetch uses threads, the TS promises: counters equal, order of downloads may differ.
* Unsupported key-pattern syntax (groups, alternation, backslash classes beyond `\d \w \s`) is refused when a rule is validated, so a pattern never means something else than in the TS regex.
* NFC normalisation of canonical paths (JS `normalize("NFC")`) is not applied; `JSON.stringify` of lone surrogates cannot occur in Rust strings.
* Not observed on this machine: a real hdiutil image under pressure, a real fleet cache server (the TS test uses one), a real remote cache for `SeededFleet`.


## TS migration to `repo cargo` (Migration agent) / TS-Migration auf `repo cargo`

Details and the deletion list: `cargo-launcher-removal.md`. Census: `cargo-test-callers.md`; mechanical script (dry-run with `list`/`diff`, then `apply`): `cargo-test-callers-migrate.mjs`.

State: no `runAdmittedCargoTestsV1`/`runAdmittedCargoLintV1` call is left in a non-test source. `runNativeCargoTestsV1|runNativeCargoLintV1` is called from 64 `📜️script.ts` and 35 other files, `runAdmittedCargoPackageTestsV1` (57 files), `runArtifactRust*` (129 sites) and `runAdmittedCargoCommandV1` (27 files) reach `repo cargo` through `runRepositoryCargoTests` and `runRepositoryCargoCommandV1` (`<library>/🏃️process/🦀️cargo/🎟️admission/🟦️.ts`). The TS launcher still has the importers listed in `cargo-launcher-removal.md` section 2 (proctor, test scenario, TS fallback kernel of the `cargo` command, test-file receipt hand-off, native-build planning/source memo, unit-cache SDK environment, attestation, inspection, tests of the TS parser) because the native verb lacks: store retention for a consumer (GAP-R1/R2), help/offload/snapshot handling (R4), receipt hand-off (R5), plan and source memo (R6), lanes and SDK (R7), overhead (R8), full receipt observation (R9), inspection (R10), schema relocation (R11), land overlay root (R12). `stage cargo` never imported the launcher; it spawns `repo cargo --store --configuration --`, which Rust handles (`cargo_request::try_run`); the overlay variable is TS-only (R12).

New in this round: `captureNativeCargoWordsV1` (`<framework>/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts`, bounded stdout/stderr capture of one `repo cargo` command, test with a fake `repo` binary) and the mutation bridge on top of it.

Verification: see the end of this section (typecheck, tests, end-to-end).

### Changed files (TypeScript, Migration agent)

New or changed in this round:
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts`, `.../🛤️native/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts` (facade export)
- `<library>/🏃️process/🦀️cargo/🏭️inventory/🟦️.ts`, `.../🏭️inventory/🧪️tests/🟦️.ts`
- `<library>/🏃️process/🦀️cargo/🏃️execution/🟦️.ts`, `.../🏃️execution/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧭️native-command/🟦️.ts`
- `<library>/🏗️build/🧪️tests/🎟️phase/🟦️.ts`, `.../🎟️phase/🔣️.json`
- ticket: `cargo-launcher-removal.md`, this file

Migrated earlier (every file below calls or builds the native words; `runRepositoryCargoTests`/`runRepositoryCargoCommandV1` live in `<library>/🏃️process/🦀️cargo/🎟️admission/🟦️.ts`):
- `🧰️framework/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/⏯️tool-run/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/⏯️tool-run/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/◻️2d/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/⚠️diagnostic/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/⚠️diagnostic/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🌱️value/💾️resident/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🎒️pack/⚠️error/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🎒️pack/🌱️value/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🎒️pack/🚰️source/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🎭️actor/🧪️tests/🧬️typegen/🟦️.ts`
- `🧰️framework/🔨️modules/🎭️actor/🧬️typegen/🏃️execution/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/📐️geometry/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/📚️compiler/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/📡️replication/⚠️error/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/📡️replication/🔐️crypto/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🔀️dispatch/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🔄️machine/✨️derive/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🔄️machine/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🔤️typeset/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🕸️graph/🛂️manifest/🏃️execution/🟦️.ts`
- `🧰️framework/🔨️modules/🕸️graph/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🖌️raster/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🌐️locale/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🖌️render/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🖥️host/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧠️runtime/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧭️native-command/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🆔️identity/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🔤️text/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🥣️companion/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🖱️ui/🪟️viewport/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🗜️deflate/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🗣️dsl/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🗿️artifact-reference/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/⏱️control/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/📦️codec/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/🔢️binary/📥️source/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/🔤️base64/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/🧬️schema/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🛠️tool-machine/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧊️3d/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧊️3d/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧪️test/🎮️mutation/🏭️inventory/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/📇️registry/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/📦️blob/🧬️schema/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔗️borrow/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/🧩️composition/📥️admission/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/🧩️composition/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧬️schema/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧮️expression/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧮️math/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧮️math/📶️rank/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧮️math/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🔨️modules/🧮️math/🧮️algebra/🔲️dense/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/📤️publication/⚠️fault/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/📤️publication/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧵️job/🔭️preview/🎟️drive/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🔨️modules/🧵️job/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🎚️config/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🎛️commands/📸️snapshot-checks/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🎛️commands/🧪️source-and-native-tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🎛️commands/🧱️script-bases/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/⏱️camera/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏃️execution/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏭️inventory/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏭️inventory/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🎟️phase/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/📦️package-language-handoff/🔸️resident-native-metadata-router/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/📦️package-language-handoff/🟠️ui-host-metadata-router/🟦️.ts`

### Verification of the TS migration (Migration agent)

NOT verified: `repo typecheck` (CLI `--local` and the MCP tool) fails before the compiler starts: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🟨️.mjs` declares `refuseBuildV1` twice (a peer's in-flight edit, not touched here). An earlier typecheck run waited more than 15 minutes for its 4096 MB capacity grant while the cold Rust build held the host (load about 29). The new bun tests (`🛤️native/🧪️tests`, inventory, execution, phase, ui native-command) were not run, and no end-to-end runner was run because `/private/tmp/claude-501/s/488466868768/scratchpad/t2/debug/repo` did not exist yet. Re-run when the build is done: `repo typecheck --local --no-importers <changed files above>` then `repo test-file <the five test files>`, then one migrated runner, e.g. `repo ./📜️script.ts test` of a small crate package.


## Crate split (Crate-split agent) / Crate-Aufteilung

Every native domain is its own crate under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native` (below `🛤️native/`), each with its own `🧬️schema`, `🧪️tests`, `📦️packages/🦀️rust/Cargo.toml` (workspace member), `[package.metadata.semio]` and `[package.metadata.semio.rust-source-boundary]` (262144 bytes, 32 files, 4000 lines). The old name `semio-framework-repo-cargo-native` is gone (no facade: the session imports each domain crate directly); the shared helpers live in the base crate.

| Crate | Directory | Role |
|---|---|---|
| `semio-framework-repo-cargo-base` | `🛤️native` (manifest `📦️packages/🦀️rust`) | `message()`, `process_alive`, `focus`, `profile_of`, schema `🧬️schema/🔣️.json` (Messages only) |
| `semio-framework-repo-cargo-ledger` | `⏱️ledger` | phase ledger, request keys, `cargo_jobs`; schema `LedgerRow`/`Protocol` (new file) |
| `semio-framework-repo-cargo-jobserver` | `🎰️jobserver` | job-token pool (schema stays the shared `native-build/🎰️jobserver` one), third-party oracle `jobserver` |
| `semio-framework-repo-cargo-lanes` | `🛤️lanes` | lane pool, volumes, retention |
| `semio-framework-repo-cargo-broker` | `🛰️broker` | admission broker |
| `semio-framework-repo-cargo-growth` | `🌱️growth` | grant growth |
| `semio-framework-repo-cargo-capture` | `📸️capture` | capture, graph, memo |
| `semio-framework-repo-cargo-receipts` | `🧾️receipts` | provenance receipts |
| `semio-framework-repo-cargo-lock` | `🔒️lock` | lockfile guard |
| `semio-framework-repo-cargo-generated-sources` | `🏭️generated-sources` | generated source producers |
| `semio-framework-repo-cargo-image-shards` | `🖼️image-shards` | image shards, relief, recovery |
| `semio-framework-repo-cargo-seeded-lane` | `🌱️seeded-lane` | seeded lane |
| `semio-framework-repo-cargo-test-policy` | `🎚️test-policy` | `repo cargo test|lint` policy |

Source closure per crate (library / test unit, measured with `cargo-crate-measure.ts`, the planner measure that follows `mod`, `#[path]`, `include_str!`; limit 262144 bytes, 32 files, 4000 lines): base 5046 / 6811, ledger 9651 / 14182, jobserver 20220 / 21630, lanes 71766 / 96626, broker 52948 / 79633, growth 31917 / 38855, capture 68981 / 78549, receipts 44024 / 49064, lock 30811 / 47756, generated-sources 24174 / 34715, image-shards 71484 / 106109, seeded-lane 43050 / 65897, test-policy 206478 / 222501 after reading `profile-selectors.json` from disk (it was 241072). test-policy is the tightest (the two embedded profile schemas, 130 KB, belong to the shared `🎚️mode/🦀️profile` module). The workspace audit `crate-size-audit.py` reports none of the native crates.

Changed files (all paths below `🛤️native` unless absolute):
* moved by `mv`: `🧬️schema/testPolicy.json` to `🎚️test-policy/🧬️schema/testPolicy.json`.
* removed (stale duplicates): `🧬️schema/{capture-policy,capture,generated,growth,lock,receipt-policy,receipt,retention}.json` (each lives in its crate), the orphaned `🛰️broker/🌱️growth/` copy of the growth port.
* created: `⏱️ledger/📦️packages/🦀️rust/Cargo.toml`, `⏱️ledger/🧬️schema/🔣️.json`, `⏱️ledger/🧪️tests/🦀️.rs`, `🎰️jobserver/📦️packages/🦀️rust/Cargo.toml`, `🎰️jobserver/🧪️tests/🦀️.rs`.
* edited: `🦀️.rs` (base only: no `jobserver`/`ledger` modules), `🧬️schema/🔣️.json` (Messages only), `🧪️tests/🦀️.rs` (command helpers, plus a test that every English text has a German twin with the same fields), `📦️packages/🦀️rust/Cargo.toml` (renamed to `-base`), `⏱️ledger/🦀️.rs` and `🎰️jobserver/🦀️.rs` (test module line), the `Cargo.toml` of broker, capture, generated-sources, growth, image-shards, lanes, lock, receipts, seeded-lane, test-policy (`rust-source-boundary`; growth and test-policy also `[package.metadata.semio]` and a description), `🎚️test-policy/🦀️.rs` (schema path), `🎚️test-policy/🎛️profile/🦀️.rs` (fixture read from disk).
* dependents (import paths only): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`, `.../🛤️session/🪝️hooks/🦀️.rs`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` (base, ledger, jobserver instead of native), `🎚️test/🦀️.rs` and the TS test `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/{🟦️.ts,🧪️tests/🟦️.ts}` (new `testPolicy.json` path in comments and the test).
* registries: `/Users/ueli/Documents/semio/Cargo.toml` (members `⏱️ledger`, `🎰️jobserver`), `/Users/ueli/Documents/semio/📋️build-owners.json` (native entry became base, plus ledger and jobserver), schema index shard `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` (regenerated with `cargo-native-split-index.ts`: base, ledger, receipt and test policy ids point to their new homes).
* ticket scripts: `cargo-native-split-index.ts`.

Verification of the split (target dirs `scratchpad/t3` for the tests, `scratchpad/t2` for the CLI):
* `cargo test -j2 -p <crate>` per crate, passed: base 2, ledger 1, jobserver 1, lanes 16, lock 13, generated-sources 7, seeded-lane 14, capture and receipts 19 together, image-shards 23, broker 18, test-policy 19, growth 4 = 137 passing (the old crate counted 107, the base crate gained one test for the German twins). The crates are not run through the Rust-side compiler-ingress wrapper (`CARGO_BUILD_RUSTC=rustc`).
* Failing, caused by peers changing the TypeScript oracles after the ports were written, not by the split: `semio-framework-repo-cargo-lanes` `pool_tests::the_embedded_unit_cache_subset_equals_the_full_schema` (the unit-cache schema, changed Dec 8 02:25, dropped `pool.twinWaitMilliseconds` and sets `laneUnits.recordedBuilds` to 32; the Rust pool still expires a waiting twin lane with `twinWaitMilliseconds` in `plan_acquire`/`acquire`, the TS pool now only notices after `twinNoticeMilliseconds`), and four tests of `semio-framework-repo-cargo-growth` (`the_growth_policy_and_texts_equal_the_admission_schema`, `the_law_equals_the_vectors_of_the_typescript_broker`, `the_law_equals_the_independent_python_oracle`, `the_host_facts_follow_the_capacity_policy`: the admission schema of `native-build/🎟️admission` changed on Dec 7 16:13). Both need their owners (lane pool, growth) to port the new TypeScript behaviour.
* `cargo build -j2 -p semio-framework-repo-cli --bin repo` (target `t2`) succeeded.
* The real pre-compile gate was not invoked (no entry found that runs only the Source boundary); the measure script `cargo-crate-measure.ts` (the planner's `measureRustCrate`, lib and test unit) and `crate-size-audit.py` report no crate above 262144 bytes, 32 files or 4000 lines.
* Observation: cargo processes of this machine were killed with SIGTERM repeatedly while building the shared workspace (exit 143), the log folder `🗑️generated` of this ticket was deleted by someone while the tests ran.

## Pool sync (Pool-sync agent) / Pool-Abgleich

The five failures after the crate split are fixed and the lane pool enforces its budget natively. Paths below `🛤️native` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native`) unless absolute.

Port of the new TypeScript behaviour:
* Lanes: the TS pool no longer expires a waiting twin lane (`twinWaitMilliseconds` is gone from the unit-cache schema, the TS waits as long as the holder lives and repeats its notice every `twinNoticeMilliseconds`). Rust removed `Request.twin_expired` and the `twinWaitMilliseconds` branch, repeats `Report::Waiting` every `twinNoticeMilliseconds`; `laneUnits.recordedBuilds` is 32; `lane.builds` now keeps `interruptedMs` (`enter_lane` preserves it, `counted_builds`, `read_builds` (counted builds only) and `record_lane_interruption` equal `countedLaneBuildsV1`/`recordLaneInterruptionV1`, vectors `counted` of `🧹️gc/🪦️lane-units`). The embedded `UnitCache` subset of the lanes schema follows the full schema (also `gc.highWaterShare`).
* Growth: the admission law gained the verdict `alone` and the request flag `offered` (TS `alone` of the admit request). `decide` takes `offered`, `Verdict::Alone`, `Outcome::Alone`, the `alone` growth text (en/de, equal to the admission schema), `Stage.offered`/`Stage.alone`: a unit that no machine of the fleet holds but the physical memory beside the floor does runs alone with the rest of the grant (`serial`, predicted cut to the grant). The host-facts test followed the capacity policy (floor 20 percent): new fixture `🌱️growth/🧪️tests/🧫️fixtures/🔣️.json` from the TS functions (`growth-host-facts-oracle.ts`). The growth vectors and the Python oracle were already current; they are compared in full (the oracle compares the whole verdict).

Native budget enforcement (`🛤️lanes/🦀️.rs`): `plan_room` (pure; `Need`, `Room`, `Shortage`) composes `bounded_pool`, `pool_need_bytes`, `plan_duplicates` and `plan_trim`; `make_room` applies it under the lane claims; `lane_expected_bytes` (the largest recorded size of the lanes of the flavour) is the size a new lane is expected to take; `volume_bytes`, `measure_directory`/`record_lane_size` and `lane.size` are the real measures. Behaviour: (1) before a new lane is placed (`acquire_pooled_lane`, under the catalog claim) the least recently used idle lanes go until the pool plus the new lane fits the count and byte bounds (a running, requested, held or retained lane never goes, recent lanes of a flavour only under free-space pressure); (2) a new lane that even a fully trimmed pool cannot hold (running or requested lanes plus the lane exceed the image capacity, or the lane exceeds the free bytes of the volume plus the idle lanes) is refused with an `Err` carrying the bilingual `poolRefused` text and nothing is removed; an image that cannot hold the largest flavour below the high-water mark removes nothing and says `poolCannotHold` (TS text); (3) `PooledLane::release` measures the lane (unless measured while held) and trims the grown pool, never the released lane; (4) each decision is recorded in the phase ledger `<store>/timing/cargo-phases.jsonl` as command `cargo:lane-pool`, phase `store`, point `end` (room made) or `error` (refused) (the closed phase vocabulary has no pool phase). The TS pool trims after placing and has no refusal; the native pre-trim and the refusal are native additions on top of the same laws.
* Interface change (session edited with the smallest edits): `Acquire` has `capacity_bytes` and `ledger`, `Report` has `Pool { text }`; `🛤️session/🦀️.rs` `place` passes `capacity_bytes: lanes::capacity_of(&cache)`, `ledger: Some(store/timing/cargo-phases.jsonl)` and prints `Report::Pool`. The broker should set `stage.offered = request.alone` where it builds the growth `Stage` (not done: broker is not mine).

Tests: lanes `pool_tests::the_room_the_pool_makes_equals_the_typescript_vectors` (15 rows, vectors `🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json` from `lanes-room-oracle.ts`, TS pool laws; the refusal rule is written independently in the oracle), `the_counted_builds_equal_the_typescript_vectors_and_an_interruption_survives_the_next_build`, `a_twin_lane_is_waited_for_as_long_as_it_lives`, `every_pool_message_has_both_languages_...`, and `the_capacity_environment_bounds_the_pool`, which re-runs two ignored child tests in subprocesses with `SEMIO_CARGO_LANE_CAPACITY_BYTES` set (1000000 and 150000) on real temp directories: room before placing, trim on release of a lane that grew, a live lane survives, refusal with nothing removed, ledger rows. Growth: `a_unit_no_larger_machine_holds_compiles_alone_with_the_rest_of_the_grant`, `a_unit_beyond_the_physical_memory_never_compiles_alone`, the vector test now passes `offered`.

Changed files:
* lanes: `🛤️lanes/🦀️.rs`, `🛤️lanes/🧬️schema/🔣️.json` (subset, `Messages`), `🛤️lanes/📦️packages/🦀️rust/Cargo.toml` (dependency on the ledger crate), `🛤️lanes/🧪️tests/🏊️pool/🦀️.rs`, new `🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json`.
* growth: `🌱️growth/🦀️.rs`, `🌱️growth/🧬️schema/🔣️.json`, `🌱️growth/🧪️tests/🦀️.rs`, new `🌱️growth/🧪️tests/🧫️fixtures/🔣️.json`.
* session: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` (two lines).
* ticket scripts: `growth-host-facts-oracle.ts`, `lanes-room-oracle.ts` (run with `node --experimental-transform-types`).

## Launcher removal (launcher agent) / Launcher-Entfernung

Abbreviations: `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `B` = `L/🏗️build/⌨️command/🦀️cargo`, `proc` = `🧰️framework/🔨️modules/🏃️process`.

Closed natively: GAP-R1 to GAP-R12 (hold, receipt hand-off, land overlay, offload, SDK environment, isolated-store sweep, flags `--capture`/`--hold`/`--offload`). R9 (TS observation retained) and R10/R6 are relocation-based.

Deleted (re-deleted after the 08:04 restore resurrected them): `L/🏃️process/🦀️cargo/🚪️launcher`, the package facade `L/📦️packages/🟦️typescript/🏃️process/🦀️cargo/🚪️launcher`, `B/🟦️.ts` (TS cargo kernel), `⌨️command/🧪️tests/🔣️cargo-boundary.json`, the TS test runner under `proc/🧪️testing/🦀️cargo` (runner, `🧬️schema`, `🎟️admission`, `🔒️lease`, most of `🧪️tests`), `L/🏃️process/🦀️cargo/🎟️admission/🧪️tests/🪜️order`, the dead cases of the caller-source test (`cargoInvocationRebasedV1`) and the whole `📥️dependencies/🧪️tests/✍️writer` headroom test (`offlineWorkspaceLockWriteV1`). Both functions lived in the removed launcher path and are defined nowhere in HEAD or the index; the native lock crate owns offline `update`, and no native vector exists yet for the snapshot-to-live manifest rebase (follow-up).

Created: `proc/🧪️testing/🦀️cargo/🔣️policy` (`readCargoTestPolicyV1`, 3 tests), `proc/🏗️build/🌡️host-capacity/📡️sampling/📈️overhead` (R8), `L/🏗️build/🔬️test-file/🧪️vitest/📜️load/🟦️.ts` (isolated child that loads a Vitest config), and the two trimmed helpers `proc/🧪️testing/🦀️cargo/🧪️tests/{🗄️admission/🟦️.ts,🧫️fixtures/🔣️.json}` restored read-only from HEAD for the kept exact and execution tests.

Changed: catalog (`kernel: runtime`, flags), operations schema and runtime data, help fixture, selection data and schema and tests, `📖️texts` (`command.cargo-native-only`, en/de), `⌨️command/⚙️runtime/🟦️.ts`, the `@semio-tech/process/cargo-test` facade (policy API only), `B/🛤️session/🪝️hooks/🦀️.rs` (`TaskRunner::run` returns `Result<(), (String, String)>`), `🧪️vitest/🟦️.ts` (selection loads in a child), cargo admission test and its memos test (dead wiring test removed), native-orchestration test-body mock (`runNativeCargoTestsV1`), tools.json adapter rows, README, shell `rust-package-commands` vectors.

Accidental: `git rm --cached` of `B/🟦️.ts` staged its deletion in the index (no commit).

Root cause of the unloadable CAD Vitest config: `repo test-file` evaluates every foreign Vitest project in the captured source image; the capture refuses the absolute import of `@tailwindcss/vite` that `uiReactBuildPlugin` pulls in. The lock-keyed selection cache had hidden it until the lock was regenerated. The selection now loads in an isolated child process (third-party oracle: `vite.loadConfigFromFile`, test in `🔬️test-file/🧪️tests/🟦️.ts`).

## Final status and merged file list (coordinator close-out)

### Verified
- `repo` builds (`cargo build -j2 -p semio-framework-repo-cli --bin repo`, default lane, exit 0) after the restore of the worktree and after freeing 14 GiB of stale incremental caches in the rust image (it had filled to 100 percent and failed the link with ENOSPC).
- 13 native crates measured by the planner's measure script (`cargo-crate-measure.ts`): all under 262144 bytes, worst `semio-framework-repo-cargo-test-policy` test unit 222515. The real gate has no standalone entry; it runs inside the TS compilation-graph admission.
- Broker `alone` flag: `AdmitRequest.alone` (default false) now sets `Stage.offered`; the Rust wrapper already sends it.
- Per-crate tests as reported by the sub-agents: ledger, jobserver, lanes (22), broker, growth (10), request (6), test-policy (19), image-shards (23), seeded-lane, lock, generated-sources, capture, receipts.

### Post-restore verification (launcher agent)
- `repo cargo --store=shared --configuration=prototype -- build -p semio-framework-repo-cli`: exit 0 (58.8 s).
- `repo cargo ... -- check -p semio-framework-io-ordered-json`: exit 0; with `--fresh-lane`: exit 0; with `--hold`: exit 0.
- `repo cargo ... -- test -p semio-framework-repo-cargo-test-policy`: exit 0, 19 passed.
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-request -p semio-framework-repo-cargo-image-shards`: exit 0 after the coordinator's `repo-mcp:install` (image-shards 23 passed, request 6 passed). Before the install it exited 2, refused before Cargo started because a peer changed the capacity policy `x-contract`.
- `repo test-file` (with `SEMIO_REPO_SEAL=promote`): policy 3, cargo admission memos 2, cargo admission 3 passed (exit 0). The exact and execution tests pass bun but their `repo test-file` run fails the suite type step on peer errors listed below.
- Native-orchestration test-body: 9 of 10 pass; the tenth fails with `targetWorkClassV1 is not a function` in `🧪️testing/🧩️extracted-function` (peer).
- The e2e blocker text of the earlier close-out (stale bun lock) was not reproducible: the lock matches the workspace members, the generator failures were a peer's transient parse error and replica churn.
- Snapshot-to-live manifest rebase (replaces the deleted `cargoInvocationRebasedV1` test): native counterpart is `manifest_of` plus `source_root` in `B/🛤️session/🪝️hooks/🦀️.rs` (the session picks the overlay or snapshot root for a manifest strictly inside it, else the live root, instead of rewriting arguments). Vectors `B/🛤️session/🧪️tests/snapshot-root.json` (9 cases), independent Python oracle `🐍️snapshot-root.py` (`posixpath`), Rust test `a_snapshot_manifest_selects_the_snapshot_root_and_a_live_one_the_live_root` which also runs the oracle and fails with a message naming `repo tools setup` when no Python interpreter is found. `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib snapshot`: exit 0, 3 passed.
- Windows: new crates are neither compiled nor tested for Windows.

### Peer typecheck errors for a follow-up sweep (file:line code, relative to `🧰️framework/`)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧯️out-of-memory-replay/panic-2026-12-06.test.ts:49 TS7006`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🪓️memory-safety/protected.test.ts:13 TS2698`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🟦️.ts:42 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts:150 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts:153 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts:154 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔑️exclusive-key/🟦️.ts:11 TS2352`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔑️exclusive-key/🟦️.ts:29 TS2769`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🌱️grow/🟦️.ts:18 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/👥️agents/🟦️.ts:25 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts:26 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts:27 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts:7 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts:8 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🖥️service-first/🟦️.ts:17 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🖥️service-first/🟦️.ts:19 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚑️priority/🟦️.ts:19 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🌊️interactive-stream/🟦️.ts:22 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🌊️interactive-stream/🟦️.ts:26 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🌊️interactive-stream/🟦️.ts:47 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:109 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:115 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:116 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:131 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:21 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:26 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:54 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:63 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts:73 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛋️reserve/🟦️.ts:19 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛋️reserve/🟦️.ts:20 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:123 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:128 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:136 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:142 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:201 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:202 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:309 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:309 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:314 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts:314 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🤫️quiet/🟦️.ts:97 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧯️progress/🟦️.ts:38 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧺️unmanaged/🟦️.ts:38 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧺️unmanaged/🟦️.ts:47 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️grant-record/🟦️.ts:74 TS2722`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪂️backfill/🟦️.ts:21 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪂️backfill/🟦️.ts:27 TS2345`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪆️nested-lease/🟦️.ts:42 TS2769`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪑️foreign-accounting/🟦️.ts:21 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪑️foreign-accounting/🟦️.ts:22 TS2741`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪢️in-place-growth/🟦️.ts:25 TS2769`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪶️light-first/🟦️.ts:17 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪶️light-first/🟦️.ts:19 TS2322`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🩻️system-daemons/🧪️tests/🟦️.ts:49 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/🟦️.ts:28 TS2304`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/🟦️.ts:28 TS7006`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🚀️runtime-bootstrap/🟦️.ts:67 TS7022`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🚀️runtime-bootstrap/🟦️.ts:79 TS7022`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪞️adopt/💾️storage/🟦️.ts:106 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️entry/🧪️tests/🟦️.ts:15 TS2769`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🎟️lease/🟦️.ts:43 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🎟️lease/🟦️.ts:50 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts:1618 TS2304`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🔍️cargo-inspection/🛂️admission/🟦️.ts:97 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🔍️cargo-inspection/🟦️.ts:61 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts:53 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts:53 TS2365`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts:38 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts:52 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/⏳️grace/🟦️.ts:5 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/⏳️grace/🟦️.ts:8 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts:25 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts:52 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts:53 TS2339`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🟦️.ts:265 TS2769`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🟦️.ts:273 TS2769`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧲️adopt/🟦️.ts:40 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧲️adopt/🟦️.ts:57 TS2322`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts:152 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts:157 TS2345`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts:37 TS2345`

### Merged list of changed files
Every file added, modified or deleted in the worktree under the cargo-native work (crates under `🛤️native`, the native verb under `⌨️command/🦀️cargo`, the deleted TS launcher and kernel, the TS runners and helpers, the capacity gate additions, registries, oracle scripts and notes) is listed with its git status in `cargo-native-changed-files.txt` in this folder (575 entries; A added, M modified, D deleted, ?? untracked). It may include a few entries by peers in shared folders (`🌡️host-capacity`, `🛂️admission`); the per-agent sections above name the ones that belong to this work. The git index holds one staged deletion (TS cargo kernel) from a sub-agent's `git rm --cached`; it was left as is per the coordinator.
