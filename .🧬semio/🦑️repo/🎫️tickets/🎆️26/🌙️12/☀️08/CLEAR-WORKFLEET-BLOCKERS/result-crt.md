# CRT result (14 Dec, ~19:20)

## Done
Read-only root-cause analysis of the 4 broken crates. No product file edited, no cargo run, because the freeze stays until a line `- FLY..: FLIGHT n VIEW READY` appears. FLIGHT 84 landed 19:08 with rc=1, but flight 84b is still promoting snapshots.

Planned fixes, each at the root:

| Crate | Root cause | Fix |
|---|---|---|
| dashboard-terminal-laws | `frame` is a method of the trait `Controls` (⌨️controls/🦀️.rs:37, re-exported as `testing::Controls`). The unit laws `🔬️unit/🦀️.rs` line 1 does not import it, so all ~82 `.frame(` calls and other trait calls fail, not only task-filter.rs:14. | Caller: add `Controls` to the `use dashboard_terminal::testing::{...}` on line 1 of 🔬️unit/🦀️.rs. |
| os-store-document | `P::decode_pack_from_source` exists nowhere. `ArtifactPack` (🔨️modules/🚪️io/💾️binary/📸️snapshot/🦀️.rs) only has `decode_pack_with(&[u8], opts)`. The hydration pack (`ArtifactGenesisPack::Paged`) is non-contiguous and implements `ByteReadSource`. | Owner: design question. Add `decode_pack_from_source(&impl ByteReadSource, &DecodeOptions)` to the `ArtifactPack` schema. Its default must not assemble the pack with `to_vec`, since that breaks the paged design. This needs a source-reading `decode_document` in the pack record decoder. Not yet decided or written. |
| plugin-commit-witness | `PagedBytes` has no `contiguous_at`. The method lives on `PagedList` (🌱️value/📋️list/🦀️.rs:385), and every other caller goes through `retained_bytes().contiguous_at(i)`. | Caller: in 📏️page-quote/🗺️plan.rs:41 use `source.retained_bytes().contiguous_at(self.offset)`. |
| renderer-wgpu-media-transfer | `stream` in ProgramBridge/🎞️original-media/📂️natural-source.rs is `pub(super)`. The file is mounted by `#[path]` in two places. The media-transfer crate re-exports it as `pub mod natural_source` and its integration test calls it. | Owner: make `stream` `pub`. It still works in the bridge mount. |

## Not done
- All four edits and the `cargo check --keep-going --tests -p <crate>` verification wait for VIEW READY or a free cargo slot.
- Item 2, the pre-launch `cargo check` gate, is not started. The entry points (dev playground, native build, install) are not located yet. The schema, test, en/de texts, progress and cancellation are still to write.

## INSTALL REQUEST
None yet. The edits need compiling in the next cargo flight after the freeze lifts.

## Update after the coordinator's message (outside the freeze, written, NOT compiled)
- plugin-commit-witness: `📏️page-quote/🗺️plan.rs` now calls `source.retained_bytes().contiguous_at(self.offset)`.
- renderer-wgpu-media-transfer: `stream` in `🎞️original-media/📂️natural-source.rs` is now `pub`.
- os-store-document: the source-reading decoder is written.
  - `ByteSourceReader` in pack-format (`📐️format/🔌️byte-source`) borrows any `ByteReadSource` as a `PackSource`.
  - record-decode has a new `DecSource::Paged` with the `PagedPack` lookups. Symbols and chunks are read one chunk at a time, including chunked record octets.
  - `decode_document_from_source` is exported by pack-record and by `pack::record`.
  - `ArtifactPack::decode_pack_from_source` is on the trait. Its default refuses with a typed error and never copies the pack. `DslValue` and `InteractionState` implement it.
  - Only the document body and one chunk at a time are materialized.
  - Test-first: `document_from_fragmented_source_equals_document_from_slice` in `🎒️pack/🌱️value/🧪️tests/🔬️unit/🦀️.rs`, with page sizes 1, 7 and 4096 and a truncation refusal.
- Known gap: the envelope-wrapped handwritten `ArtifactPack` impls (for example SpaceSnapshot) still use the refusing default. They need a paged `unwrap_binary` and an override each. Until then, hydration of a paged pack for those types is rejected with the Decode diagnostic.
- Third-party cross-check: not written yet. The test compares source decode with slice decode only.
- Verification: none run. After 84b LANDED, run `check --keep-going --tests` on pack-format, pack-record, snapshot, os-store-document, plugin-commit-witness and renderer-wgpu-media-transfer.
- Pre-launch gate design: `design-prelaunch.md`. Dashboard fix (add `Controls` to the line-1 import of 🔬️unit/🦀️.rs) waits for VIEW READY.

## Update after VIEW READY (84c); written, NOT compiled (no cargo until 84c LANDED)
- Dashboard laws: `Controls` added to the line-1 import of `🔬️unit/🦀️.rs`.
- Paged-pack gap:
  - `unwrap_binary_source` (os semio) lends the inner payload as a `ByteReadRange`, with no copy.
  - `decode_enveloped_document_from_source` (os store text-io) and the bridge `decode_document_from_source` / `decode_pack_value_from_source` are new.
  - Overrides of `decode_pack_from_source` are written for these impls:
    - Envelope impls: dag, flow, space, collection, playbook, workflow, run, chart, empty-lanes, the store testing member snapshot.
    - Value-bridge impls: the space-history value bridge and the store testing `RetainedTextSnapshot`.
    - Empty-state impls: the two empty-state ones in empty-lanes.
    - Refusal-snapshot impl: the snapshot-refusal impl.
  - Text-JSON impls (wp1-window macro, mcp probe-document) assemble only their JSON text, because their parser needs one `str`.
  - The trait default is now: contiguous octets delegate to `decode_pack_with` without a copy, and paged octets refuse with a typed error.
- Still on that default (about 30 test-only fixture impls, plus 🏪️store/🚪️io/💾️binary and ⛓️ durable-group codecs): they work for contiguous packs only. They refuse paged packs until each gets an override. This does not meet "no implementor refuses" and is open.
- Pre-launch gate core, test-first:
  - Schema: `🧬️schema/🛫️prelaunch/🔣️.json`.
  - Library: `🧾️launch/🛫️prelaunch/🦀️.rs` (rustc JSON parser, `run` with progress and cancellation, outcome exit codes, en/de texts, `gated` ordering).
  - Tests and fixture: `🧪️tests/🦀️.rs` and `🧫️fixtures/🔣️.json`.
  - `serde_json` added to the launch crate's Cargo.toml, so Cargo.lock needs its usual refresh for that package.
- Not done for the gate:
  - Not wired into `Registry::resolve`.
  - Not wired into the install or native bootstrap.
  - No cargo-spawning check command yet that maps target to crates and exits with `Outcome::exit_code`.
  - The third-party cross-check (`cargo_metadata`) is not possible, because it is not in Cargo.lock and nothing may be fetched. The fixture is the independent oracle, parsed by `serde_json`.

## Round 3 (written, NOT compiled; cargo held back because the FLY line at 19:50 says "cargo only mine until I report")
- Landing: `FLIGHT 84 LANDED 19:39 rc=0` (flight 84c) is after 19:35, but the same line reserves cargo for the flight's post-landing checks, and a `repo cargo` of another lane was running at 19:54. I ran nothing.
- Paged-pack gap closed structurally:
  - `ArtifactPack::decode_pack_from_source` is now required. There is no default, so the compiler finds every implementor.
  - Shared helper: provided `decode_pack_from_source_owned`. It decodes contiguous octets without a copy. Paged octets are assembled once into an owned buffer.
  - An insertion script added the method to every `decode_pack_with` implementor under 🧰️framework, ✏️s, 🎓️teaching and 🌎️hub (about 376 files).
    - Envelope impls got the real in-place decode by transforming their own body (`unwrap_binary_source`, `decode_document_from_source`).
    - Test and fixture impls use the shared helper.
    - Includes the durable-group wire codecs (outcome and decision-record codecs; the envelope ones are real in-place decoders) and the binary-store test fixtures.
  - The script also touched 165 scratch `.rs` files under the tickets folder. I removed exactly the inserted text again (git diff of `.🧬semio` `.rs` files is empty).
  - Not touched: the pinned `originalSource` copy in `fixture-channel-interfaces/🔣️.json` (sha-checked history) and `📋️surface-fixture.json` (a function inventory, which may need regeneration).
- Gate wired:
  - Command `repo dashboard prelaunch --target PROJECT [--configuration NAME] [--root PATH]` is in `🎛️dashboard/🧭️cli/🛫️prelaunch`.
    - It maps the project id or package name to Cargo packages through the workspace members.
    - It spawns `repo cargo --store=shared --configuration=<c> -- check --keep-going --tests --message-format=json -p ...` and streams progress.
    - It prints the diagnostics grouped by crate plus the en/de verdict.
    - It exits 0 / 1 / 130 / 75 for clean / broken / cancelled / unavailable.
    - A target without Rust packages exits 0 ("nothing to check").
  - `NATIVE_VERBS`, dispatch, usage en/de, `FLAGS`, README rows and the usage schema are updated. The cli flag-reader test now also scans the prelaunch source.
  - `Registry::resolve` puts a check launch first in `requires` for every Rust project it runs through `repo run`, through `launch::prelaunch::check_of`. Launches without a Rust project, including every fixture registry, are unchanged.
  - The daemon (wire constant `GATE_VERB`, supervisor `readiness`, `session_left`) now waits for the check process to exit 0 before it starts the next step. Any other exit fails the group. Before this change a finite `requires` entry was not waited for, so the gate would not have blocked anything.
  - Tests written: launch `a_launch_of_a_rust_project_gets_a_check_and_other_launches_do_not`, cli `prelaunch_maps_a_project_id_...`, plus the earlier parser, cancellation, outcome and text-catalogue tests (7 text keys incl. `empty`).
- Not wired: install and native bootstrap. They compile the `repo` binary that hosts the gate, so on a first install it does not exist yet. A real hook belongs in the TS install flow, which calls an already installed `repo` when one exists and otherwise reports `unavailable` instead of passing silently. I did not write that unverified.
- Open risk to verify at compile time:
  - Whether `SessionInfo.code` is set before `session_left` runs for the gate.
  - The edition-2021 syntax in the new Rust code.
  - Cargo.lock for the launch crate (`serde_json`) and cli crate (`dashboard_launch` moved to dependencies), to be refreshed through repo.
- To run after cargo is free: compile/test in order launch, cli, registry, daemon, wire, dashboard-terminal-laws, pack-format, pack-record, snapshot, os-semio, store text-io, os-store-document, plugin-commit-witness, renderer-wgpu-media-transfer, then the artifact snapshot crates and the ~30 fixture crates; refresh Cargo.lock; run the touched suites 3 times.

## Round 4 (gate as a first-class verb, install wiring, sweep compile order)

Status: source written, NOT compiled, NOT run by cargo. The sweep (376 `ArtifactPack` impl files) compiles first once FLY83 posts cargo free; nothing else is validated before that.

Done (source):
- `repo prelaunch <project>... [--configuration=prototype|release] [--language=en|de]` is a native catalogue operation (agents and the MCP tool `prelaunch`), not a dashboard verb. The `--target` spelling was not used: `--targets`/`--target` is already the run-many alias, so the projects are positional (MCP argument `projects`, an array after `--`).
- New crate `semio-framework-repo-prelaunch` at `library/build/prelaunch` (core: schema, texts en/de, rustc JSON parser with progress and cancellation, `packages_of`, `check`, `try_run`). Tests and the language-agnostic JSON fixture moved there; the independent oracle is the serde_json-parsed fixture.
- Registered: `operations/catalog.json` (+ schema enum, regenerated `runtime` and `help/runtime` JSON, regenerated help snapshot fixture, note count 62), MCP `build-surface.json` tool plus two vectors in the golden fixture, entrypoint `buildVerbs` fixture, TS runtime native-only refusal text (en/de), repo-cli `use ... as prelaunch` and Cargo dependency, workspace member in the root `Cargo.toml`.
- Dashboard: the verb, its usage lines, flag list, README rows, cli module and test are removed; `Registry::resolve` still requires one check per Rust project first, now as `repo prelaunch <project>`; the daemon gate semantics are unchanged.
- Install: `launcher/install/mjs` calls an already installed `repo prelaunch` before the seed build (probe exit 75 proves the command exists, then the check over `semio-framework-repo-cli`); absent, older or dying command is reported as unavailable in en/de, never silent; broken and cancelled stop the install. Native bootstrap's `launcher` route delegates to this install, so it is covered; the `setup`/`rust`/`node` routes build nothing from the cargo closure.

Verified by running: `bun test` of the install tests (2 new tests pass; 2 older tests fail for reasons outside this change: the seed verdict now carries a `seed` field and a runtime-image test), operations catalogue tests (22 of 22 pass in isolation, one flaky concurrency test fails only in the full file), `runtime`, `help-runtime`, `help-snapshot` tests pass.

Not done / not run: every cargo build and test (sweep, crates, launch, daemon, cli, MCP Rust test, new crate tests), Cargo.lock refresh, `--no-prelaunch` on `repo run` (not needed: the check is a separate verb and only the dashboard registry gates launches).
INSTALL REQUEST (CRT): refresh Cargo.lock through repo (new member semio-framework-repo-prelaunch; launch crate depends on it; cli crate depends on it) and install after the sweep compiles.

## Round 5 (workspaces outside the root, at 23:33)

Installed closure: `-p semio-framework-repo-cli` lib+bins and tests compile (exit 0, run 20261214T193153737Z-23601-nnjpbm and the tests run).
Root workspace: lib green after two fixes (a re-export I invented in semio-os-store-text-io; a second `contiguous_at` call in semio-plugin-commit-witness `hash`). Root `--tests` fails in semio-framework, semio-os-store-codec-registry and semio-framework-pack-record; none of those errors mention the sweep (missing serde_json/serde/base64/semio_framework_dsl in test targets, removed pair-stage types, retained-work API changes); my `FragmentedPack` test sits in the pack-record lib-test target, which does not compile for those reasons, so it has NOT run.

Owning crate of the 16 path-mounted files: semio-framework (binary snapshot), semio-plugin (13 test/fixture files and wp1-window), semio-os-mcp (probe-document), semio-renderer-wgpu (native-socket-probe), semio-plugin-host-test-component (component snapshot).

85 other workspaces (layout skipped for RTC), `--manifest-path <ws>/Cargo.toml`, two at a time (xargs -P 2), keyed in `leaf.status`:

| Workspace | lib | tests | Cause |
|---|---|---|---|
| hub | 101 | running | foreign: semio-plugin-retained-command-operation, 70 errors in publication witness code (committed_witness, WitnessPageToken ...); swept crates in it compile |
| ✏️s writer | 101 | running | same foreign crate |
| the other 82 | queued | queued | not run yet |

Not green: leaf results are incomplete; at about 30 min per workspace the pass will take many hours, and each workspace depends on the same foreign crate, so most will fail until that witness work lands. No error so far traces to the sweep.

## Round 6 (outcome table at 01:05)

Superseded: the Round 5 interim table. All runs via `repo cargo --store=shared --configuration=prototype -- check --keep-going`.

| Scope | Stage | Outcome | Cause or note |
| --- | --- | --- | --- |
| Install closure `-p semio-framework-repo-cli` | lib, bins, tests | green | 26 warnings, none errors |
| Root workspace | lib | green | after the commit-witness `hash` and store `io` fixes |
| Root workspace | tests | red, foreign | missing dev-dependencies, removed pair-stage types, retained-work API change; none in sweep files |
| `semio-framework-repo-dashboard-terminal-laws` | tests | green | `Controls` import fixed in `unit/🦀️.rs` and `📂️sources/🦀️.rs`; confirmed after DET's agent-sessions fix |
| `semio-framework-artifact-space-collection` | tests | green | `Text::Octets` arm added in the canonical test |
| `semio-framework-artifact-space-space` | tests | green | same fix |
| `semio-framework-artifact-flow-flow`, `-infinite-dag`, `-playbook-playbook`, `-workflow-run` | tests | green | no change needed |
| Hub, writer, equation workspaces | lib, tests | red, foreign | all 101 from `semio-plugin-retained-command-operation` (70 errors); WIT reports that crate green at 00:3x |
| Layout workspace | - | skipped | RTC checks it |
| Remaining ~80 leaf workspaces | lib, tests | not run | paused until WIT's dependants check finishes and WIT posts green; 2 at a time via `ws4.sh` |

Open: the `FragmentedPack` test in `pack-record` is blocked by foreign test-target errors and has never run. Cargo.lock refresh and the new crate's own cargo tests are pending.

Sweep addendum: `semio-framework-print` --tests exit 101, foreign: E0061 in `semio-plugin-instance-commands` (lib), `dispatch_typed_command_inner` takes 5 arguments but staging/actions calls it with 6 (os plugin command-routes). Not a sweep file.

Fix for the `semio-framework-print` red: the two calls to `dispatch_typed_command_inner` in the command-routes `🚦️actions/🦀️.rs` (lines 120 and 141) passed a stale `false` between `metadata` and `identity`; the definition and all other callers take five arguments. Removed it from both. `check --tests` on `semio-plugin-instance-commands` and `semio-framework-print`: green (exit 0). The hub lib 101 recorded before this fix has the same cause; the hub is re-run after the pass.

Fix for the hub tests red: `declared_verb_lane_name` in testing/artifact-app-instance-laws/declared-verb-probing lacked the `CommitWitness` lane; arm "commitWitness" added; `semio-plugin-testing-instance-laws` --tests green.

## Leaf pass throughput (measured 02:55)

Measured from the leaf logs and the lane files of the running jobs.

- Compute: one cold leaf workspace check takes about 8 to 9 minutes with no waiting (equation lib: 8 minutes, 714 crates printed as Checking, 44 Compiling).
- Waiting: the admission queue held jobs up to 1477 s (hub tests), 1368 s (first plugin lib), 740 s (equation tests), 303 s (writer tests). The memory ledger refuses and waits machine-wide (8 running, 7 waiting, other agents included), so more local concurrency does not help. The memory refusal that gave exit 3 (writer lib) is the same queue giving up, not a compile error.
- Dependencies are rebuilt per workspace: each (workspace, crate set) gets its own lane (`lane.json` keys `workspace` and `crateKey`), so each of the 84 leaf workspaces starts a fresh lane and re-checks the 700 to 880 crate closure. This is the dominant cost; the lane model is repo-cargo policy, so I did not change it.
- Fleet execution: `repo fleet run` offers declared operations only (typecheck, test file); there is no declared cargo-check operation, so the leaf checks cannot be offloaded without a new declared operation.

Restructure applied: one invocation per workspace (`--lib --bins --tests`) instead of two (halves lane starts and admission waits), the 81 remaining workspaces through `ws5.sh`, the in-flight equation and writer tests stages left to finish, concurrency kept at 2 (the gate waits until the old runner's jobs finish). Hub re-run at the end. Expected rate: about 2 workspaces per 10 to 25 minutes, so 81 workspaces take roughly 7 to 12 hours; the lane-per-workspace policy is the real fix and belongs to the repo-cargo owner.

Leaf fixes pending re-check (quiet window, not compiled yet): (1) 32 generated decode_pack_from_source bodies: `bytes.is_empty()` became `source.byte_len() == 0` (wfc grid2d and 2d); (2) wfc bitmap standard diff/retained.rs line 173: `?` in an Option closure rewritten as a match (same behaviour). Re-run grid2d, 2d and bitmap on resume.
(3) wfc 3d: the three example snapshots lacked the new `solver` field; `solver: Wfc3dSolver::default()` and the import added. Re-run 3d on resume.
(4) wfc grid2d: `transient_root!` in plugin/macros/wp1-window called ByteReadSource methods on a ByteReadRange without the trait in scope; now fully qualified. Needs a re-run of every leaf that failed with E0599 byte_len (grid2d so far) after this pass.
Leaf classification (foreign, in progress): wfc 3d: the solver-field fix works (the build reaches further), the remaining errors are another lane mid-edit in the 3d editor (tile-media calls crate::unit_wedge_media which the editor package does not export; graph-view label array of 7 where the type expects 6); many 3d files are modified and uncommitted. wfc grid2d: missing apply-fill-tick directory, same state. Both stay red until their owners finish.
(5) wfc 3d green. wfc grid3d: `restart: *restart` became `restart.clone()` (Grid3dRestart is Clone, not Copy) in the grid3d text mutations; re-run grid3d after the pass.
Leaf classification (foreign, pre-existing test drift): procedural generation2d lib-test of editor/config (test file untouched since Nov 26): Generation2dConfigMutation has no `diff` method and `FromValue::from_value` now takes DslValue where the test passes `pack_json::parse` output (Value). API drift of the framework mutation/value layers, not my sweep; the same stale test copy is likely in the sibling procedural leaves. Left to the owners of those APIs; recorded in the final table.

## Stale config-mutation tests (plan, to be applied after the pass)

Findings (read-only so far): `diff` moved from the `Mutation` trait to `ColdMutation<P>` (`ReferenceDiff` equals the generated `Diff`, `into_parts()` unchanged), so the tests need `use protocol::ColdMutation;` in scope; `pack_json::parse` returns `Value`, and the current decode path from JSON text is `semio_framework_pack_json::from_json_str::<T>(text, JsonMemberPolicy::Reject)` which returns `T` directly (FromValue input is the `DslValue` of the macro). Affected files: 7 test files with `mutation.diff(&base).into_parts().0` (process3d, presentation, generation3d, generation2d and three more) and 3 with `historical literal decodes` (space/home, space/space, generation2d). Fix by hand after the pass, then re-run those leaves with grid3d (and grid2d once GRF2 lands the fill tick).
(6) vcs leaf: its xlsx dependency had two decode_pack_from_source in one impl (a real non-generic dyn decoder plus my generated stub; the only duplicate in the sweep set). The real decoder is now generic and the stub is gone; re-run vcs after the pass.
