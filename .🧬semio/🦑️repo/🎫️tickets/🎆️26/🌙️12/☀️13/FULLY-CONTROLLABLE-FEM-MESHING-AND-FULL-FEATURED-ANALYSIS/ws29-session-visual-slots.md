# 🧵️ ws29: visual snapshot slots owned by the document session (2026-12-14)

## Cause
- `CANVAS2D_SNAPSHOTS` (8 slots) and `WORLD3D_SNAPSHOTS` (8 slots, draw reservations, recovery pool) were process-global. Every mounted session of the process drew its visual candidates, published snapshots and displaced leases from the same slots, so parallel sessions hit `SlotsFull` (`fem2d.visual-snapshot-capacity`).
- A first fix made the stores thread-local. It was dropped: in the browser every document runs on the one wasm main thread, so two open documents would still share the 8 slots.

## Fix: the store belongs to the session
- Framework `🖼️canvas2d-snapshot` and `🌍️world3d-snapshot`: new public handle `Canvas2dSnapshotStore` / `World3dSnapshotStore` (`new()`, `Clone`, `Debug`, `PartialEq`). It owns the slots (3D: also the draw/instance/byte reservations and the recovery pool). The last handle to drop frees everything, so a closed session returns its capacity at once.
- `canvas2d_snapshot_begin(&store, descriptor)` / `world3d_snapshot_begin(&store, descriptor)` are the only calls that name a store. Tokens and leases keep their wire shape: the store id is the high 32 bits of the existing `epoch` (the low half is the per-slot counter), so schemas, the TS side and the value codecs did not change. Every other call (`admit_page`, `seal`, `with_page`, `begin_close`, `close_step`, `terminal_is_empty`, `recover_lease`, `recover_write`, `claim_draw_permit`) resolves its store from the epoch, so a renderer reading a lease needs no store handle.
- The only global piece is a routing directory `id -> Weak<store>` used to resolve an epoch. It holds no slot, page, reservation or capacity; a dropped store answers every old lease as `Stale`.
- 3D recovery (`recover_page`, `recovery_pending`, `recovery_close_step`) takes the store: a detached page goes back into the store of the job that dropped it, and the session's recovery turn looks up the app's store (`recovering_store` in `🧹️recovery-and-close`).
- 2D: `Fem2dVisualJob::new(store, freshness)`; `Fem2dMountedVisualLease` keeps its store alive; the mounted session holds `visual_slots` and hands a clone to each candidate job. 3D: `Fem3dPageVisualJob::new(store, ...)`, the lease holds its store, `MountedState.visual_store` is inherited from the previous state's lease (`new`) so one document keeps one store over its revisions. The infinite-world scene bridge owns `scene_bridge_store` in `WorldBridgeState`.

## Tests
- 2D session `concurrent_and_interleaved_mounted_adaptive_sessions_equal_their_solo_runs`: the plain and the heated adaptive L plate run solo, then concurrently on two threads, then interleaved step by step on ONE thread (a round-robin poll of both futures, like the browser), and each result equals its solo run.
- 2D model-window unit test of the capacity law: one store filled to `CANVAS2D_SNAPSHOT_CAPACITY` refuses (`SlotsFull`) while a second store still grants a slot; the waiting job resumes when a slot of ITS store returns.
- 3D framework `stores_of_two_documents_share_neither_slots_nor_reservations` and the reservation/recovery law now per store (`world3d-snapshot-unit`).

## Results
- 3D (lane `m3`, debug): `semio-s-artifact-fem-3d-editor-session --lib` 33 of 35 passed before I stopped the two house-mesh tests (`fem3d_production_numerical_child_solves_house`, `the_mounted_house_mesh_is_the_cold_mesh`; about 50 000 tetrahedra, hours in a debug build, the 3D agent runs them in release); the visual-job mounted tests had 86 passed, 0 failed when the run was stopped. The framework, the 3D plugin, the world bridge and their tests compiled.
- 2D (lane `m2`, rebuilt from scratch at -j 4): the framework crates (`semio-ui-scene`, canvas2d and world3d snapshots) and the 2D model, diff, mesh, load, engine and mutation crates compiled without errors; the run was stopped (machine shared by many builds, ~10 crates per hour) before `editor-model-window`, `editor-session` and their test executables were built, so the 2D session tests (including the new concurrent and interleaved test and the two adaptive tests) have NOT been run against this design. The previous thread-local design had them green (58 of 58 session tests).
- Lane `m2` and the generated outputs were deleted.

## 2D verification (2026-12-14, lane `m2`, debug, `-j 4`, driver `ws29b-run.sh`)

All crates compiled against the per-session store design without a source change; no 2D plugin fix was needed. One framework test bug fixed (below).

| Crate / target | Pass | Fail |
|---|---|---|
| `semio-s-artifact-fem-2d-editor-session` lib (incl. `concurrent_and_interleaved_mounted_adaptive_sessions_equal_their_solo_runs`, `the_mounted_session_refines_adaptively_and_agrees_with_the_cold_loop_pass_by_pass`, `the_mounted_adaptive_loop_honours_its_cap_stays_off_and_cancels_cleanly`; 1 ignored) | 58 | 0 |
| `editor-model-window` (capacity law of two stores) | 4 | 0 |
| `editor-results-window` | 28 | 0 |
| `editor` lib / `editor_app` / `editor_app_2` / `editor_boot` / `editor_live_cleanup` | 22 / 127 / 151 / 7 / 4 | 0 |
| `editor-panels`, `editor-interaction`, `editor-transient`, `editor-result-commands`, `editor-commands` | 22, 44, 3, 3, 0 | 0 |
| `snapshot-tests` (lib; sqlite/snapshot receiving and cancellation tests; the earlier 4 reds no longer reproduce) | 43 | 0 |
| `io`, `viewer`, `diff` | 10, 7, 0 | 0 |
| `model` (cold_reference_graph 5, dialect_conformance 3, inference_default_laws 2, original_fem_receiving 4, structure_laws 11) | 25 | 0 |
| `mutations` lib 60 + all kind suites + grammar conformance, `load` (combination_terms) | all | 0 |
| Framework `semio-ui-scene-plane` (hosts `canvas2d-snapshot`) | 26 | 0 |
| Framework `semio-ui-scene-world3d` (hosts `world3d-snapshot`, incl. `stores_of_two_documents_share_neither_slots_nor_reservations`) | 26 | 0 |

No separate sqlite test target exists in the 2D workspace; the sqlite-backed snapshot paths run in `snapshot-tests` and `editor_boot`.

Fix: `canvas2d-snapshot-value-round-trip` (`🧪️tests`) computed `page_count + 1` on a `u8` already at 255, a deny-by-default overflow lint that stopped `semio-ui-scene-plane` from compiling its tests. The over-capacity probe now raises `byte_count` by one (still `Canvas2dSnapshotFault::Capacity`).

Disk hit 100% once during the framework build; test executables and pdbs of the finished runs were deleted from `m2/debug/deps` and the run was repeated.
