# Hub FEM component compile unblock, 2026-12-11

Method: for each break the callee/caller mtimes, the store manifest (`hub-compile-probe.ts`, `hub-compile-hlc.ts`: local sha equals store sha for every file under `🧰️framework`, no store-newer file, nothing installable) and `.cache/f/lost` were compared. The fleet itself held the half-applied state, so there was nothing to install; the missing side was implemented (or restored from `.cache/f/lost`). Originals backed up (hash-checked from the store blob) to `C:\t\sync-backup-2026-12-11\agent4`, except two files whose store entry has no blob (no backup possible: `inference/🦀️.rs`, `reactor/🪟️surfaces/🦀️.rs`). Paths relative to `C:/semio/🧰️framework`.

| File | Cause | Fix |
| --- | --- | --- |
| `🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️origin/🦀️.rs` | callers `📬️outcome/👷️worker` and `👷️worker/🎟️authority/🚪️admission` (installed 15:58) call `origin.admission_phase()`; callee absent fleet-wide | added `OriginalJobReturnOrigin::admission_phase` naming the first gate before `body_ready` |
| `🔨️modules/🖱️ui/🧬️contract/🏗️builder/⌨️input-toggle-and-select-builders/🦀️.rs` | `InputProps.presentation` added (15:45), builder not updated | builder field, `presentation()` setter, passed into `InputProps` |
| `🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧬️supersession/🦀️.rs` and `🧾️document/📜️history/💧️hydration/📥️fold/🦀️.rs` | `HistoryFoldJob::original_step_demand/step_original` gained `items` (15:58); 3 E0061 | pass `job.original_step_items()` |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📥️retained/📦️typed-pack-load/🛬️native/🦀️.rs` | same `step_original` arity | pass `job.original_step_items()` |
| `🔨️modules/🖱️ui/🎬️scene/🎬️scenes/📜️doc/🦀️.rs` (+ tests `world3d-unit`, plugin `surface-carriers`) | window caller (15:53) passes `&str` to `SceneDoc::carrier_text`, callee took `String` (the 3 E0308 in `🪟️window/🦀️.rs` 239/279/423) | `carrier_text(key,&str)`; test call sites updated |
| `🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs` | window caller uses `WindowResourcePage::text_range`, absent | added `text_range(length,is_boundary)` mirroring `text()` |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs` | `ArtifactBoundedOneShotInputs` defined here and in `🧾️bounded-proof-and-factory-registry` (moved there) : E0659 | removed the duplicate here |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🦀️.rs` | `ArtifactExecutableIdentity::from_function_pointer` removed (identity is `named(id)`, test says schema id not function address) | `named(metadata.inference_schema)`; `identical_to` compares metadata |
| `🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs` | `reactor/🪟️surfaces/native.rs` calls `is_window_projection_of/is_panel_projection_of`, dropped | restored the peer's allocation-free versions plus `shares_host_context_with` from `.cache/f/lost/1797000297474-*` |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🦀️.rs` | `native.rs` calls `SurfaceContexts::displace_arc`, absent | added `displace_arc` (try_unwrap into `Displaced::View`) |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` | store version (12-11 12:40) displaced the local inline-interaction caller (T22 `fem-inline-one-shot-2026-12-10.md`): called removed `superseded_reserved_interaction`, `retire_pending_reserved_latest_wins`, 5-arg `dispatch_interaction_action` | restored the newer local copy from `.cache/f/lost/1796989244117-*` (current copy backed up) |

Not changed: `action-bus` `execution_contract_of` (a peer wrote it at 17:41 while the check ran; the rerun passed).
Check: `cargo check --offline -j 3 -p semio-hub-fem-component --target wasm32-wasip2` in lane `C:\t\jb`: rc=0. Lane deleted.
Caveat: `.cache/f/lost` holds about 4,000 displaced local files; more peer-intended versions may sit there.

COMPILES
