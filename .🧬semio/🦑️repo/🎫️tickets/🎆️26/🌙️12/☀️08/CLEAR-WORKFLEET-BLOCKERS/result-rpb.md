# RPB result (12/11)

Scope: REPAIR groups E0782 (3), shooting serde (4), E0308 catch-all (17) and the 5 tickets without a recorded first error. No ticket closed.

Legend: GREEN-NOW = `repo cargo --store=shared --configuration=prototype -- check -p <crate> --tests` exited 0 on the current tree. FIXED = edit made by me. UNVERIFIED = edit written, build blocked by an upstream break I do not own (see Blockers).

## Table

| crate | state | note |
|---|---|---|
| semio-s-artifact-wfc-2d-mutations | FIXED, UNVERIFIED | E0782 cause: `protocol::Mutation::<S>::target` no longer exists (renamed `conflict_target`); 3 test files fixed |
| semio-s-artifact-wfc-3d-mutations | FIXED, UNVERIFIED | same fix |
| semio-s-artifact-wfc-bitmap-schema | FIXED (same `.target` call), UNVERIFIED | its recorded first error (`store` crate) is a separate ticket, not touched |
| semio-framework-artifact-flow-flow-mutation-laws | already fixed by a peer | test now uses `ControlledRetirement`; first error is stale; UNVERIFIED (flow family blocked) |
| semio-s-artifact-shooting-shooting-mut-any-2/-3, -schema, -tests-dims-sun (+ -mut-any, -mut-family, -mutations siblings) | FIXED, UNVERIFIED | root cause: `cfg_attr(test, derive(serde))` on mutation/schema types that embed config-crate types (`ShootingCamera`, `ShootingShot`, `ShootingAsset`) which are not serde under another crate's `cfg(test)`. Removed all serde cfg_attrs from `🧬️schema/🦀️.rs` and every `🧬️mutations/**/🦀️.rs` (36 files); 31 fixture tests now decode/encode mutations with `semio_framework_pack_json::{from_json_str,to_json_string}` (the same codec they already use for snapshots/diffs) |
| semio-os-kernel-db-preview | GREEN-NOW | `payload: Default::default()` (ArtifactDiff/InverseMutation payload is `CausalPayload` = PagedBytes now) |
| semio-os-kernel-db-cluster | GREEN-NOW | same payload fix + dev-dependency `semio-framework-hash` (test used it without declaring it) |
| semio-os-kernel-db-sync-laws | GREEN-NOW | payload fix (`CausalPayload::try_from_slice`), `database_sync_hello_retire_shared_text` made `pub` (testkit glob re-export cannot carry `pub(super)`), 15 hello/replay types and their fields made `pub` (testkit-only reachable) |
| semio-os-kernel-neural-engine-budgeted | GREEN-NOW | `for caller in callers{caller.retire(stock);}` (retire returns usize) |
| semio-os-services-native-paths | GREEN-NOW | fuel counter `u128::from(...)` (turn.work is u128) |
| semio-os-spr-laws-tests | GREEN-NOW | already fixed by a peer (`to_vec_owner()`), confirmed green |
| semio-os-host-workflow | FIXED (no error in runs 20261211T131014Z and T134212Z; not shown as skipped) | `ValueError ... .into()` into `NativeSnapshotFailure` at 2 sites |
| semio-plugin-tests-17 | already fixed by a peer (`u128::from(native)`), UNVERIFIED | blocked by docs-envelope |
| semio-os-run | already fixed by a peer (no error at watch/mod.rs), UNVERIFIED | blocked by host-routers (now fixed by me, see below) |
| semio-framework-artifact-flow-flow-document | already fixed by a peer (`take_output` call gone), UNVERIFIED | |
| semio-renderer-wgpu-host-plumbing | FIXED, UNVERIFIED | native-caller test: `close_original_retained_step` advance closure must return `RetainedWorkOutcome{result,work}` |
| semio-s-artifact-animate-presentation-tile-grid | FIXED, UNVERIFIED | `round_trip_config` used `diff().clone()` as a config; now `protocol::apply_diff_cold` on the diff |
| semio-s-artifact-flow-flow-unit-tests | FIXED, UNVERIFIED | connect-media-ports test: `prepare_child_one`/`close_child_original` take `&mut RetainedAllocationEffect`; new fixture helper below |
| semio-s-artifact-gis-gismap-inferences | FIXED, UNVERIFIED | `disposer.close_step(&mut store, effect)` through the helper below |
| semio-s-artifact-writer-writer-v1 | FIXED, UNVERIFIED | `ActionMeta.view_state` is `Option<Arc<ViewModel>>`; wrapped with `Arc::new` at 2 sites |
| semio-s-spatial-kernel-semio-session | FIXED, UNVERIFIED | construction test: capture close now runs inside `cx.with_original_effect(grant, ...)` |
| semio-os-flow-wasm (no first error) | GREEN-NOW | run 20261211T124202Z (another lane) exit 0; error was a rustc "type is private" from the old revision |
| semio-os-kernel-db-artifact-history (no first error) | GREEN-NOW | run 20261211T122633Z exit 0; additionally widened the two construction-registry structs to `pub(super)` |
| semio-os-mcp-tools-gateway (no first error) | NOT RE-CHECKED | blocked by `semio-os-mcp-schema` (`artifact_id_shape` missing, peer work) |
| semio-s-artifact-stdio-bcf-test-oracle, -docx-test-oracle (wasm, oracles) | NOT RE-CHECKED | separate oracles workspaces, `--target wasm32-wasip2`; same "type is private" class (`ViewpointRefRaw`, `DPath`): items private in the oracle module but used across it; not touched |

## New shared helper

`OriginalWorkFixture::with_effect(grant, |effect| ...) -> Option<R>` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/👷️work/🦀️.rs`: runs one effect-shaped retained step inside a genuine original Source turn (same shape as CAD's `run_original_effect`). RPA's grant-to-effect arity fixes can reuse it; callers call `fixture.finish()` afterwards.

## Other fix outside the table

`PluginHostError::GuestFault(Box<Fault>)` re-added to `🧬️guest-contract/🦀️.rs` (variant + Display arm). `plugin-call` router and `🔬️guest-job-failure` already used it; the contract file (rewritten 07:58) lost it, which broke `semio-plugin-host-routers` and therefore every plugin crate downstream. Verified: `semio-plugin-host-routers` compiled in run 20261211T134212Z after the change (the only remaining error of that run is docs-envelope, blocker 1).

## Blockers seen while verifying (not mine, do not look like transient)

1. `semio-plugin-instance-docs-envelope`: `maintenance-ladder` calls `RetainedPersistedDocumentHydration::from_verified_pack(initial, pack: PagedBytes, ...)` but the function takes `pack: Vec<u8>` (paged archive parent migration is half done; `document-archive-load/📥️paged-parent.rs` got its `require_current_document` argument at 13:40, this call site is the next piece). Blocks all plugin family crates (shooting, wfc, gis, writer, flow, ...).
2. `semio-os-mcp-schema`: `artifact_id_shape` not found in `🧬️schema/💡️inference-tool-schemas`.
3. `semio-ui-wgpu-paint`: `UiInputNode::idle_presentation` missing.
Until 1 lands none of the plugin-family fixes above can be proven by a build.

## Not done

- No build proof for the 12 UNVERIFIED rows (all depend on blocker 1 or on host-routers).
- E0308/E0782 first errors may hide second errors in the same crates (E.g. wgpu host-plumbing `source.close_step(cx.original_source_parent()?, cx)`); re-run the reproduce command from each ticket's compile-health.json once blocker 1 is gone.
- `✋️drag/🧪️tests/🔬️unit` in flow-editor still calls `prepare_child_one(1,65536)` (old signature); belongs to another ticket (flow-editor), not touched.
