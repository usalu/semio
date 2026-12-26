# 🩹 Crate repair, 2026-12-25 (g1-server)

## State (2026-12-26, morning)

- Nothing landed; no `repo land check` run.
- **15 crates type-check (`lib` and `lib test`) on a worker. No test has been run.**
- One stage is ready for the batch after 5a and 5b: `~/.local/share/semio/crates-proven-stage` (22 files including the root `Cargo.lock`, no overlap with 5a or 5b, bases current when built, content identical to what the worker compiled). Do not batch `crates-core-stage`, `crates-tests04-stage` (superseded) or `crates-canvas-stage` (crate still red).
- No cargo job of mine is running. No new jobs on g1-m07, m11, m15, m21 (other session's release and 5a checks); g1-m18 is busy with the norm compile and `fleet run` offers no low priority, so nothing is queued.

## Proof

Worker operation `repo fleet run --on g1-m11 --seconds=7200 cargo carried --action=check --configuration=prototype --packages=… --lib --tests --source=~/.local/share/semio/crates-proof-src .` (adds `--locked --keep-going`). The source folder is a copy-on-write clone of live with 5a, 5b and the stages applied; `.cache`, hub/map data under `.🧬semio`, `🎓️teaching` and other folders no root crate references are removed (8 GiB limit of the operation).

| Run | Exit | Result |
|---|---|---|
| `20261226T062120144Z-31184-cfiofo` (17 crates) | 1 | 11 crates with `lib` and `lib test` artifacts; 6 test targets failed |
| `20261226T063627830Z-68622-s37pt4` (the 4 repaired) | 0 | all 4 clean |

| Crate | Run | Worker | Check exit | Tests |
|---|---|---|---|---|
| semio-plugin-runtime-ops-document | cfiofo | g1-m11 | built | not run |
| semio-os-channel-archive | cfiofo | g1-m11 | built | not run |
| semio-plugin-tests-02 | cfiofo | g1-m11 | built | not run |
| semio-plugin-tests-07-3 | cfiofo | g1-m11 | built | not run |
| semio-plugin-tests-12-2 | cfiofo | g1-m11 | built | not run |
| semio-plugin-tests-13 | cfiofo | g1-m11 | built | not run |
| semio-os-store-one-item-batch | cfiofo | g1-m11 | built | not run |
| semio-os-store-text-io | cfiofo | g1-m11 | built | not run |
| semio-plugin-runtime-ops-raw-media | cfiofo | g1-m11 | built | not run |
| semio-plugin-testing-fixtures-publication | cfiofo | g1-m11 | built | not run |
| semio-plugin-tests-04-2 | cfiofo | g1-m11 | built | not run |
| semio-plugin-original-actor-context | s37pt4 | g1-m11 | 0 | not run |
| semio-os-store-sync-tests-3 | s37pt4 | g1-m11 | 0 | not run |
| semio-plugin-tests-08 | s37pt4 | g1-m11 | 0 | not run |
| semio-renderer-wgpu-contracts | s37pt4 | g1-m11 | 0 | not run |
| semio-plugin-tests-09-2 | cfiofo | g1-m11 | **1** | not run |
| semio-renderer-wgpu-scene-canvas2d | cfiofo | g1-m11 | **1** | not run |

"built": the run as a whole exited 1; the crate's own targets produced artifacts and no error.

Repairs found by the first run: `guest.entry.context.adopt_succession` (the call production makes), import of `OpBinary`, variant pattern `{ .. }` so it no longer names a private type, dev-dependency `semio-framework-value-testing-allocator`.

**Needs its author:**

- semio-plugin-tests-09-2: the law calls `MediaTransfers::retire_segmented_download`. It was added in 95907161be5 and removed in a4148354808 (2026-12-17, which added the paged `take_media_export_chunk`). Production reaches `PluginApp::retire_segmented_download`, whose only implementation answers "segmented download retirement not implemented". Restoring the old method would serve only the test. The stage still carries this crate's missing dev-dependency (that error is gone).
- semio-renderer-wgpu-scene-canvas2d: `🔣️raster-texture-reuse.tsv` has no independent source. Its other two fixtures are therefore unverified.

**Changed by others while this ran:** both `ToyRunJob` literals of semio-plugin-tests-13 are now fixed on live with the same values, so the stage leaves them out; the worker compiled my equivalent text, not theirs.

**Not proven:** no test execution (every attempt was refused by busy workers before the stop); the whole-workspace effect of the added dependencies and derive beyond these packages; live changes after about 07:00; semio-plugin-tests-03 and -16 (not checked); other workspace locks.

## Staged changesets (history)

### Causes and fixes

| Crate | Cause | Fix |
|---|---|---|
| semio-plugin-original-actor-context | The receipt succession law uses `crate::admitted_input`, which stayed in the reactor crate when the call sources moved to the guest contract | Contract crate mounts `admitted_input` (reactor re-exports it by its glob), adds `semio-framework-pack-json`; its laws use `semio_os_pack::pack_rt` |
| runtime-ops-document | Test host lacks `original_query_actor` | Test double answers -1 |
| channel-archive | Test helper borrows immutably | Borrows mutably |
| plugin-tests-02 | `ChildContentRoot` gained a private field | `::default()` |
| plugin-tests-08 | Laws compare `StallWait<()>`, which never derived `PartialEq` | Derive `PartialEq, Eq`. A production derive only the laws use; no behaviour |
| plugin-tests-07-3 | `#[async_test]` cannot parse a forwarded `$body:block` | Forward token trees |
| plugin-tests-13 | `ToyRunJob` gained three fields | Literals name them |
| plugin-tests-12-2 | `prepared_ops` is `Vec<Vec<u8>>` | Test decodes the op pack |
| store-one-item-batch | Literal lacks `superseded` | Added |
| store-sync-tests-3 | `Read` not imported | Imported |
| store-text-io, raw-media, plugin-tests-09-2, wgpu-contracts | Missing dev-dependency | Added |
| testing-fixtures-publication | `protocol_laws` is feature gated | Kernel feature `protocol-laws` |
| plugin-tests-04-2 | `#[serde(rename_all)]` without `#[value(...)]` | Added |

## Fixtures of scene-canvas2d

The originals were not found: not in git history by name (all refs), not in `.cache/f/lost` here (full depth), not in the live tree of g1-m01, 02, 07, 08, 10, 11, 15, 16, 17, 18, 22 (`read`), and not in the set-aside rounds since `sinceMs` 1797000000000 of g1-m01, 03, 14, 15, 17, 20, 22 (`lost`, all pages). g1-m03, 14, 20 folder listings do not show them either.

| Fixture | In the stage | Source of the content |
|---|---|---|
| `decode-shape.tsv` | yes | PNG built per the PNG format with Python `zlib`; pixels read back with Pillow. The rows "refused" for another reserved shape state the law's own name |
| `raster-source-range.tsv` | yes | The three cases of the committed corpus `🧪️tests/🔣️raster-source.json` (its wires and `borrowValue`), URIs decoded with Python `json` |
| `raster-texture-reuse.tsv` | **no** | My first version followed the memoising code under test. No independent source, so removed; the `include_str!` keeps the crate red |

## Open, not fixed

No machine of origin is visible: the live files are replicated, the git commits are the archivist's, and the first `lost` page of 11 workers names no file of the DAG host, the canvas runtime assets or the kernel history. All three tickets name `stage-compute-3-20261225T021331-97f256` as a landing that probably broke them; I did not check that.

| Crate | Half landed |
|---|---|
| semio-renderer-wgpu-engine-graph | Callers (`🕸️node-graph/🎥️scene-camera-and-drag-drop`, commit 142d9e7a858, 12-23 23:15) and laws (`🕸️dag/🧭️host/🧪️tests/🏷️marks`, commit bcf017ebf0b, 12-24 06:04) use `DagHost::drop_palette_item`, `delete_selection_row` and `pointer.drop_rows`. The model (`✍️drop-rows`, `📓️graph-edit-rows`) exists; the host side does not |
| semio-renderer-wgpu-icon-host | Laws of `🖼️canvas/🔌️runtime-assets` and the icon host use `OwnedRuntimeAssets` (in git since a4148354808 or earlier, 12-17); no commit checked defines the struct. Probably the asset builder work, not mine |
| semio-renderer-wgpu-program-bridge | `🔌️gateway-exchange` (file of 12-24 23:43) calls `HistoryPatch::head_edit_id()`; `🎠️kernel/📜️history` (changed 12-25 01:05, frozen folder) has the free function `history_head_edit_id` but no such method, and a patch carries only changed rows |
| semio-plugin-job | Law `🏛️reserved/projection-route-tests.rs` and its corpus `📜️declaration/👷️job/projection-route.json` expect `tool_contract::admits_projection_capture_route(tool_id, schema_id, contract, lanes)`. `git grep` of the plugin folder at the commit that added the law finds no definition. Missing: the function **and a production admission path that calls it** |

Not compiled and not changed: plugin-tests-16 (`witness_pages` exists on the live struct, looks fixed) and plugin-tests-03 (ticket of 12-07; the publication law no longer calls the APIs it names). `semio-s-fem-analyses` is in the `✏️s` workspace, outside the goal. The health file lists 142 of the 835 broken and blocked crates; the others were not examined, and the blocked renderer crates stay blocked behind the open rows.
