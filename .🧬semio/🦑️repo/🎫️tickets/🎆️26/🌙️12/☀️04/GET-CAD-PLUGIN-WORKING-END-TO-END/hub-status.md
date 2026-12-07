# Hub CAD end-to-end status (2026-12-04)

## Findings
- `repo show projects` refuses a whole-workspace read on this machine (no sealed graph); `repo show project <name>` and `repo test-file` work.
- `🌎️hub/🧪️tests/🔐️cad-root-ingress` holds only a schema (`🧬️schema/🔣️.json`); it has no test file and no referrer. Nothing to run.
- The live CAD root e2e `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` is skipped unless `HUB_E2E=1` and `HUB_CAD_ROOT_E2E=1`. It needs a release hub build, a published isolated trusted catalog and the live release-storage gate (`🌎️hub/🧪️testing/🎛️run/🚪️acceptance`, `repo ./📜️script.ts test authenticated-cad`). It covers creation, two-author open plans, socket grants, a B socket drop and reload. It sends no CAD edit commands, so convergence of CAD edits is not asserted there.
- Machine is capacity starved (load 8 to 13, 2 GB floor); every `repo` job waits minutes in the capacity and scheduler queues.

## Commands and results
| Command | Result |
|---|---|
| `repo test-file -- 🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🧪️tests/🟦️.ts` | green, 4 pass, 0 fail |
| `repo test-file -- 🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🔬️runtime-groups.test.ts` | green, 2 pass, 0 fail |
| `repo run @semio-tech/cad-plugin:test` (cargo `semio-hub-cad`: surface, assembly) | see Pending |
| `repo run @semio-tech/stdio-cad-plugin:test` | see Pending |

## Gap closing (coordinator follow-up)
| Change | Path | Result |
|---|---|---|
| New ingress test: schema validation of the JSON cases, completion-marker law against a SQL oracle, project grammar against the test-file policy pattern | `🌎️hub/🧪️tests/🔐️cad-root-ingress/🧪️tests/🟦️.ts` and `🔣️.json` | `repo test-file`: 3 pass, 0 fail |
| New pure law `cadEventsConvergedV1` (reconnected author sees every committed event once and in commit order) plus 6 language-agnostic JSON cases (schema extended) with SQL oracle | `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🧬️convergence/🟦️.ts`, `🧪️tests/🟦️.ts`, `🧪️tests/🔣️.json`, `🧪️tests/🧬️.json` | `repo test-file`: 5 pass, 0 fail |
| Live e2e extended behind `HUB_E2E=1` `HUB_CAD_ROOT_E2E=1`: A commits CAD edit 1 and B sees it, B drops, A commits edits 2 and 3 without blocking, B re-plans with the same actor, reconnects, catches up (checked with `cadEventsConvergedV1`), B commits and A observes it under B's actor | `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` | not run (release build gate); typecheck requested |
| New non-live in-process hub law `two_authors_converge_by_events_after_a_short_connection_drop` (real sockets, two authors, drop, catch-up under the hub origin in commit order, B edit seen by A, frontier commit_seq 4) | `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs`, included from `🔬️unit/🦀️.rs` | two runs (snapshots 927295394fa8-era and 9b977f6e9587) failed identically in the Native Cargo owner preparation (`🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/🛠️prepare/📜️script.ts` calling `runStdioPreparationV1` in `🗄️stdio/🧩️composition/🛠️prepare/🟦️.ts`), before the test compiled; the real message is elided in the log. Concurrent agents are editing the stdio composition (BIM, catalog, many Cargo.toml). Diagnosis run: `repo run @semio-tech/stdio-preparation:prepare-owner-stdio-cad`, log `🗑️generated/stdio-prep.txt`. Test not yet verified; typecheck of the live e2e (`🗑️generated/tc.txt`) also not yet answered |

The in-process law uses the hub's generic `db.pathmap.v1` diff, because the in-process hub registers no CAD plugin component. The CAD-specific diff path needs the live e2e.

Tooling: the `snapshotEditHealthScopeV1` export is present again in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts` (the other agent fixed it within minutes); no change needed from me.

## Fixes
No production code needed fixing so far; the new tests passed on first run where they could run.

## Pending / remaining
- `repo run @semio-tech/cad-plugin:test` (cargo `semio-hub-cad`) and `repo run @semio-tech/stdio-cad-plugin:test` were started at about 22:05 and still sat in `door.script` after 67 minutes: they queue behind other agents' CAD cargo jobs (`semio-s-artifact-cad-cad-interaction`, 1 h) in the cargo ingress and scheduler, so no result exists yet. Logs: `🗑️generated/hub-cad-plugin-test.txt`, `🗑️generated/hub-stdio-cad-test.txt` (processes may still be running; read their tails for the verdict).
- Not run: the live CAD root e2e (needs HUB_E2E=1 HUB_CAD_ROOT_E2E=1, release hub build and the live acceptance gate) and the dev variants `@semio-tech/cad-js:test`, `@semio-tech/s-cad-composition-rs:test` (owned by the concurrent CAD Rust/TS agents; the repo tooling itself broke mid-run with `Export named 'snapshotEditHealthScopeV1' not found` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`, another agent's edit).
- Gap: no hub test sends CAD edit commands from two clients, so convergence after a socket drop is untested; the e2e only proves a B socket can close and reopen under the same actor with the same checkpoint. A follow-up should extend the e2e with an event-sourced edit from A observed by B after reconnect.


## Follow-up round 2 (CAD-specific convergence, cargo blocker)
### Cargo owner preparation failure
- The elided error came from `preparationDiagnosticV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🩺️diagnostic/🟦️.ts`): without a recognised first-error line it kept only the head and tail of the child output, so the real message in the middle was lost. Fix: the first-error pattern now also matches any `*Error|*Failure|*Refusal|*Violation|*Fault:` class line, and the no-match fallback keeps head, middle and tail.
- Running the underlying step directly against the live tree (`prepareStdioComposition` for owner `stdio-cad`, probe `🐍️stdio-prepare-probe.mjs` in the ticket folder) succeeded (contributions=38 apps=180 receipts=35), so the failure was not a defect of the stdio composition in the live tree: both failing runs read a snapshot taken while other agents had broken edits in flight. A rerun from a later snapshot passed the preparation and compiled 33 units.
- That rerun then failed in `semio-framework-value-retained-clone` (`E0432 unresolved import RetainedCloneSourceAdmissionBirth`), again a snapshot taken mid-edit by another agent; the live `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs` exports it. Reran on a fresh snapshot.
- Stale hub runs started with `repo run @semio-tech/*-cad-plugin:test` sat 2.5 h in the graph/scheduler queue; I stopped them and use `repo test-file -- <rs file>` (maps to `repo cargo ... test -p <crate>`) for the hub crates instead.

### CAD-specific convergence
- New cargo law `cad_editors_converge_after_a_short_connection_drop` in `🌎️hub/🧩️compositions/📐️cad/🧪️tests/🔬️convergence/🦀️.rs` (included from `🌎️hub/🧩️compositions/📐️cad/🦀️.rs`): two real CAD editor apps; A commits two real CAD `addObject` edits while B is away; B reconnects, loads A's composed archive, and both CAD snapshots (member identities, owners, exact bytes) must be equal; B then edits and diverges again. This is archive-based catch-up, not envelope replay.
- Not done: sending a `CadMutation` (`CreateShapeModel`, `MoveReference`) as an envelope through the hub socket in the live e2e and in the bin-unit law. The CAD diff is a binary pack of `CadDiff` that only Rust encodes; the TypeScript side has no envelope builder. It needs a Rust generated golden fixture of the encoded envelope bytes (schema-first) that the TS e2e and the Rust law both read. Codec entry points exist (`artifact_codec_table` `apply_ops` / `replay_envelopes` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs`) but refuse a borrowed caller, so they need an original retained reduction operation.

### Current state of the cargo runs
`repo test-file` over the four hub Rust test files (cad surface, cad convergence, stdio-cad registered surfaces, bin-unit \`cad-convergence-laws\`) is queued at scheduler position 6 behind other agents' cargo work (machine admission: about -4 GB spare, 5 waiting). Log: \`🗑️generated/cargo-hub3.txt\` (ends with \`exit N\`). Until it finishes, none of the hub cargo tests is verified green, and the new convergence laws have never compiled; expect possible compile fixes in the two new law files.

## Round 3: shared CAD envelope fixture (schema-first, regenerable, drift-checked)
Fixture: `🌎️hub/🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json` (to be materialised by the first generator run, see Pending). Shape: `baseSnapshot` plus its sha256, and 4 envelopes (forward `CreateShapeModel`, forward `MoveReference`, then the inverse of the move and the inverse of the create), each with the decoded `mutation` JSON, `diffSchema` `cad.cad.operation` plus `diffBase64` (exact `OpBinary::encode_op` bytes), `inverseSchema` `cad.cad.operation.inverse` plus `inverseBase64` (`encode_ops_vec` of the inverse ops), and `snapshotSha256After`; `afterForwardSha256` and `finalSha256` (equals the base hash, the inverses restore it).

| Piece | Path | Role |
|---|---|---|
| Generator and drift test `the_hub_envelope_fixture_has_no_drift`, replica test `two_replicas_replay_the_fixture_bytes_to_the_same_snapshot_hash` | `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (dev-dep `semio-framework-hash` added to its `Cargo.toml` and `Cargo.lock`) | `SEMIO_FIXTURE_REGENERATE=1` rewrites the file; `=print` fails with the rendered text (runs on a snapshot lane cannot write the live tree); without it the committed file must equal the generated one. Replica A folds all bytes, replica B folds one, drops, folds the rest; both must reach every `snapshotSha256After` and the final base hash |
| Hub law `two_authors_exchange_the_cad_fixture_envelopes_byte_exact_across_a_drop` | `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs` | A sends the exact fixture bytes through the hub socket, B drops and reconnects, B must receive the 4 envelopes byte-exact in commit order, frontier `commit_seq` 4 |
| Live e2e | `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` (env gated) | sends the same bytes (base64 decoded) over real sockets, checks B's reconnect catch-up byte-exact and via `cadEventsConvergedV1` |
| TS fixture test | `.../📐️cad-authenticated-root/🧪️tests/🟦️.ts` | Ajv schema, base64 round trip, closed hash chain (`repo test-file`) |

Limit: the hub and the TS e2e hold no CAD engine, so they prove byte-exact event delivery and order; the snapshot hash equality of the two replicas is proven in the Rust crate that owns `CadMutation`, from the very same bytes.

### Round 4 run log (fixture generation)
- Two generator runs were cancelled by SIGTERM (session change), one hub cargo run failed to compile on a transient duplicate `CadPrimitiveHash` import in the inferences crate (another agent's mid-edit; live source is fixed).
- The macOS-correct relaunch (`nohup sh -c ... &`, no `setsid`) ran as `fixture-gen4`: `NOT RUN (capacity)`, no memory grant within the 900 s bound (host had ~80 MB free). This is a retry-later outcome, not a test failure. Relaunched as `fixture-gen5`.
- The drift test now panics with the rendered fixture between `FIXTURE-BEGIN` and `FIXTURE-END` when the committed file is missing, because lane runs cannot write the live tree and the `SEMIO_FIXTURE_REGENERATE` variable did not reach the lane. The fixture JSON is still not materialised; no test result of the round 4 code exists yet.
- `fixture-gen5` (relaunch): FAILED with `Cargo test preparation deadline exhausted` after 7201 s of the 8100 s running budget (424 s capacity wait, cold ~840-unit build on a host with ~80 MB free). Not a code failure; no test executed. Earlier attempt `fixture-gen` (before the drift-test rewrite) compiled and ran in 4438 s: 111 passed, 1 failed (the missing fixture file), which is the only evidence for the round 4 Rust code so far.
- Remaining, in order: (1) rerun the mutations crate test when the host has memory or a warm lane; (2) copy the text between `FIXTURE-BEGIN` and `FIXTURE-END` from the log into the fixture path; (3) rerun it (drift test and two-replica hash test must pass); (4) `repo test-file` the TS fixture test; (5) hub cargo laws (`semio-hub-cad` convergence, stdio-cad registered surfaces, bin-unit `cad-convergence-laws`); (6) the live e2e needs the release hub build and acceptance gate (`HUB_E2E=1`, `HUB_CAD_ROOT_E2E=1`).

## Round 5 (fixture, deadline policy, static review)
| Item | Result |
|---|---|
| Golden fixture `🌎️hub/🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json` | Materialised from the generator's own in-lane output (valid JSON, 4 envelopes: forward create, forward move, inverse move, inverse create). Hashes differ at every step (base, created, moved, created, base); the final equals the base by design (full undo). Rust replica test and TS fixture test now also assert that the forward envelopes change the snapshot. |
| TS hub tests (`bun test` direct) | `🔐️cad-root-ingress` 3 pass; `cad-authenticated-root` unit 6 pass (0 fail). |
| Cargo deadline policy | `cargoTestDeadlineV1` renews the preparation window on each `compiler-artifact` event up to `CARGO_PREPARATION_CEILING_FACTOR_V1` (4x) times the window; the run budget and command elapsed bound use the ceiling. `cargo-phases.test.ts`: 7 pass incl. new progress/stall/ceiling test. `⏱️running-budget` expectation updated to the ceiling. Remaining failures of the `🧪️tests/🟦️.ts` suite under bare bun were scheduler cancellations (`test-file.run.cancelled`) on the starved host. |
| Native cargo fallback | Refused by design: the compiler ingress requires the repo launcher and a shared store (`repo cargo --help`: never a private target directory). Not bypassed. |
| Hub cargo laws | Not run: the host memory warden killed three `repo cargo` runs (exit 137, level danger). By coordinator decision the artifact workspace run (`test --no-fail-fast`, includes the mutations drift and replica tests) goes first; hub laws run after it. |
| Static review of `cad-convergence-laws` | Helpers, `MutationEnvelope` fields, `hub_source` and ack/outcome types match their definitions. The hub treats a non-pathmap diff schema as opaque (`diff_entries` returns no entries instead of an error), so `cad.cad.operation` bytes are admitted and relayed unchanged on the generic test document. |
| Still open | Rust drift/replica tests and hub laws unverified; live e2e needs the release hub and acceptance gate. |

### Round 5b: stdio-cad TS side and `semio-hub-cad` convergence static review
- stdio-cad TS: the only TS test is `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🔬️runtime-groups.test.ts`; bun run: 2 pass, 158 expect calls. The `registered-surfaces` test is Rust (`🗂️registered-surfaces/🦀️.rs`); the hub CAD composition (`🌎️hub/🧩️compositions/📐️cad/🧪️tests`) has only Rust tests (assembly, surface, convergence), no TS.
- `🔬️convergence/🦀️.rs` read against its dependencies: `admit_document_archive_load` (sync, `Result`), `settle_document_archive_load` (async, takes `fixture_identity()`), `dispatch_original_fixture_command` (same argument shape as the existing `history-and-convergence` law), `PluginApp::document_archive`, `semio_plugin::PluginApp` export, `DocumentArchivePack.members` entries with `reference`/`owner`/`envelope_pack` (derives `PartialEq`), `addObject` action (`AddObject.typology` is optional, so `None` args are valid), dev-dependencies present. No compile issue found statically; unverified by a compile.
- Waiting for the Rust agent's artifact test results before running the hub cargo laws.

## Round 4 (2026-12-06, verification pass; interim, see final lines)
| Command | Result |
|---|---|
| `repo test-file -- 🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🧪️tests/🟦️.ts` | green, 6 pass, 0 fail (includes fixture schema, base64 round trip, hash chain, convergence law cases) |
| `repo test-file -- 🌎️hub/🧪️tests/🔐️cad-root-ingress/🧪️tests/🟦️.ts` | green, 3 pass, 0 fail |
| `repo test-file -- .../📐️cad-authenticated-root/🧬️convergence/🟦️.ts` | exit 2, 0 run: it is the law module, not a test file; its law is exercised by the `🧪️tests/🟦️.ts` run above |
| Fixture `🌎️hub/🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json` | present (4766 bytes, materialised in round 5); drift and replica Rust tests queued (below) |
| `repo test-file -- <mutations 🔬️unit/🦀️.rs>` (drift + replica) | started, cold build under capacity starvation (load 8 to 17, memory floor), logs `🗑️generated/r6-mutations.txt` |
| `repo test-file` hub laws: cad `🔬️convergence`, bin-unit `📐️cad-convergence-laws`, stdio-cad `🧪️tests/🗂️registered-surfaces` (script `run-hub-cad-round6.sh`) | started sequentially, log `🗑️generated/r6-hub.txt` |
| `repo typecheck -- 🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` | waited over 2800 s for a 4 GB capacity grant, log `🗑️generated/r6-tc.txt` |
| Live e2e `repo ./📜️script.ts test authenticated-cad` | not run: needs a release hub build plus the live acceptance gate, which cannot be admitted on this host (0 to 2 GB spare of the 2 GB floor, the cold dev cargo build alone takes over 1 h) |

### Round 4 final state (2026-12-06)
- GREEN: the fixture generator crate run `repo test-file -- <mutations 🔬️unit/🦀️.rs>`: 1 file passed, 112 pass, 0 fail in 6961 s (includes `the_hub_envelope_fixture_has_no_drift` against the committed `🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json` and the two-replica hash test). The committed fixture equals the generated output; no regeneration needed.
- GREEN TS: cad-authenticated-root `🧪️tests/🟦️.ts` 6 pass (covers the `🧬️convergence` law, which is a module and not a test file: `test-file` exit 2 on it), cad-root-ingress `🧪️tests/🟦️.ts` 3 pass.
- NOT VERIFIED (infrastructure, no code failure observed):
  - Hub CAD convergence law (`🔬️convergence/🦀️.rs`): first run waited 840 s for a 7355 MB `semio_hub_cad` compile unit grant (grant 1673 MB) and was then SIGTERM-cancelled by another agent's `pkill -f "repo test-file"` (coordinator notice). Rerun in `🗑️generated/r6-hub2.txt`, together with registered-surfaces, bin-unit `cad-convergence-laws`, surface and assembly (one `repo test-file` call), still waiting for memory at the time of writing.
  - bin-unit `cad-convergence-laws`: run 2 failed in `cargo:owner-preparation` (exit 1, message elided again in the log; the run fell back to the live tree because `snapshot-base-lock-busy`). The direct probe `🐍️stdio-prepare-probe.mjs` afterwards succeeded (contributions=38 apps=180 receipts=35), so it is a transient mid-edit state; included in the rerun above.
  - stdio-cad registered surfaces: my script had a wrong path (no `🧪️tests/` segment, exit 2, "No such file"); fixed in `run-hub-cad-round6.sh` and included in the rerun.
  - Typecheck of the live e2e: run 1 failed in `@semio-tech/framework-actor-rs:typegen` on a mid-edit snapshot; run 2 was killed by the pkill; run 3 (`🗑️generated/r6-tc3.txt`) waits for a 4 GB capacity grant.
- Live authenticated e2e: not run (release hub build plus acceptance gate cannot be admitted with 0 to 2 GB spare above the floor and units of 7 GB).
- Fixes this round: none to production code; only the path in `run-hub-cad-round6.sh`.

### Round 4 continuation (2026-12-06 09:05)
- `repo test-file --remote-only` on the 5 hub Rust files: 0 passed, 5 failed in 36 s, all `ran HERE ... no-idle-machine: No compatible worker` (fleet infrastructure fault, no test executed). `🗑️generated/r6-remote.txt`.
- Local batch `🗑️generated/r6-hub2.txt` (registered-surfaces, cad-convergence-laws, cad convergence, surface, assembly in one `repo test-file`): compiled for over 5000 s, then the log went silent at 08:47 (file size frozen at 29580040 bytes, last line `still checking managed tools rust`), process 99085/99087 still alive at 09:01. No verdict yet.
- Typecheck of the live e2e `🗑️generated/r6-tc3.txt`: still queued behind capacity (a worker is held by the host). No verdict yet.
- The owner-preparation failure did not recur in this batch up to the stall, so there was no elided message to root-cause; the probe `🐍️stdio-prepare-probe.mjs` passes on the live tree.
- To finish: read the `passed`/`FAILED`/`exit` lines at the end of `r6-hub2.txt` and `r6-tc3.txt` once they appear; rerun with `repo test-file -- <files>` if killed.
