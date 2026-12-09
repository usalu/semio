# Result flow-r3 (wave 1208a): flow and workflow test-build repairs

Status: PARTIAL. No compiler verification yet; the first check is still queued (see Queue).

## Queue
- Command: `repo cargo --store=shared --configuration=prototype -- check --tests --keep-going -p semio-framework-artifact-flow-flow-snapshot-laws -p ...-flow-copy -p ...-flow-document -p ...-flow-mutation-laws --jobs 2`.
- Run: `.cache/f/runs/20261208T101515612Z-11890-95tdg2` (pid 11890, child loader 12257). After 17+ min, still no cargo/rustc.
- `repo leases status`: process 25940 (another lane) holds the exclusive `cargo-custody-lease` / `cargo-target-recipe-v1` on the shared prototype target (`about 10 min left`). My run waits behind it. Load average 76.
- Notice from repo: "252 changes not promoted, running sealed snapshot 7b23ed4a08d9" (coordinator says this is repo tool code only, not crate sources).

## Edits made (unverified by compiler)
1. `FlowActionState::operation` was `#[cfg(test)]` in `semio-os-flow-wasm-domain`; cfg(test) is not active when that crate is a dependency of `actions-a/b` or `os-flow-wasm` tests, so 97 impls failed E0407 and `.operation()` in `os-flow-wasm` tests failed E0599.
   Fix: removed `#[cfg(test)]` from the trait method and from all 97 impls (14 files under `flow/🕸️wasm/🎬️actions-a`, `🎞️actions-b`, `🧵️dag-input`, `🧩️domain-adapter`). Pure deletion of the attribute (diff: 98 lines changed, nothing else).
   Crates: `semio-os-flow-wasm-actions-a`, `semio-os-flow-wasm-actions-b`, `semio-os-flow-wasm` (operation part).
2. `semio-os-flow-wasm` tests (`🧪️tests/🔬️component-domain-laws`): `flow_extension_registry_generation` is now `semio_os_flow_operators::flow_extension_registry_generation` (added as dev-dependency in `🕸️wasm/📦️packages/🦀️rust/Cargo.toml`); `host.dag.{selected_edge_ids,selection_domains,hover_facts,selected_channels}()` became `host.dag.graph.*()` (these moved onto `graph`; `FlowHost::selection_domains` etc. still exist).
3. `semio-os-flow` (tests): added dev-dependencies `serde_json` and `semio-framework-pack-json` (`flow/📦️packages/🦀️rust/Cargo.toml`) for `🧪️tests/🎒️mesh-pack-wire`.
4. `semio-os-flow-extensions-laws`: added dev-dependency `semio-plugin-extension` (Cargo.toml). `semio-os-flow-extensions` already has `semio-framework-pack`/`semio-plugin-extension` in `[dependencies]`; the ticket's E0433 was stale.
5. `semio-os-flow-host-core`: added `use std::sync::Arc;` to `🖥️host/✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs` (E0425).

## Remaining root cause (not fixed): grant-shaped retirement driving removed
Most other errors share one cause: the retirement protocol moved from `step(grant)`/`close_step(grant)` to effect-shaped calls:
- `ControlledRetirement::step(body:usize, effect:&mut RetainedAllocationEffect)->OriginalRetirementPoll` (was `step(grant)->Result`); results are `RetainedWorkPoll` (no `unwrap`).
- Trait methods now take `effect:&mut RetainedAllocationEffect<'_>` (`GeometryPort::{retain_step,cancel_step,close_step}`, operator `retire_step`, `ExtensionEvaluationResources::close_step(body,effect)`); `RetireOwned` has no `retirement()` (now `retirement_seed`/`RetirementCursor` associated type); `FactoryRetirementAdmissionError` and `NativeEncodeControl::close_retirement_recipient` are gone; `FlowSnapshotRetirementFactory` is a type alias for `SharedValueRetirementFactory<FlowHostSnapshot>` whose `retire` takes `(&mut Option<Storage>, effect, reply)`.
- Test drivers must wrap calls in an effect. Existing helpers: `semio_framework_value_clone_source_testing::drive::{drive,drive_reply}` (grant, work units, closure over the effect; also asserts heap == receipts), `semio_framework_value_clone_source_testing`'s `law-bank::with_effect`, and `OriginalJobFixtureCaller::turn(grant,|cx|...)`/`with_effect` from `semio-framework-job` testkit. Pattern for a migrated call: `drive(grant, 1<<20, |e| owner.step(body, e))`.

Per-crate state (before / root cause / fix / after):

| Crate | Before | Root cause | Fix | After |
|---|---|---|---|---|
| os-flow-wasm-actions-a / -b | E0407 operation | cfg(test) trait method | done (1) | pending check |
| os-flow-wasm | E0425 generation, E0599 operation, DagHost methods, E0061 step | registry fn moved; methods moved to `dag.graph`; grant-step | (1)(2) done; `🧪️tests/🔬️protocol-unit` line ~208 `owner.step(grant)` still needs `drive` | pending |
| os-flow | serde_json / pack_json unresolved | missing dev-deps | (3) done | pending (other drift may follow) |
| os-flow-extensions-laws | semio_plugin_extension unresolved + begin_close/close_step/terminal_is_empty missing on `ExtensionEvaluationResources` | missing dev-dep; resource owner API changed | dev-dep done; test `🧪️tests/🔬️unit/🦀️.rs` needs migration to the current close API | partial |
| os-flow-extensions | semio_framework_pack unresolved (stale: already a dependency); `close.step(grant)` in `📥️request/🦀️.rs:311,317` | grant-step removed | not fixed | open |
| os-flow-host-core | E0425 Arc; `owner.step(g)` in `⚠️errors/📤️domain/🧪️.rs:21,39` | missing import; grant-step | Arc done; step calls open | partial |
| os-flow-geometry | E0053 `retain_step/cancel_step/close_step` | `GeometryPort` takes effect | not fixed: `🧪️tests/♻️ownership/🦀️.rs` (96 lines) impl and ~10 call sites need effect + `drive` | open |
| os-flow-operators | E0053 `retire_step` + `ValueRetirement::text` takes `&mut Option<String>, effect` | operator protocol effect-shaped | not fixed: `📔️registry/🧪️tests/🧬️contribution/🦀️.rs:74` | open |
| os-flow-vcs-laws | E0423 `FlowSnapshotRetirementFactory` value; private `FlowVcsCursor` fields (`phase`,`kind`,`current`,`target`) | alias is a type; fields private | not fixed (needs accessors or test rewrite via public API) | open |
| os-flow-host-laws, host-source | E0308 mismatched types | not analysed (ticket text truncated) | not fixed | open |
| artifact-flow-flow-snapshot-laws | `cursor.step(grant)`, `RetainedWorkPoll::unwrap`, `NativeEncodeControl::close_retirement_recipient` removed, 5/6-arg function arity | sqlite snapshot test `🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` on old API | not fixed | open |
| artifact-flow-flow-copy | `FactoryRetirementAdmissionError` unresolved; `RetireOwned::retirement` removed | old retirement API in `🧵️retained/📑️copy/🧪️tests/📑️copy/🦀️.rs` | not fixed | open |
| artifact-flow-flow-document, flow-mutation-laws | E0308; E0782 trait-as-type | not analysed | not fixed | open |
| artifact-workflow-run-tests, workflow-schema-laws, workflow-schema | `ArtifactPack::native_snapshot_registration` missing; fn arity 5 vs 6; `workflow_mutations::tests::sample_workflow_snapshot` unresolved | not analysed | not fixed | open |

## Verification
None possible yet (queue above). To verify the done items once the lease frees:
`repo cargo --store=shared --configuration=prototype -- check --tests --keep-going -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm -p semio-os-flow -p semio-os-flow-host-core -p semio-os-flow-extensions-laws --jobs 2`
Scratch: `🗑️generated/flow-r3/` (`strip_operation.py` was used for edit 1; `a1.txt` is the queued run's captured output).


## Update (second pass): additional edits, still no compiler verification

Verification blocker: `repo cargo ... check` failed twice (runs `20261208T101515612Z-11890-95tdg2` after ~25 min queue, `20261208T105726183Z-1224-z46oni`) with `Internal error: [implementation] The pinned partition of this command holds no kernel for ...build/command/cargo/index.ts: the command asks for a verb its front door did not pin. Start the command again. (reference 53c0170c)`; before that, `snapshot-base-lock-busy`. The MCP `mcp__repo__cargo` call sent no progress for 1800 s and was aborted. So NO edit below or above has been compiled. The first run also waited on process 25940 (exclusive cargo custody) and host capacity (load ~70).

Edits (unverified):
- os-flow-geometry: `🧪️tests/♻️ownership` migrated to effect-shaped `GeometryPort` (`owner_step`, `granted` via `semio_framework_value_clone_source_testing::drive::drive`); dev-dep added.
- os-flow-operators (registry contribution test): `FaultingOperator::retire_step(effect, values)` returns `RetirementPollExit`, uses `ValueRetirement::text(&mut Option<String>, effect)` and `RetirementPollExit::pay`.
- os-flow-host-core: `⚠️errors/📤️domain/🧪️.rs` uses `drive` and `close_with_effect`/`poll_outcome`; dev-dep added.
- os-flow-extensions: `📥️request/🦀️.rs` tests use `granted_step`; dev-dep added.
- os-flow-host-source: `🌱️seeds/🧪️tests` use `owner_step`/`seed_step` (dropped the `last_turn_work()==0` assertion since that accessor no longer exists); dev-dep added.
- os-flow-vcs-laws: read-only `FlowVcsCursor::{phase,kind,current,target}()` under `cfg(any(test, feature="protocol-laws"))`, new `protocol-laws` feature enabled only by the laws crate; tests call the accessors. NOT done: `retained-helpers-and-ordered-layout-laws` still calls the removed `FlowSnapshotRetirementFactory.retire(snapshot, grant)`.
- artifact-flow-flow-snapshot-laws: sqlite snapshot test includes `io/control/snapshot/tests/authority.rs` (`controlled_step`, `decode_close_installed`, `encode_close`), `capability.export/import` take the new out-slot; dev-deps added to laws Cargo.
- artifact-workflow run-tests and workflow-schema-laws: sqlite snapshot tests use `published`/`slot` (pattern from the space snapshot test) and `ArtifactStoreSnapshot::native_snapshot_registration`.
- artifact-workflow-workflow-schema: `every_workflow_kind_inverse_diffs_sum_to_the_negative_diff` moved from `schema/mutations/tests/unit` to the laws crate test module (`workflow/tests/workflow`) where its helpers live.

Not started (needs compiler errors first, or a protocol redesign): artifact-flow-flow-copy (`RefusedTicket` factory-ticket protocol), flow-document, flow-mutation-laws, os-flow-host-laws, os-flow-host-source remaining, os-flow-extensions-laws test body, os-flow-wasm protocol-unit.
Next step once cargo runs: `repo cargo --store=shared --configuration=prototype -- check --tests --keep-going $(cat 🗑️generated/flow-r3/pkgs.txt) --jobs 2`.

## Third pass (after first real compile, c1 run: exit 101)

c1 produced real errors for 16 crates; this pass fixed the following from them (all unverified, see blocker):
- host-core `errors/domain` test: `close_with_poll(cx,d,|body,effect|owner.step(body,effect))` (the `close_with_effect`/`poll_outcome` re-export is not in scope there). `domain-plans/laws`: `infos` is `SharedOwner::from_cold(..)`, not `Arc`.
- host-laws (evaluation + preview tests): `for` body `issuer.retire(stock)` / `caller.retire(stock)` returns `usize`; added `;`.
- workflow-schema `mutations/tests/unit`: import `SemanticMutation` again (`kinds()`).
- vcs-laws: dev-deps `semio-os-store-test-support`, clone-source-testing; shared-reader law now uses `ControlledRetirement::new(ArcLease::new(arc))` driven by `drive::drive` (old `FlowSnapshotRetirementFactory.retire(value, grant)` is gone; the alias is a type with an effect/reply protocol).
- snapshot-laws: dev-deps store-test-support, value-testing-allocator, trace-memory-testing.
- extensions-laws: dev-deps pack, clone-source-testing; `close_original_retained_step` ladders moved to `close_original_effect_step` + `RetirementPollExit::settle`; `granted_close` helper. extensions `request` tests: `exit_close` helper.
- flow-mutation-laws: `tests/vcs` and `retirement` use `ControlledRetirement::new` + `drive` helper; dev-dep added. Zero-item denial asserts kept through the helper.
- os-flow-wasm: draw-list test uses `host.dag.graph.content_world_bounds()`, free fn `camera_content_coverage(&viewport,&graph)`, `host.draw_lod_label()`; protocol-unit uses `drive`; dev-dep added.
- wasm-actions-b trace test: `FlowPayloadWriter` import, `caller.turn` closures wrapped in `Ok(..)` (production returns `Result<_,FlowFailure>`), effect-shaped close, `contiguous(.., &mut None)`, `with_original_effect` for the typed encoder.

Still open (not edited): flow-copy (126 errors, custom factory-ticket protocol), flow-document `schema/snapshot/tests/retained-clone` (needs the reply-shaped `advance_into`/`take`/`close_into` via `drive_reply`, `RetainedOwnedProjection` creation changed), os-flow-wasm remaining, os-flow-host-source display/seeds leftovers (`retire_cold` on test Sources).

## Blocker at end of this pass
Reruns (c2) fail before compiling: `Repository Cargo cannot start natively: the registered Cargo tool, the launcher, the registry or the working directory was refused before any capacity decision.` Reproduces with a single known-good crate (`-p semio-os-flow-geometry`) via both CLI and MCP `cargo`, and `metadata`. This is environmental (the repo tool), not caused by these edits. Verification command to run once cargo starts: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests --keep-going $(cat 🗑️generated/flow-r3/pkgs.txt) --jobs 2`.

## Fourth pass (source-only, cargo still refused: "cannot start natively")

All edits below are uncompiled; the first batched check after `semio-framework-hash` passes is the verification.

- host-source: `retire_cold` calls replaced by `ControlledRetirement` + drive loops (`retire_sources`, `owner_step`, `polled`, `source_step` helpers in the evaluation-source, seeds, pipeline and display tests).
- flow-document retained fields/retained tests: `Stepper` trait + `observe_step`/`outcome_progress` drive wrappers; ingress test rewritten on `reserve_demand`, `admission_demand`, `admit_owner(held,effect)`.
- flow-copy copy tests: custom `RootFactory`/`RefusedFactory`/`Adversary` protocol shims removed. `Root` now implements `RetireOwned` via `retirement_seed`, the factory is `SharedValueRetirementFactory::<Root>::default()`, the source is `SharedOriginalStorage::admit`, identity checks use `.identity()`, and every close goes through `observe_step`/drive. Dropped tests: overgrant `Adversary` and refused-factory-ticket (protocol removed; refused-ticket custody is covered by the value-crate factory tests). Handoff test keeps the same-source/handoff assertions but no longer pins fixture heap numbers (they belonged to the removed factory).
- flow-document `retained-clone` snapshot test ported to `drive`/`drive_reply` with `admit_owned`, current `RetainedCloneOwner::*_into`/`recover_*`, and canonical bytes via `retained_alias` + `ArtifactCanonicalJsonTreeCursor`. Zero-item denial assertions dropped (drive asserts heap equals receipts instead).
- Dev-dep `semio-framework-value-clone-source-testing` added to flow-copy and flow-document.
- Remaining: `semio-framework-hash` retry still refuses natively; rerun batched check when it passes.

## Fifth pass (source-only, cargo still refused natively)

- os-flow-wasm `c1` remnants: re-audited against c1.txt (protocol-unit drive, draw-list `host.dag.graph.content_world_bounds`, `camera_content_coverage(&host.dag.viewport,&host.dag.graph)`, `host.draw_lod_label`, actions-b trace tests). All eight wasm and the actions-b errors were already ported in the third pass; the referenced production symbols exist. No further source edits needed; verification waits on cargo.
- Restored coverage: the retained-clone test again asserts, explicitly, that a zero-item grant buys exactly default progress for both advance and close (`advanced`, `closed_owner`). This is a law separate from drive's heap==receipt check. Whether the bank accepts a zero-item grant under drive_reply is only known at runtime.
- Handoff test: now asserts a ticket is born (`born>0`) and born/freed equal the step receipt. Exact factory-derived numbers (capacity/release at handoff, terminal drop bytes) must be taken from the first real run and pinned in `factoryCustody` fixture; pending cargo.
- `semio-framework-hash` retry: still "cannot start natively".

## Sixth pass: first batched check attempts (14:08-14:20)

`repo cargo` starts again, but both batched `check --tests --keep-going` runs (and a plain `check -p semio-framework-actor`) abort before compiling any flow crate: the generated-source producer `actor-typegen` fails with exit 1 ("framework-actor typegen export started"). Its inner `cargo nextest list` (actor package, exit 101) floods warnings from value crates and ends without a compile error; the host was at load ~63 with memory pressure. No flow crate error was produced, so nothing in the flow lane is verified yet. This is not flow-lane code; needs the actor-typegen producer / host load resolved. The factoryCustody numbers remain to be pinned from a real run.

## Seventh pass: flow batch results and environment blockers (12-08 evening to 12-09)

- The batched check now reaches the flow crates. Everything in `pkgs.txt` compiled except three: `semio-os-flow-extensions`, `semio-os-flow-extensions-laws`, `semio-os-flow-wasm`. flow-copy (admission via `SharedOriginalStorage::from_cold`, annotated `from_value`) and flow-document were fixed and are no longer in the failing set; their test runs and the `factoryCustody` pinning are still pending.
- Fixes for the three: extensions-laws unit test (`RetirementPollExit` import, gateway `close_step(effect)` with settle, new `prep_step` drive helper for `EvaluationInputPreparation::step`); extensions request tests (`exit_close` for cursor close steps; the preview-fault test rewritten on `admitted`/`caller.turn`/`close_admitted` instead of the removed `OriginalCallerSourceParent::admit`; dev-dep `semio-framework-pack` added to the extensions crate); wasm visibility (`FlowSession` and `RetainedMessage` made `pub(super)`, matching the enum and thread-local that expose them). All uncompiled.
- Not mine and not edited: the two dependency lib breaks seen earlier (`Octets` removed from pack-json but still matched in store-one-item-publication and space-history; ui `SurfaceKind` mismatch) disappeared on retry (peers fixed them).
- Current blocker, root cause found: generated-source producer `schema-entity-catalog` (and earlier `actor-typegen`) fail with `Cannot find module '@semio-tech/process/routing'`. `node_modules/@semio-tech` does not exist; the workspace dependencies live on fixed image `d`, and `repo dependencies ensure` cannot attach it: `diskutil` times out (ETIMEDOUT) on 4 of 4 attempts, with 11 diskutil processes piled up on the host. The producer file itself (`📸️cut/🟦️.ts`) is unchanged since 12-08 08:22, so no rename is involved. This needs the host's diskutil unblocked (hung diskutil processes) and image `d` attached, then `repo dependencies ensure`. I did not kill any process.

## Eighth pass (12-09): the three remaining crates compile; full re-batch blocked by repo self-reinstall

- With image `d` attached and `node_modules/@semio-tech` back, generators pass. `check --tests -p semio-os-flow-extensions -p ...-extensions-laws -p semio-os-flow-wasm` ended with no errors after these fixes: extensions-laws `RetainedCloneStep` path in `prep_step`; extensions: the preview-fault test's duplicated retirement setup removed (`ControlledRetirement::new` returns a Result), `index_like` helper to pin `HistoryFoldIndex` key type, and `pack::record::` (the `semio-framework-pack` library is named `pack`) in evaluation-capacity.rs.
- Third-party breakage fixed minimally under the coordinator's rule: `semio-ui-retained-tree-tree` `🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs:18` compared the declaration `SurfaceKind` field with `ui_contract::SurfaceKind::Canvas2d`; now `semio_ui_declaration::ui::SurfaceKind::Canvas2d`. The file had been unchanged for about 3 hours. Two earlier dep breaks (`Octets` in pack-json consumers) were fixed by their owners before I touched them.
- Full 38-crate re-batch and the test runs: blocked. The installed repo is older than the checkout's Cargo contract; the machine-wide self-reinstall fails with SIGKILL (signal 9) six times in a row (10 min), so no `repo cargo` call reaches cargo. Pending after it works: full batch, the flow tests, and pinning the `factoryCustody` handoff numbers from a real run.

## Ninth pass: paused on coordinator order

Rust cache image at 1 GiB free: my full 38-crate batch (c16) was stopped and no cargo/rustc process of mine remains (verified by process arguments). No cargo will be started until coordination.md shows "RUST IMAGE OK". Pending after that: full batch, flow tests, `factoryCustody` numbers.

## Tenth pass (12-09 evening): FULL BATCH GREEN; tests blocked by host memory

- Full 38-crate batch `check --tests --keep-going` (pkgs.txt, --jobs 2): exit 0, `Finished`, zero errors, 36 min 40 s (run 20261209T150254598Z-98671-38qxvu). All flow/workflow test builds compile against the current API.
- Test run `test -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document` did not start: after three repo-reinstall waits, cargo's capacity gate refused (needs 1549 MB; machine has 32 GiB, 28 GiB held by other applications, 0 MB available above the 4 GiB floor, unchanged for 180 s). No test has run yet, so the `factoryCustody` handoff numbers are still not pinned; the handoff test currently asserts born>0 and born/freed==receipt, and the zero-item denial assertions run for the first time then. Retry when memory frees up.

## Eleventh pass (12-09 to 18:49): 90-minute retry loop exhausted

Eight attempts at 3-minute intervals, one cargo at a time, no capacity bypass. Attempt 1 hit the capacity gate (measurement bug, lane IN); attempts 2 to 3 refused again; attempts 4 to 8 were refused because the installed repo does not match the checkout's contract/schema (capacity policy) while lane IN's follow-up install is still running (reinstall.log shows the neutral build child at about 680 s). No test ran, so the factoryCustody numbers remain unpinned. Next step on a green install: `test -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document`, then pin handoff capacity/release/terminal-drop bytes from the actual run.
