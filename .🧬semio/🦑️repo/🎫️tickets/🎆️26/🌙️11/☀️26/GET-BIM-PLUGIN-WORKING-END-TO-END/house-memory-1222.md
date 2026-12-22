# 🧮️ Family House editor: guest linear memory, 2026-12-22

Read-only analysis. No source edited, nothing built or run.

Paths: `S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `F` = `🧰️framework`, `P` = `F/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Measured, derived, estimated

Measured (from `🗑️generated/acceptance-1797938189757-1f27fae9`):
- Editor crossed at 324,861,952 B (= 4957 wasm pages) at 52,762 ms. Ceiling 322,122,547. Over by 2.7 MB.
- World scene resource 21,019,785 B. The mark recorded in these traces is `bim.view.world3d/world` (viewer). I found no size for `bim.edit.world3d/world`; I assume it is about the same (the editor adds `interactionGranularityId` per instance).
- Viewer page turns take about 320-340 ms each (`recentTurns`), and the world surface revision advances once per page (162, 163 ...).
- Earlier editor peak 313,131,008 B: given in the task, not re-checked.

Derived from code and the measured size:
- Page 128 KiB, segment 4 MiB (`F/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs:3-4`): 21,019,785 B = 6 segments = 161 pages. 161 x ~0.33 s = ~53 s, which matches the time of the crossing.

Estimates:
- `mesh_data` emits 3 vertices per triangle, so one triangle is 34 JSON numbers (9 position, 9 normal, 12 colour, 3 index, 1 face id).
- `f32` values are widened to `f64` before printing (`0.8199999928474426`), about 10 B per number on average. So ~2.1 M numbers, ~63,000 triangles (range 1.4-3.1 M numbers).
- `DslValue` and pack `Value` are taken as 16 B per node on wasm32 (not verified with `size_of`). One value tree of all meshes is ~34 MB (range 22-50).

Not established:
- The viewer's peak. Below the ceiling nothing is reported, so the editor/viewer gap is unknown.
- How much of the linear memory is baseline, live transient or `dlmalloc` fragmentation. No heap profile exists.
- Element and triangle counts of the house as inferred (the IFC file mixes 3,820 faceset triangles with extrusions, so it does not give them).
- Whether the editor ever takes the unpaged path (`render_over`, before the host advertises the scene receiver) or creates the second `bim.model-graph.preview` inference session (`with_view_inference` without a committed revision) during boot. Either would be a large extra.

## Path: example to paged resource (editor)

1. Example DSL text: `include_str!` 65,638 B (`S/📚️examples/🏡️house/🦀️.rs`). Decoded snapshot in the store plus `previous` clone in the inference session. Small (well under 5 MB, estimate).
2. Inference session (`S/🧬️schema/💡️inferences/🕸️model-graph/📡️session/🦀️.rs`). Solids are `f64` vectors, ~160 B per triangle, ~10 MB per copy:
   - engine values and cache share one `Arc`;
   - `inference.element_solids` is a deep copy, because `Arc::unwrap_or_clone` clones while the engine still holds the `Arc` (`…/🪞️projection/🦀️.rs:37-44`).
   - The cache budget is 256 MiB (`📡️session/🦀️.rs:162`), half of the guest maximum. It is not a cause here.
3. `scene_over` (`S/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs:183`):
   - `mesh_entry` (line 98): solid -> `MeshData` (f32) -> pack `Value` -> `DslValue`. The first two are per solid; all `DslValue`s accumulate in `meshes` (~34 MB).
   - `to_json_string(&meshes)` (line 202) is `to_string(&from_dsl_value(&value.to_value()))` (`F/🔨️modules/🎒️pack/🔤️json/🎛️controlled-and-borrowed-bridge/🦀️.rs:8-10`). `to_value()` deep-clones the whole tree, `from_dsl_value` builds a third tree, `to_string` grows a `String` from empty (`✍️text-writer/🦀️.rs:64`).

   Live at the same moment (estimate):

   | Owner | MB |
   |---|---|
   | `meshes` `DslValue` tree | 34 |
   | `to_value()` clone | 34 |
   | pack `Value` tree | 34 |
   | output `String`, last doubling (16 MiB old + 32 MiB new) | 50 |
   | solids in inference + engine | 20 |
   | **total** | **~170** |

4. The finished `meshes_json` keeps capacity 32 MiB for ~21 MB of content.
5. `prepare_scene_pages` (`P/🪟️window/🦀️.rs:277`): `split_lanes` clones the whole scene (`F/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🌍️world3d/🦀️.rs:221`) and moves the strings out of the clone; `carrier_text` then `to_owned()`s each payload again (`…/📜️doc/🦀️.rs:87-92`). Meshes live: 33.5 (original, still borrowed) + 21 (clone) + 21 (copy) = ~76 MB, then ~55 MB.
6. Pages: the requested 128 KiB page is copied into `BuiltNode` text chunks; other segments are empty columns. The retained previous/next surface therefore holds only a page, not 21 MB. Negligible.
7. **Steps 3-6 run again for every one of the 161 page requests.** `PreparedScenePages` exists exactly to avoid this (docstring at `P/🪟️window/🦀️.rs:248`), and BIM does not use it: `render_over_with_resources` (world `:230`) calls `scene_surface_with_resources`, which prepares from scratch.

Same mesh once per window: no. Only the world window builds 3D meshes. Section and plan draw linework.

## Editor versus viewer

The world pipeline is **the same** in the viewer (`S/🖌️render/🧊️world/🦀️.rs:130-140`: `DslValue::Array(meshes)` -> same `to_json_string`). The viewer is therefore not safe, only lower.

What the editor has on top:
- 4 default windows (plan, world, section, schedule; `S/✏️editor/🎭️modes/✏️edit/🦀️.rs:25`) against 2 (world, plan).
- A paged section canvas scene, also re-rendered per page request.
- Panels (outliner, properties, diagnostics, library ...), schedule body.
- A retained plan static layer (`S/✏️editor/🧵️gestures/🦀️.rs:195`), gesture and tool caches.
- Command and mutation machinery, interaction topology, per-instance `kind_holding` lookups.

These mostly raise the baseline under the same transient. I could not size them from code.

## Proposed changes, ranked by benefit per risk

Savings are per render peak, estimates.

### 1. Write mesh JSON directly, no value trees. ~100-130 MB (at least ~70)

- `F/🔨️modules/🏗️mesh-engine/📋️model/🦀️.rs:399` (beside `From<MeshData>`): add `MeshData::write_json(&self, out: &mut String)`, same keys and order. Declare the lane in the mesh schema and keep the writer behind the framework JSON module.
- World window `:98`, `:185`, `:202` and `S/🖌️render/🧊️world/🦀️.rs:132-140`: build one `String::with_capacity(estimate from vertex and index counts)`, push `[`, then per solid `{"id":…,"data":` + `write_json` + `}`; drop each `MeshData` before the next. Put a shared helper in `S/🖌️render/🧊️world` so editor and viewer use one path. The structural (`:188`) and envelope (`:192`) overlay entries are appended the same way from their `DslValue`s.
- Saves: clone tree (34), pack tree (34), retained tree (34), doubling old block and slack (~28). Adds nothing but per-solid temporaries (< 2 MB).
- Risk: low to medium. One new writer; output must be byte-identical.
- Smaller fallback if the writer is not wanted: a by-reference `DslValue` writer in the pack JSON module, used at world `:202` and render `:140`. Removes clone and pack tree, ~68 MB, and helps every plugin that switches.

### 2. Print `f32` as `f32`. ~10 MB per live copy, ~20-30 MB in total

- In the writer of change 1, format positions, normals, colours as shortest `f32` (`0.82`, not `0.8199999928474426`).
- Scene drops from ~21 MB to ~10-13 MB (estimate), so every later copy, the page count (161 -> ~90) and the host side shrink too.
- Lossless for the renderer, which stores `Float32Array`. Verify with `Math.fround` equality.
- Risk: low. Changes pinned bytes; fix fixtures by hand.
- Alone (without change 1) it shortens only the output `String`, not the trees: ~15-20 MB.

### 3. Move, do not copy, in `split_lanes` / `prepare_scene_pages`. ~40 MB at that stage

- `world3d/🦀️.rs:220`: add an owned `into_lanes(self)` to `SceneDoc` that takes each lane with `mem::take`; `split_lanes(&self)` becomes `self.clone().into_lanes()`.
- `P/🪟️window/🦀️.rs:277-279` and `:303`: take the scene by value; for non-overlay lanes move `lane.payload` instead of `carrier_text(...).to_owned()`. Update callers (world `:231`, render viewer `:61`, section `:113`).
- Also `shrink_to_fit` is not needed once change 1 sizes the `String`.
- Saving: 76 MB -> ~21-34 MB live for the meshes lane. After change 1 this stage is the largest remaining, so it is what moves the peak then. Before change 1 it moves nothing, because step 3 is higher.
- Risk: low to medium (framework trait, all scene docs).

### 4. Prepare the scene pages once per window. Peak effect uncertain, time effect large

- `S/✏️editor/🧵️gestures/🦀️.rs:195,270`: next to `layers`, keep `BTreeMap<window, (SceneKey, Arc<PreparedScenePages<World3dScene>>)>` as `plan_layer` does; key = committed revision, window config, selection, hover, preview. Render with `scene_surface_from_pages`. Same in the viewer and for the section.
- 161 builds -> 1. Far less allocator churn, which is the likely source of some linear-memory growth (not measured).
- Cost: retains the lanes (~21 MB, ~11 MB after change 2). Do it after 1-3, and only with a test showing the peak does not rise. It is needed anyway for "systems MUST feel fast".
- Risk: medium (stale cache if the key misses an input).

### Below the 20 MB bar

- `element_solids: BTreeMap<String, Arc<ElementSolid>>`: ~10 MB. Wider refactor.
- Lower the 256 MiB inference cache budget: no saving for this model.

## Recommendation

Do 1 and 2 together (one writer), then 3. 1 alone clears the 2.7 MB overshoot many times over. Then 4 for the 53 s load.

## How a test proves it

Native test binary with `#[global_allocator] static HEAP: HeapWitness` (no BIM crate installs it today), inferred house model:

1. `let before = retained_heap_bytes_on_this_thread(); reset_heap_peak_on_this_thread();`
2. run `scene_over(..)` (and the viewer `scene(..)`), then `prepare_scene_pages`;
3. assert `peak_heap_bytes_on_this_thread() - before <= k * meshes_json.len() + slack`, with `k` about 2 after change 1 and 3. Today I expect roughly 8 to 12 natively.

Note: natively `DslValue` is 32 B (64-bit `Vec`), twice the wasm32 estimate, so assert ratios, not wasm byte figures.

Also:
- Parity: the new writer's output equals the old `to_json_string` output (change 1), and equals `serde_json` over `MeshData` as the third-party oracle. For change 2 compare numbers after casting to `f32`, plus a TypeScript `Math.fround` check on a shared JSON fixture.
- Change 3: allocator observation (`observe_heap_allocations_on_this_thread`) shows no request near the lane size during `prepare_scene_pages`.
- Change 4: count scene builds across all 161 page requests = 1.
- Final proof: browser acceptance of editor and viewer, with the guest line not emitted. To get real numbers, log `memory.size` before and after the first world render.
