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
