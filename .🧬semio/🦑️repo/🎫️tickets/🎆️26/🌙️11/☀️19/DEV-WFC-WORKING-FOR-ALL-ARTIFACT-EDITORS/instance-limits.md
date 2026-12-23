# Large documents in the 3D views: limits, decision, patch

Patch: `instance-batches.patch` (this folder). Apply from the repository root with `patch -p1 < <ticket>/instance-batches.patch`. Dry run was clean on 2026-12-22. The live tree is unchanged. The patch covers the React renderer only; **no wgpu code was written** (design below).

Short paths: `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world`, `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `H` = `E/🧱️elements/🌐️World3dHost`, `UI` = `🧰️framework/🔨️modules/🖱️ui`, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`. Line numbers are those before the patch.

## Verdict

- **React was not fine.** `H/🧱️instance-layers/🟦️.tsx:519-573` mounts one component per instance, each with its own mesh and outline draw calls. No count limit, no message, but unusable far below the schema sizes (by reading; no frame times were measured).
- **wgpu refuses more than 1,024 instances** (confirmed by reading, not run).
- **Both renderers sit behind a transport limit** of about 2 MB per world body that wfc3d and grid3d hit because they use the unpaged `scene_surface` (by reading, not run). The patch does not remove it; the editors must (last section).

## Limits between editor and screen

### Transport (both renderers)

| Limit | Value | Where | Behaviour | Decision |
| --- | --- | --- | --- | --- |
| Nodes per body document | 128 | `UI/🧬️contract/📏️budget/🦀️.rs:11`, `📃️document/🦀️.rs:387,581` | insert refused, surface assembly fails | keep; page the scene |
| Text per leaf | 512 B x 32 items | `UI/🧬️contract/📏️budget/🧬️schema/🔣️.json` | longer lanes split into more nodes | keep |
| Unpaged scene lanes, all together | about 2 MB (about 120 leaves x 16.9 KB, inferred) | `P:53,146,271-286` | assembly failure | editor change needed |
| Window resource page / total | 128 KiB / 4 MiB | `UI/🧬️contract/🚚️window-resource/🦀️.rs:3-4` | segmented by `P` `prepare_scene_pages` | keep |
| Resident surface bytes / items | 8 MiB / 4,097 | `UI/🧬️contract/🎟️resident/🦀️.rs:11,19` | not traced | **unproven** whether 65k+ records fit |

### React / three.js

| Limit | Where | Behaviour | Decision |
| --- | --- | --- | --- |
| Count of instances, meshes, bytes | none found | - | - |
| Draw calls: at least one per instance plus outline | `H/🧱️instance-layers/🟦️.tsx:519-573` | slows down, no message | **fixed**: instanced draws above 512 instances |
| Delta admission O(changed x n) | `H/🔗️instance-selection/🟦️.ts` `advanceWorldInstanceResidency` (about 101-118) | freeze on large deltas | **fixed**: id set |
| Whole `instancesJson` parsed and each record re-stringified on the main thread | `H/🌍️scene-lanes/🟦️.ts` about 41 | one blocking step per revision | open |
| Whole `instancesJson` copied into a DOM attribute | `H/🟦️.tsx:173` | memory | open |

### wgpu

| Limit | Value | Where | Behaviour |
| --- | --- | --- | --- |
| Interaction objects (= instances) | 1,024 | `W/🗃️model/🔖️interaction-transaction/🦀️.rs:14,213-333`; check `W/🌉️bridge/🎞️scene-bridge/🦀️.rs:504-513` | refusal: `snapshot_fault = Capacity`, `Fault` (`W/🎛️host/🔄️sync-and-overlay/🦀️.rs:136,169`) |
| Hover targets | 1,024 | `scene-bridge/🦀️.rs:139` | silently none |
| Unknown mesh id | - | `sync-and-overlay/🦀️.rs` about 172 | instance silently dropped |
| Meshes | 256 | `interaction-transaction/🦀️.rs:12`, `W/🗃️model/🗂️registries/🦀️.rs:24`, `UI/🎯️targets/🧊️wgpu/🖍️draw/🕸️mesh/🦀️.rs:226` | refusals collected (`mesh_refusals`) |
| Draws / instances per draw / draw bytes | 256 / 4,096 / 16 MiB | `registries/🦀️.rs:26-30,326-339,481-505` | rejected |
| Snapshot slots / pages / items / page bytes | 8 / 256 / 64 / 16 KiB | `UI/🎬️scene/🌍️world3d-snapshot/🦀️.rs:9-15,292-299` | rejected |
| Item / byte / intent / id / topology | 256 / 16 KiB / 64 / 256 B / 64 MiB | `interaction-transaction/🦀️.rs:6-20` | rejected |

No UI consumer of `snapshot_fault` or `mesh_refusals` was found, and the wgpu world host renders no status text (by search). So there is no visible message today. wgpu already draws instanced per mesh (`UI/🎯️targets/🧊️wgpu/🖍️draw/🔧️pipeline/🎬️execution/🌍️world-pass-drawing/🦀️.rs:99`).

## How the editors build instances

- wfc3d (`🗿️artifacts/🧊️3d`, edit and view `🧊️preview`): one mesh per tile, shared; one instance per solved slot, two per open slot (frame and core), one per edge. Its delta lane is a full generation (base 0), so every record is sent twice.
- grid3d (`🗿️artifacts/🧱️grid3d`): one mesh per tile, shared; one instance per solved cell; delta carries changed cells only.
- Identical tiles therefore share a mesh on the wire. Neither renderer's bytes duplicate geometry; React nevertheless drew each instance separately until this patch.

## What the patch does (React)

- Above 512 instances: one `InstancedMesh` per (mesh, locked, shading), 4,096 per draw, further draws added without an upper count; capacities grow in powers of two; appending never moves a slot.
- One 6 ms writing slice per frame for the whole pane; progress line "Drawing N of M objects …" / "N von M Objekten gezeichnet …".
- Picking by `instanceId`; selection, hover, highlight and celebration as per-instance colour, repainting only the named instances on selection and hover.
- Outlines as one merged line buffer per draw, bounded to 4,194,304 vertices (48 MiB). Beyond it the pane says "Outlines for N of M objects (graphics memory limit)." / "Umrisse für N von M Objekten (Grafikspeichergrenze)." All instances are still drawn.
- Keeps their own node: meshes without triangles, GLB, painted textures, component sources, provisional instances, the active object in component selection, up to 512 gumball-selected instances.
- Changes of behaviour in batched mode: no per-instance emissive glow; no section cap (the section plane still clips); no live gumball preview for selections above 512; face picking only.

Files: `H/🧱️instance-layers/🧩️instance-batches/🟦️.ts` (new), `.../🧩️instance-batch-layer/🟦️.tsx` (new), `.../🟦️.tsx`, `H/🟦️.tsx`, `H/🔗️instance-selection/🟦️.ts`, `H/🧪️tests/🧫️fixtures/🧩️instance-batches.json` (new), `E/🧪️tests/🧩️world3d-instance-batches/🟦️.ts` (new), `E/🧪️tests/🧊️world3d-instance-batch-layer/🟦️.tsx` (new). Claims are held on the three edited paths; release them after applying.

## What was tested, and how

Run with vitest on a scratch overlay that serves the patched files instead of the live ones, not through `repo test-file`:

- New: 11 rule tests (fixture; three.js as matrix oracle; 65,536 / 262,144 / 327,680 partitioned) and 1 mounted test (real react-three-fiber root without a GPU: 65,536 instances, at most 1,024 per 2 ms-per-clock-read frame, 16 draws, three.js raycast picks the named slot, selection recolours it). All 12 pass.
- Existing: `🚚️world3d-instance-delta`, `🖱️world3d-interaction` and the in-source suites of the long level: 315 pass.
- Type check of the patched files: no error in them (33 errors elsewhere, from files others are editing).

The overlay had to stub `UI/🧱️elements/🌳️Tree/✏️rename/🟦️.tsx` (imported, not yet on disk) and drop a duplicated `let touched` / `let tap` in `🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx:278-279`. Without both, these suites do not load on the live tree.

After applying: run the two new test files with `repo test-file`. The two new test folders are not listed in `E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (`engineSuite(...)`); add `engineSuite("🧩️world3d-instance-batches")` and `engineSuite("🧊️world3d-instance-batch-layer", "tsx")` there, otherwise they are not part of the suite.

## Not proven

- Nothing was run in a browser: no frame times, GPU memory, pixel check or `repo dev playground`.
- Pointer-move raycasting over an `InstancedMesh` is linear in its instances; its cost at 260k is unmeasured.
- The 2 MB transport estimate and the resident surface budgets.
- Time to parse and admit 65k-330k records (still one blocking step).
- `bun:test` component tests of `H` were not run.

## wgpu: design, not written

Raising the constant is wrong: object tokens are `u16` (65,536 does not fit) and the registry is fixed boxed arrays.

1. Replace `WorldInteractionObjectRegistry` with a paged registry (pages of 4,096, `u32` tokens), filled one page per bridge step; adapt marquee (`W/🧲️cursors/🔲️marquee/🦀️.rs:344-353`), gumball (`🕹️gumball-and-brush/🦀️.rs:210-236`), picking (`🎯️ray-and-component-pick/🦀️.rs:447-657`), retirement (`W/🌉️bridge/🎥️camera-and-retirement/🦀️.rs:386,437`).
2. Split a mesh's instances into several dynamic draws of 4,096 and grow the draw and snapshot page registries in pages.
3. Where the device limits (buffer size) apply, publish shown and total and draw the EN/DE line in the world host.
4. Test with the same partition fixture (`🧩️instance-batches.json`) from Rust.

## Editor changes needed (not made; other sessions own these files)

1. Page the scene in wfc3d (`✏️editor/.../🧊️preview/🦀️.rs:478`, `👁️viewer/.../🧊️preview/🦀️.rs:53`) and grid3d (`✏️editor/.../👁️preview/🦀️.rs:101`, `🧱️grid/🦀️.rs:302`, `👁️viewer/.../👁️preview/🦀️.rs:73`): use `WindowResourceRequests::scene(view_state, BODY_KEY)` with `semio_plugin::scene_surface_with_resources`, falling back to `scene_surface` when it returns `None`, as the bitmap viewer (`👁️viewer/🦀️.rs:115`) and the pdf page window (`🦀️.rs:404-409`) do.
2. wfc3d: do not send `instances_delta_json` when it would be a full generation (`✏️editor` preview `:473`, `👁️viewer` preview `:50`); send `None`.

Paged lanes are cut into resources of at most 4 MiB each and may span several (`P` `prepare_scene_pages`, about 440-464), so 4 MiB is not a lane cap. Whether the body node budget, the resident surface budgets and the per-resource round trips carry the 65k-330k records of these editors end to end was not traced or run; a compact instance lane (mesh id table plus numeric arrays) is the likely follow-up if they do not.

## wgpu (2026-12-23): a visible refusal is written, batching is not

State read in the current code: the limit is still 1,024. Beyond it the scene bridge also returned a fault, which the frame transaction records as a frame fault, and since it recorded no digest it parsed the same payload again on every sync (by reading).

Applied, not compiled:
- A scene above 1,024 instances completes the bridge without a frame fault, keeps its digest (no reparse), and the window says so in English and German (`world3d_instance_refusal_lines`), also as a polite accessibility status. A scene within the capacity clears it. The previous scene, if any, stays under the notice.
- Over-long identifiers still fault as before. The icon export still fails for a refused scene.
- Fixture `♾️infinite/🌍️world/🎛️host/🧪️tests/🧫️fixtures/🚧️instance-refusal.json`; TS oracle `.../🧪️tests/🚧️instance-refusal/🟦️.ts` (2 pass; not listed in any suite config); Rust tests at the end of `.../🧪️tests/🧪️unit-3/🦀️.rs`.
- To check: `check` and `test` of package `semio-os-infinite-world-host` (test target `world_host_unit_3`, feature `testkit`) and a check of the crate that holds `IconRenderHost` wgpu export.
- Not proven: the notice on screen; whether the built-in font has the German umlaut glyph; snapshots from typed producers (they do not pass the bridge and keep their own capacity faults).

Why batching was not done: the capacity sits in the interaction registry (fixed boxed arrays, `u16` tokens), which marquee, gumball, picking and retirement all index, plus the draw and snapshot page registries. That is the design in the section above, in several crates, and it cannot be written responsibly without compiling.

### Step 1 follow-up (2026-12-23)

- The TypeScript test now lives in the renderer engine suite: `📺️renderer/🧑‍🎨engine/🧪️tests/🚧️world3d-instance-refusal/🟦️.ts`, listed in the React `🎚️config` (`engineSuite`). `repo test-file`: 2 passed. The copy under the world host tests is gone.
- Umlaut, by the glyph tables: the screen atlas shapes with Anta Latin, whose `cmap` maps ö, ä, ü, ß to real glyphs. The built-in bitmap atlas (tests, icon export) holds ASCII 32..126 only and paints every other character as a space, one instance each, so the glyph count in the Rust test is unaffected.

## wgpu batching, step A: the batch itself (2026-12-23, applied, not yet compiled)

Changed: `♾️infinite/🌍️world/🗃️model/🧱️instance-batch/🦀️.rs` (new, `WorldInstanceBatch`), its mount in `🗃️model/🦀️.rs`, two tests at the end of `🗃️model/🧪️tests/🔬️unit/🦀️.rs`, fixture `🗃️model/🧪️tests/🧫️fixtures/🧱️instance-batch.json`, oracle `📺️renderer/🧑‍🎨engine/🧪️tests/🧱️world3d-batch-picking/🟦️.ts` (listed in the React `🎚️config`).

One batch = one mesh, packed transforms, colors, flags and ids, instances addressed by index; up to 262,144. It picks by ray (in each instance's own frame), marquees by projected centre and marks selection or hover, returning the changed indices. **Nothing uses it yet.** Proven: the three.js oracle (3 pass). Not proven: the Rust side; its cost figures come from the second test's output.

## What the wiring still has to change (by reading)

| Place | Why batching must go around it |
| --- | --- |
| Snapshot pages (256 pages of at most 64 items) | a batch needs its own page kind or a lease of its own, not one item per instance |
| Draw registry (256 draws of 4,096 instances, 16 MiB) | 262,144 `Instance3d` with id strings do not fit |
| `render_world_3d` draw loop | clones every instance (with its id `String`), styles, culls and partitions it on every frame; a batch needs a retained GPU instance buffer updated only at changed indices |
| Interaction registry | one entry per batch with an index, as intended; marquee, gumball, picking, retirement read it |

Step B (bridge: group equal-mesh plain instances above 1,024 into batches), step C (retained instance buffer in the wgpu world pass) and step D (registry entry per batch, pointer and marquee routing) are not written. Step C is in `🖱️ui/🎯️targets/🧊️wgpu/🖍️draw`; claims there are not yet checked.

## wgpu batching: the route from the bridge to the GPU (2026-12-23)

The present path (bridge, snapshot pages, draw registry, one prepared scalar and one draw per instance) stays as it is for scenes up to 1,024 instances. A larger scene takes a second route that never turns an instance into a scalar:

| Stage | Owner of the data | Work per frame | Work per tick |
| --- | --- | --- | --- |
| Bridge parse | `WorldInstanceBatch` per mesh, held in the world state | none | rewrite the named instances, collect their indices |
| Scene pass | a batch draw: batch id, mesh key and version, revision, changed indices | copy of the small draw | changed indices only |
| GPU | `RetainedInstanceBuffer` per batch id | one instanced draw call per batch | one buffer write per run of changed records |
| Interaction | one registry entry per batch, instance by index, 16-bit tokens as today | none | `mark` returns the changed indices |

Steps, each compiling and tested on its own:

- **C1 (written)** `RetainedInstanceBuffer` (in `🖍️draw/🔧️pipeline/🎬️execution/🧱️retained-instance-batches`), `encode_prepared_world_batch` (beside the single-instance encoder) and `world_instance_batch_runs` (with the batch in the world model). The changed records travel as prepared uploads of at most 4,096 records, like meshes do; C2 adds that upload kind. 262,144 records of 128 bytes are 32 MiB on the GPU. Filled 4,096 records at a time, so the filled part shows while the rest loads. The single-instance encoder and the batch encoder now share one render pass function.
- **C2** `ScenePass3d` carries batch draws; the prepared cursor gets one command per batch (shadow and color); `GpuContext` keeps the buffers by batch id and drops those no scene names. Test: the pixels of a batch equal the pixels of the same instances drawn one by one.
- **B** The bridge builds batches from equal-mesh plain instances when the scene is above 1,024 and keeps them in the world state; the render step emits the batch draws and no `Instance3d` for them. The notice of step 1 stays until B, C2 and D are all in, then it moves to the batch capacity.
- **D** One registry entry per batch; click, marquee, hover and selection read the batch and resolve the instance by index.

What batches do not do in the first pass, by design of the route: no per-instance frustum culling (the GPU clips), no translucency sorting inside a batch.

### Step C1 status (2026-12-23)

Changed: `🖍️draw/🔧️pipeline/🎬️execution/{🧱️retained-instance-batches/🦀️.rs (new), 🦀️.rs, 🖼️atlas-uploads-and-instance-encoding/🦀️.rs}`, `🌍️world/🗃️model/{🧱️instance-batch/🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs, 🧪️tests/🧫️fixtures/🧱️instance-runs.json}`, `📺️renderer/🧑‍🎨engine/{🧪️tests/🧱️world3d-batch-writes/🟦️.ts, 🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts}`.

Proven: the three.js run-merging oracle (1 pass). Not proven: all Rust, not compiled. The draw folder's TypeScript suite has one failure that predates C1 (stale shader source hashes for `UI_SHADER` and `WORLD3D_SHADER`; no shader was edited here).

Host check (2026-12-23): `semio-os-infinite-world-host` with all targets ended without errors. It compiled the notice change and, as dependencies, the libraries with step A (world model) and step C1 (draw execution). Test code of the model and draw execution crates is not compiled by it.

## Framework edits held back (2026-12-23)

The shared tree holds the notice, step A and step C1. Step C2a (upload kind `InstanceRecords`, `GpuContext::write_instance_records` and `instance_batch_filled`, `RetainedInstanceBuffer::write` over bytes, `filled`, the test `retained-batches` with its fixture) was taken out of the tree again and is in `wgpu-instance-batches.patch`, never compiled; `git apply --check` accepts it. Further renderer steps are written in a private copy and added to that patch. Not yet run: the Rust tests of the notice, step A, the runs function and C1 (host test run stopped).

Step C2b is in the patch too: `SceneBatchDraw3d` and `ScenePass3d::batch_draws`; byte accounting, close demand and retirement of batch draws; cursor `PassBatch`; the encode arm, which fails the frame with "prepared world batch was never uploaded" when a draw names a batch the context does not hold; a pixel test (`batch-pixels.json`: a batch equals one draw per instance, coverage equals the squares tiny-skia fills).

## Step B (2026-12-23, in the patch; nothing of it compiled or run)

The patch now covers 40 files and `git apply --check` accepts it.

### Grouping
`WorldInstanceStore` (world model, replaces `WorldInstanceBatch`) keeps one batch per (mesh, opaque or translucent). The material is per-instance data in the 128-byte record, so it needs no batch of its own. A slot keeps its index; a removed or moved instance leaves a zero record that the next one reuses.

### State of an instance in a batch
- Selection, hover, highlight, disabled and provisional are carried in the instance data. Reason: they change only colour, emissive and section values that the record already holds, so a change rewrites one record. Taking such instances out of the batch would add a second draw path and a second upload for every hover move. They are painted by the same `world_instance_style` rule and `world3d_style_paint` as single instances.
- Transparent instances (final alpha below 1: preview, blocked, disabled) leave the opaque batch and take a slot of the translucent batch of the same mesh. Reason: blending needs another pipeline; instance data cannot choose it. There is no sorting inside a translucent batch.

### Upload
A store publishes `PreparedInstanceBatch` (origin, revision, record pages of 256, journal of written slots). The GPU buffer remembers what it holds and writes only journalled slots; neighbours at most one record apart share a write of at most 4,096 records. A new GPU context holds nothing and writes everything, so context replacement needs no signal. A dropped frame is caught up by the next one. The journal keeps 8,192 entries (the newest revision always whole); a consumer behind it writes the whole batch.

The producer diffs the parsed records, and with `instancesDeltaJson` that continues the held revision it parses only the changed ones. The stage digest uses the lane hashes, not the lane text.

### Law
`world/model` fixture `instance-store.json`: at 2,048, 65,536 and 262,144 instances, the uploaded bytes of a tick are at most 4 x 128 x changed cells. Rust test over the store and `runs_after`; oracle `engine/tests/world3d-store-uploads` (three.js update ranges).

### Capability
`World3dBuildContext::draws_instance_batches` is false by default and nothing sets it: the capability stays off until picking works (step D). The scene therefore stays unbatched with the existing notice above 1,024. Step D switches it on in the wgpu app runtime, the only presenter of this draw list. The native `render` targets (metal, d3d12, vulkan, webgpu) take their own `SurfacePass`, which no production code builds from `ScenePass3d`; they therefore receive no world scene from this path, and no capability is set for them.

### Statistics and culling
Frame statistics, introspection counts and the retained census count batch draws and their live instances. A batch is culled as a whole by the box of its instance origins widened by the mesh reach. The box only grows.

### Open
- Picking is not written, so the capability is off: a batched scene has no click, hover-by-pointer or marquee selection (`pick` and `marquee` of the store exist and are tested, but are not wired to input). This is step D.
- No shadows (C2c), no section cap, no sorting in the translucent batch.
- Painted, authored and celebration materials draw as standard; no gizmo live preview; sub-element (vertex, edge, face) selection is not shown.
- Whole-lane costs remain outside the upload law: the guest sends `instancesJson` whole, `meshesJson` is parsed on every change, a mark change clones the selection set, and a theme or section change repaints all instances in one frame.
- Stale single-instance draws from before a scene became batched are not painted but stay in the scene state (picking could still see them).
- Retiring a surface drops the store in one step, not under the close grant.
- A change of geometry (a mesh arriving or being replaced) repaints every instance once, because vertex colours and mesh material are read at paint time.
- A batched instance ignores `componentSource` and `hoverTargets`.

## Instance delta transport (2026-12-23)

### Size before (computed from the record format, not measured)
grid3d sends the whole `instancesJson` on every solve tick, about 135-137 bytes per cell: 32x32x32 = 4.2-4.5 MiB per tick, 64x64x64 = 34-36 MiB per tick.

### `instance-delta-transport.patch`: the integrated transport (82 files; no Rust compiled or run)
`git apply --check` accepts it (2026-12-23). It replaces the earlier 61-file form. `instance-batches.patch` is already in the tree (both touch `instance-selection`).

### Protocol
- One stream per consumer (window and surface), at most 8 per producer, least recently used evicted. A slow or late window never holds back another.
- Delta lane: `{stream, base, revision, count, changed, removed, settle}`. The consumer deletes `removed`, then upserts `changed` in order. A producer that reorders says `Reordered` and sends the full picture.
- Position: the view row `framework.instances.v1.<window>/<surface>.<stream>.<revision>`; revision 0 reports a gap. It is no edit, no undo step and not shared.
- A consumer that states nothing is sent its picture once. Further steps of that picture go out when a position arrives or after 2 s, doubling per unanswered picture, at most 60 s; a whole or reordered update goes out at once.
- A full picture without `settle` to a consumer that had stated a position means the producer never heard it. Counted (`unheard`): React warns in the console and sets `data-instances-unheard`; native debug builds print a line.
- A delta over 65,536 bytes is pinned (`settle`). Logged records as large as the picture become the full picture.
- Stream numbers are never reused for different content.

### Who does how much per step
- wfc3d guest: with the whole graph in view, only the changed slots of the tick and their edges (`SceneCache::advance`; the fold keeps 64 tick lanes). Law at 32³/64³: at most 7 records per changed slot.
- grid3d guest: only the changed cells.
- React: records held by id outside React state and changed in place; partition, hover groups and instanced meshes are told record by record (matrix, colour, outline with update ranges). Law at 32³/64³: at most 4 visits per changed cell. Applies above 512 instances (below, everything is copied, a bounded amount).
- Native: the host parses only changed records (`InstanceRetention`); law at 32³/64³: parsed = changed.

### Window id (React `WindowInstanceIdContext` against the guest's `view.window_id`)
Equal for base and extra windows. Not equal for spawned programs (host `spawned::guest`, guest `guest`): `treeWindowViewFieldsOfProgramV1` now unscopes the position row, test `ShellHost/instance-position-owner` (4 rows). Native spawned windows use the engine window `spawned`: the shell now rewrites the row to the guest id and stores it in the spawned session.

### Tested (TypeScript only, private copy, `bun test` and `vitest` directly, not `repo test-file`)
- Instance stream, scene lanes, world3d modelling (bun): 22 pass.
- React consumer, batch layer on a real react-three-fiber root, batches, batch picking and writes, `World3dHost` component (delta into the mounted meshes, the notice), window id, tree windows (vitest, jsdom): 81 pass. Matrices are checked against three.js.
- `World3dHost` `*.test.ts` under bun: 75 pass, 8 fail in `hover-publication-order` (needs a DOM, which bare bun lacks).
- No typecheck.

### Not proven, and limits
- All Rust is uncompiled: protocol, intake and retention, shell, reconcile, bridge, grid3d, wfc3d, puzzle3d, norm and their tests. `semio-ui-scene` used `serde_json` only as a dev-dependency although the intake needs it; it is a dependency now.
- wfc3d still does O(cells) work per tick elsewhere: the fill fold is cloned into a payload, `PreviewMarks::from_fill`, annotations, status and the graph run. A selection view (ghost, isolate), a document change or more than 64 unrendered ticks walk the whole scene. grid3d: first render, document or layer change and the inspection panel walk every cell.
- puzzle3d is not changed: `Puzzle3dInstanceResidency::refresh` fingerprints every object; it needs the touched objects from the mutations.
- React: with a selection the id-to-target lookups walk all records per step; framing bounds, auto-fit and presence positions keep the last full picture; status and the outline allowance are O(batches).
- Native: the intake still joins the whole JSON, the bridge clones the retained list and rebuilds its snapshot, and at most 1,024 instances are drawn without `wgpu-instance-batches.patch`.
- Native spawned: unproven that the pending body makes the shell render the spawned program again.
- Position rows count against the 128 view rows. A dropped row means full pictures, not wrong ones.
- `data-instances-json` on the React host is empty for stream producers after the first picture; browser tests that read it must change.

### Apply order and rebuild
Apply this patch in one step. Then, optionally, `wgpu-instance-batches.after-delta.patch`: it is `wgpu-instance-batches.patch` (as of 2026-12-23 14:49) rebased onto this one, because both change the bridge stage and parse lines, so the original no longer applies after this patch. If the original changes, redo the rebase (two hunks). Rebuild hosts and plugins together: a new native host shows nothing for an old guest that still sends the old delta form. Rust: ui scene (and world3d), ui contract, plugin window/plugin, retained tree, wgpu engine surfaces, world bridge and host, scene-canvas2d, scene-render, shell; plugin components wfc (grid3d, wfc3d), puzzle, norm. TypeScript: framework package and React renderer.
