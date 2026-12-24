# 🔍️ Robustness and speed audit of the live CAD Rust code (2026-12-24)

Short names follow the brief: `T` ticket, `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, `ANY` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`, `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`. Paths below are relative to the repo root `/Users/ueli/Documents/semio`. `E` = `ANY/✏️editor`, `I` = `E/⚙️engine/🕹️interaction`.

**Method and limits.** Everything here was read, not run. I did not compile, test, benchmark or measure. Cost figures are estimates from reading the code and are marked as such. Claims marked *assumed* were not traced to the end.

**Scope gap.** The brief names "the four Rust extensions". I could not identify four Rust crates with that name in `CAD`. `CAD/🏷️attribute-spec` has no Rust code at all, only `🧬️schema/🔣️.json` and a fixture, and nothing in the tree references it from Rust. I audited the live paths instead: the editor's engagement commands, the interaction engine, the spatial index, the render path, the import path, and the BREP calls they make. If the four extensions are a specific set, the coordinator should name them and I will audit those.

---

## Ranking

| # | Sev | Size | Kind | Finding |
|---|-----|------|------|---------|
| 1 | Critical (speed) | M | per move, per render | `CadPlayView::of` recomposes all four panes on every body render; each compose re-decodes objects, scans breps quadratically and re-tessellates owned breps |
| 2 | High (speed) | S | per move | Engagement session JSON is decoded and re-encoded on every pointer move, and each move writes a new transient |
| 3 | High (robustness) | M | pane load/commit | A pane whose model child fails to decode is silently treated as empty or as genesis |
| 4 | High (speed) | M | any object edit | Mesh lane has no per-object cache; a miss re-tessellates every object, and primitive objects re-import the whole geometry per object |
| 5 | High (robustness) | S | file pick | Invariant `expect`s in the picked-import job run inside the wasm guest; any broken ordering panics and kills the editor |
| 6 | Medium (speed) | M | per click, per tool pick | Whole-scene clones and whole-pane model clones on each click; `CommitScene::object(id)` is a linear scan used inside per-id loops |
| 7 | Medium (speed) | M | commit | `authored()` imports the whole geometry into a new kernel for each selected object |
| 8 | Medium (speed) | M | import | Synchronous unbounded import steps; DWG layer loop is O(layers × entities); no progress or cancel on these paths |
| 9 | Medium (speed) | M | commit on click | Commit runs synchronously inside the click handler with no yield, progress or cancel |
| 10 | Medium (speed) | M | per event | Spatial index `wide` list is walked fully by every query |
| 11 | Medium (speed) | S | fallback | `cad_attach_scene` rebuilds the index on every event when the revision lookup errs |
| 12 | Low (speed) | S | per render | `validate_cad_computer_contributions` parses the contributions JSON on every render; pointer axis is computed twice per event |
| 13 | Low (robustness) | S | host query | Zero plan-length host gives NaN in `footprint_gap`, which passes the tolerance check |
| 14 | Low (robustness) | S | interaction call | Unknown callee id is ignored silently after the state has already advanced |
| 15 | Low (robustness) | S | interaction call | Interaction call frames have no cap across events |
| 16 | Low (robustness) | S | import admission | `unreachable!` in `CadImportFormat::row` (static table invariant) |

---

## Findings in detail

### 1. Full four-pane recompose on every body render (Critical, speed, M)

- **Where:** `E/🧰️kit/🦀️.rs:273-275` (`CadPlayView::of` calls `CadComposedPanes::compose`). Called from `E/🦀️.rs:224-225` (`render_body`). Composition: `ANY/🚪️io/🗺️geometry-import/🦀️.rs:349-420` (`CadComposedPane::compose`, `compose_from`, `CadComposedPanes::compose`).
- **Trigger:** A pointer move changes the transient (finding 2), which triggers a render. The mesh-lane comment in `E/🎭️modes/✏️edit/🦀️.rs` (≈line 137) says a hover renders all four panes, so up to four body renders per move. Each render calls `compose` for all four panes, so up to 16 pane composes per move. The render count is taken from that comment and not traced.
- **Consequence, by reading:**
  - `compose_from` calls `objects_from_model_snapshot(&content)`, which decodes every element of the pane, and `cad_scene_pane_objects(...).to_vec()`, which clones the genesis objects.
  - Line 376: `snapshot.breps.iter().filter(|child| objects.iter().any(|object| object.solid_handle == …))` is O(B × N) per pane, where B is the number of brep children.
  - Lines 378-395: for each bound brep it decodes the brep through `topology(...)` and runs `mesh_from_owned_brep` to tessellate it. Every render tessellates every owned solid again.
  - Estimate, unmeasured: at N = 1,000 objects this is some milliseconds per compose and many milliseconds per move. At N = 10,000 with B ≈ N, the bound scan alone is about 10⁸ string comparisons per compose, and the tessellation runs 10⁴ times per compose. That breaks "immediate".
- **Fix:** Compose once per (snapshot id, pane child revisions) and cache the result, the same way `scene_index` is cached in `I/🔎️index`. Build a `HashSet` of solid handles for the bound test. Tessellate each owned brep once per brep revision and keep the mesh in the cache. Pass the cached composition into `CadPlayView::of`.

### 2. Session JSON round trip on every pointer move (High, speed, S)

- **Where:** `E/🧰️kit/🦀️.rs:196-206` (`cad_runtime_from` decodes `engagement_session_json`), `:230-238` (`cad_transient_from_runtime` encodes the session with `json_string_of`), `:373-379` (`publish_engagement`, which compares the encoded transient with `!=` and sets `next_window_transient`). `E/🎮️commands/🤝️engagement/🦀️.rs:224-246` (`WorldPointerMove::handle` calls `runtime_of` through the caller, then `apply_event`, then `engagement_emit` → `publish_engagement`).
- **Trigger:** Every `world-pointer-move` while an engagement session is active.
- **Consequence:** Each move parses the whole session JSON (`frames`, `context`, `last_response`), encodes it again, and compares the two strings. The pointer context changes on each move, so a new transient is written and the window is dirtied. The cost grows with session size, and the write path is the one that triggers a re-render (finding 1).
- **Fix:** Keep the live session in a per-window cache keyed by the transient revision, so decoding happens once per change of transient and not once per move. Persist the session JSON only on commit or on a throttled timer (for example, the last state of each 100 ms window). Keep the pointer position out of the persisted transient, since it is per-frame.

### 3. Pane decode failure silently treated as an empty pane (High, robustness, M)

- **Where:** `E/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs:135-155` (`cad_pane_models`: `typed_read::<SemioModelSnapshot>(...).ok()?` drops the pane). `ANY/🚪️io/🗺️geometry-import/🦀️.rs:349-362` (`CadComposedPane::compose`: `.ok()` on the model read, then falls back to genesis, which is a different model). Also `E/🧰️kit/🦀️.rs:835-837` (`Err(_)` on revision, see finding 11).
- **Trigger:** A pane child that fails to decode. That can happen with a newer-schema child from a peer, or with a corrupt file.
- **Consequence:** The pane is read as empty (`cad_pane_models`) or as the bundled genesis (`compose`). The next commit then builds tool entries against that view. Whether the transform tool then overwrites the stored child is *assumed*, not traced. If it does, this is silent data loss. The error should surface as a fault, not as an empty pane.
- **Fix:** Return a typed fault from both readers when a child is present but does not decode. Refuse commits to that pane until the child decodes. Keep genesis only for a child id that is genuinely absent.

### 4. No per-object mesh cache; primitive objects re-import the whole geometry (High, speed, M)

- **Where:** `E/🎭️modes/✏️edit/🦀️.rs:152-170` (`mesh_lane_objects_digest`, hashes every object on each render) and `:172-200` (`world_meshes_json_cached`: on a hit it returns `entry.json.clone()`, the full mesh JSON string, at line 184; a miss calls `world_meshes_json`). `ANY/🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs:66-86` (`meshes`: builds a `DslValue` tree for every mesh, then serialises the whole roster). `ANY/🧬️schema/💡️inferences/🖥️scene-compute/🦀️.rs:379-400` (`object_mesh_data`: `return mesh.clone()` for every owned mesh, line ≈382; for a primitive object it creates `cad_brep_kernel()` and calls `tessellate_object_mesh_from_host_snapshot`). `ANY/🧬️schema/📐️geometry/🦀️.rs:541-545` calls `import_geometry_handles(kernel, geometry)` on the whole geometry for each primitive object.
- **Trigger:** Any edit of an object in a pane, since the digest changes and the cache misses. Also any render where the digest is unchanged still pays the hashing and the full-string clone.
- **Consequence:**
  - One edit re-tessellates all N objects.
  - For primitive objects, the cost per object is O(geometry size), so the miss is O(N × geometry).
  - A hit still clones the full roster string, once per render.
- **Fix:** Cache the mesh per object id and a digest of that object's tessellation fields. Import the host geometry once per geometry revision and share the handles. Return the cached JSON as `Arc<str>` or write it into the output buffer, so a hit does not copy.

### 5. Invariant `expect`s in the picked-import job run in the guest (High, robustness, S)

- **Where:** `E/📂️picked-import-job/🦀️.rs:131` (`copy` expect), `:141` (`flat` expect), `:147` (`probe` expect), `:196` (`pane` expect), `:209` (`ready.take().expect("the file is read before its edit is decided")`).
- **Trigger:** A file pick. The job is driven by the host, with state moved across yields. If the host resumes or cancels the job in an order the state machine did not expect, one of these panics.
- **Consequence:** A panic in the wasm guest kills the editor, as the brief notes. The `ready` expect at line 209 is the most exposed. I read the branch structure and it looks like `ready` is set before `supplied` is tested, but I did not trace every resume path. Treat it as *assumed*.
- **Fix:** Replace each expect with `ok_or_else(|| invalid("…"))?`, the pattern already used at line 207 for the tool lookup. This turns a guest panic into a typed job failure.

### 6. Whole-scene and whole-model clones per click; linear id lookups (Medium, speed, M)

- **Where:** `E/🧰️kit/🦀️.rs:801-806` (`cad_commit_scene` clones all objects and the geometry: `state.objects.clone()`, `state.geometry(pane).cloned()`). Called from `E/🎮️commands/🤝️engagement/🦀️.rs:36-41` (`inject`, when ids are non-empty), `:161-` (`WorldPointerDown`), `:195-` (`WorldToolPick`), and the engagement submit path. `E/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs:135-155` (`cad_pane_models` clones all four `SemioModelSnapshot`s on every click). `I/🧲️scene/🦀️.rs:169-171` (`CommitScene::object(id)` is a linear `find`). That scan is then used inside per-id loops: `selection_record` (`I/🦀️.rs` around `selection_record`), `solid_operands` (`scene/🦀️.rs:246-258`), `wires` (`scene/🦀️.rs:218-227`).
- **Trigger:** Each click or tool pick. The per-id loops run once per selected id.
- **Consequence:** Estimate, unmeasured: at 10,000 objects a click clones several megabytes and does O(k × N) lookups with k selected ids. Not a per-move cost, but it is on the click path.
- **Fix:** Build an id → index map once per `CommitScene` (or per scene revision, next to the scene index). Share the composed scene between `inject` and the commit in the same handler, so one click composes once instead of 2 to 3 times.

### 7. `authored()` imports the whole geometry per object (Medium, speed, S)

- **Where:** `I/🔄️transforms/🦀️.rs` around lines 113-118 (`authored`: `import_geometry_handles(&mut Brep::new(), geometry)` for each object with primitives and no owned handle). Called per selected object from the rotate, reflect and shear commits.
- **Trigger:** Commit of a transform (rotate, mirror, shear) over an object that has primitives and no owned handle.
- **Consequence:** O(selection × geometry) per commit, with a fresh kernel each time.
- **Fix:** Import the geometry once per commit into one kernel and pass the handle map to `authored` and `local_shapes`.

### 8. Import is synchronous with no progress or cancel; DWG loop is quadratic (Medium, speed, M)

- **Where:** `BREP/⚙️engine/📦️mesh-io/🦀️.rs:647-649` (`import_obj` calls `drain(TriangleRead::obj(...))`, and `drain` calls `step(usize::MAX)`, so the whole file is one step). `ANY/🚪️io/🦀️.rs:626-` (`cad_working_scene_from_dwg`: for each layer it filters `drawing.entities` again, so the cost is O(layers × entities)). `ANY/🚪️io/🗺️geometry-import/🦀️.rs:14-18` (`cad_object_from_mesh` converts the mesh to OBJ text and parses it again, once per imported object).
- **Trigger:** Import of a large OBJ, mesh or DWG file. The admission gate caps the size (`CAD_IMPORT_MAXIMUM_BYTES`), but within that cap the work is one step.
- **Consequence:** The guest blocks for the whole decode with no progress and no cancel. The picked-import path already uses sliced steps, so this path is the exception. The DWG loop is quadratic in layers × entities.
- **Fix:** Route the mesh import through the same sliced job as the picked file. Bucket DWG entities by layer in one pass. Pass meshes directly to the kernel instead of round-tripping through OBJ text.

### 9. Commit runs synchronously inside the click (Medium, speed, M)

- **Where:** `E/🎮️commands/🤝️engagement/🦀️.rs:161-190` (`WorldPointerDown::handle` calls `try_commit_session_entries` inline when `click` returns true).
- **Trigger:** A click that completes an operation (fuse, measure, construct).
- **Consequence:** Cost is not measured. The handler runs to completion with no yield, no progress and no cancel, so a heavy operation blocks the frame. The brief requires progress and cancellation for expensive operations.
- **Fix:** Turn the commit into a job with progress, in the same way as the import job.

### 10. Spatial index `wide` list is walked fully by every query (Medium, speed, M)

- **Where:** `I/🔎️index/🦀️.rs:307-320` (`insert` sends any item that spans more than `MAXIMUM_CELLS` = 64 cells into `wide`). `:347-368` (`near` always walks `self.wide` before the grid cells).
- **Trigger:** Long or diagonal elements. A 100 m wall spans about 200 cells, so it goes into `wide`. Any diagonal edge or host with a bounding box above 64 cells does the same.
- **Consequence:** Each snap or host query costs O(W), where W is the number of wide items, and a pointer move issues several queries. W grows with the scene, not with the viewport.
- **Fix:** Use a second level of coarse cells for wide items, or an R-tree or BVH, so that a query touches only the cells under the cursor.

### 11. Index rebuilt on every event when the revision lookup errs (Medium, speed, S)

- **Where:** `E/🧰️kit/🦀️.rs:827-843` (`cad_attach_scene`: `Err(_) => SceneIndex::build(&cad_commit_scene(...))`).
- **Trigger:** `children.revision(...)` returning an error. The error branch is the only path that bypasses the cache.
- **Consequence:** If that error is common, every pointer move rebuilds the full scene index (O(N) with hashing) and clones the scene. I did not find when `revision` errs; *assumed* rare.
- **Fix:** Fall back to a cache keyed by the snapshot id and pane digest, not by a fresh build. Or make the error impossible on this path.

### 12. Small per-render and per-event costs (Low, speed, S)

- `E/🦀️.rs:225` calls `validate_cad_computer_contributions(&cfg.snapshot.contributions_json)` on every render, which parses the contributions JSON each time. Cache the parsed result by the JSON's hash.
- `I/🦀️.rs:633` and `:655` both call `pointer_axis` (`:684-694`) in the same event, and each call builds a `DefinitionPass`. Compute the axis once per event.
- `I/🦀️.rs:190-193` (`Compiled::guard`) builds a `DefinitionPass` for each guard evaluation, which allocates one `OnceCell` per definition.

### 13. NaN from a zero plan-length host (Low, robustness, S)

- **Where:** `I/🔎️index/🦀️.rs:85-93` (`footprint_gap` divides by the planar length). `:336-341` (`host()` only rejects hosts whose 3D distance is ≤ EPSILON). `:412-440` (`host_ranked`).
- **Trigger:** A solid whose host axis has zero length in plan but a non-zero height difference, queried with `by: footprint`.
- **Consequence:** The planar length is 0, so `cos` and `sin` are NaN and `footprint_gap` returns NaN. The check `away > tolerance + EPSILON` is false for NaN, so the host is accepted with a NaN distance and can win the ranking or hide a real host.
- **Fix:** Test the planar length in `host()` against EPSILON, and reject NaN distances in `host_ranked`.

### 14. Unknown callee silently ignored after the state has moved (Low, robustness, S)

- **Where:** `I/🦀️.rs:637-649` (`apply_event_compiled`). The target state is set at 637-639, then the call at 643 runs only when `start_session(interaction)` returns `Some`.
- **Trigger:** A spec that names an interaction id that does not exist. Specs are compiled in, so this is a spec error and the test `every_interaction_asset_on_disk_parses_as_interaction_spec` covers the parse, not the reference.
- **Consequence:** The session reaches the target state without running the call. The effects of the transition have already been applied, so the session is half changed.
- **Fix:** Check that every `InteractionCall` names a known interaction when the specs are parsed. Make an unknown name a parse error.

### 15. Call frames have no cap across events (Low, robustness, S)

- **Where:** `I/🦀️.rs:645-649` pushes a frame per call. `apply_event_compiled` bounds recursion per event at depth 8 (`:606`), but nothing caps `frames` across events.
- **Trigger:** A cyclic call graph in a spec, where each event re-enters the cycle without returning. Specs are compiled in, so this is trusted input.
- **Consequence:** The frame stack grows by up to 8 per event.
- **Fix:** Cap `frames` (for example at 32) and refuse the call beyond the cap.

### 16. `unreachable!` in import-format row lookup (Low, robustness, S)

- **Where:** `ANY/🚪️io/🛡️import-admission/🦀️.rs:75`.
- **Trigger:** Only if the static `CAD_FORMATS` table changes so that an import format no longer has an import row.
- **Consequence:** A panic in the guest. Covered by the static table, not reachable from user input.
- **Fix:** Return an error and make the table invariant a test.

---

## Checked and found safe (read, not exhaustive)

- **Interaction specs and the expression evaluator** (`CAD/🎬️interaction-spec/🧮️evaluate/🦀️.rs`, `🔖️definitions/🦀️.rs`). The non-test code has no `unwrap`, `expect` or `panic`. Paths resolve with `.get`, non-finite results become `Null`, and `plan_centroid` returns `None` for zero area. Function arity is checked at `:447`. Definitions are index-ordered at decode time, so cycles cannot exist. `parse_interaction_spec` is called only from `parsed_specs()`, which reads compiled-in assets, so the evaluator is not reachable with user-authored expressions. `SEQUENCE_LIMIT` and `SAMPLE_LIMIT` bound the list and spline work.
- **Spatial index loops:** `wires()` walks a BFS with `grouped` flags and a `walked` set, so both loops terminate. `insert` and `near` cap the grid walk. `closest` guards zero length.
- **OBJ import into the kernel** (`BREP/⚙️engine/📦️mesh-io/📥️triangle-read/🦀️.rs:236-238`): indices are range-checked with `.get` and `ok_or_else`. The weld index arithmetic at `BREP/…/🧲️weld/🦀️.rs:221-224` is guarded by `item % 3 == 2`.
- **Import size and memory** are checked before decode (`import-admission`, `cad_import_memory_admits`). The sniff reads are bounded by `CAD_IMPORT_SNIFF_BYTES`.
- **Geometry-import builder** (`ANY/🚪️io/🗺️geometry-import/🦀️.rs:196-228`): the `unwrap`s are guarded by the `model.is_none()` branch and by `ready()`.
- **Mesh-to-triangle strip** (`ANY/🧬️schema/📐️geometry/🦀️.rs:564-575`) indexes kernel output only, not imported meshes.
- **Config expects** (`E/🎚️config/🦀️.rs:110,294`, `E/👥️presence/🦀️.rs`, `E/🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs:47,168`, `E/📣️fault-notices/🦀️.rs:58`): each looks up the enum's own keyword, not input data.
- **Engagement and pointer path has no BREP call.** The pointer move runs `cad_attach_scene` (cache hit), `apply_event` and the spatial index only.

---

## Unverified or open

- Whether the host re-renders the window on every transient change (finding 1 and 2 assume it, from the code comments).
- Whether the transform tool overwrites a stored pane child when the pane is read as empty (finding 3).
- Whether `ready` is always set before the `supplied` branch in the picked job (finding 5).
- How often `children.revision` errs (finding 11).
- Costs are estimates by reading. Nothing was measured, and nothing was compiled or run.
- The "four Rust extensions" were not identified (see scope gap above).

## Recommended order

1. Finding 1 (cache the composed panes, tessellate once per brep) and finding 2 (per-window session cache). Together they remove most of the per-move cost.
2. Finding 5 (replace expects in the picked job) and finding 3 (surface decode failures). Both are small and remove crash and silent-loss risks.
3. Finding 4 (per-object mesh cache) and finding 6 (id map and shared composed scene per click).
4. The rest, in rank order.
