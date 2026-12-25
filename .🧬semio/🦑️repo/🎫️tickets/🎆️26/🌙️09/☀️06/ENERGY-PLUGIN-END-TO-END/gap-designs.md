# Gap designs (read-only investigation, 2026-12-23)

Nothing was compiled or run. The code changes under other workers: re-read each file before editing.
(`📊️results/🔎️indexed` changed during this investigation; it now accepts the ledger that follows the ESF2 rows.)

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`,
`S` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`,
`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`,
`M` = `A/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model`.

Suggested order: 5 and 6 (small, energy only), 1, 2, 3, 4.

## 1. Time scrubbing that recolours the 3D surfaces

**Where the data already is.** `step_ledger_hour` (`S/🧪️sim/🔍️pipeline`) visits every face at each day close and holds
its cumulative `SurfaceEnergy`. `ledger_cursor` is the same index as `publication_entry`, so the same index as the
ESF2 row. Snapshots therefore go into the ledger, not into a new ESF2 section.

**Writer** (`S/🧾️results/📒️ledger`):
- `LedgerPlan.faces: u32` (surfaces + fenestrations).
- A block `faces × Period::Month.capacity(hours) × 4 × f32` with cumulative kWh
  `[conduction loss, conduction gain, solar transmitted, solar absorbed]`. Include it in `Ledger::extent` and `admit`.
  Put `faces` and the block offset in the free header bytes 48..56.
- `Ledger::record_face(face, [f64; 4])` writes slot `months_elapsed - 1`. Call it in the existing per-face loop next to
  `add_envelope`. It adds no job items.
- Readers beside `carrier_kwh`: `face_month_kwh(image_source, face, month) = cum[m] - cum[m-1]`, and
  `months(header)` for the labels (month numbers from the start date and the filled hours).
- Cost: 16 bytes per face and month (10 000 faces over a year: 1.9 MB, sent in the existing 64 KiB ranges).

**Reader** (`A/✏️editor/📊️results/🔎️indexed`):
- Extract the two-partition binary search in `color` into `row_of(id)`.
- `IndexedEnergyResults::month_view(month) -> MonthColors`: one pass over all faces and months gives min/max per field.
  Use one scale for all months, so that scrubbing compares months. 8 linear bands into `SURFACE_ENERGY_BANDS`
  (the whole-run view keeps its rank bands).
- `color(id)` reads `face_month_kwh` for `row_of(id)`. The caption gains the month name (en, de).

**View state** is ephemeral and local, per window: add `period: u32` (0 = whole run) to
`M/🫧️transient/EnergyModelWindowTransient` (struct, `artifact_retire_struct!`, `transient_root!` fields).
`session::idle` must keep it, as it keeps `height` and `base`. A period past the published months shows the last one.

**Control.** Window action `set-result-period { period }` in `M/🎬️actions`, handled in `A/✏️editor/🧵️gesture-reduce`
like `SetDrawHeight`. In `M/🦀️.rs`, `with_caption` also takes a `ui::slider(period).min(0).max(months).step(1)` with a
localized label and month value text (on-change args as in the inspector's slider, `📌️panels/🔍️inspection` ~line 177).
The slider is keyboard accessible. No autoplay at first. `render_indexed` takes the period and picks the colour source.

**Tests.** Extend the ledger fixture and `🐍️results-ledger-oracle.py` (SQLite) with per-face monthly cumulatives
(2 months, 2 faces). Rust: the reader's monthly values sum to the ESF2 row totals. TypeScript: the same fixture in
`📊️results/🧪️tests`. Window law: period 1 and 2 give different mesh colours; a period out of range clamps.

**Shared files:** ledger, pipeline (HVAC and results workers); `🔎️indexed`, `M/🦀️.rs`, gesture-reduce, `🖥️editor-impl`,
`🎮️commands`, `🎛️retained-commands` (3D editing and results workers).

## 2. Hover readout on charts

**Finding.** There is no tooltip on canvas shapes. `CanvasLayerRecord` (`R/📐️Canvas2dHost/🖍️layer-paint`) has no tip
field. Hover only draws a highlight ring (`hoverLocally`, `🗂️layers-session`), for selectable point and line layers
(`hitLayerAt`, `🎯️local-select`). Sending `canvasPointerMove` to the plugin would re-render the whole results body on
every move. So the host must do the readout, from data the chart publishes.

**Design (domain neutral):**
- Chart kit (`🧰️framework/.../🪟️window-kits/📈️chart/🦀️.rs`): `ChartView.sample_labels: Vec<String>`.
  `chart_layers_json` appends one record `{"role":"meta","hover":false,"readout":{top,bottom,stops:[{x,lines:[..]}]}}`
  with the already localized text (`number`, `decimal_comma`, series label). Stops: one per column; for lines one per
  envelope bucket (min and max when they differ), so the count is bounded by the plot width.
- React: new `R/📐️Canvas2dHost/🔎️readout/{🟦️.ts, 🟦️.tsx}`. Pure `readoutAt(readout, worldX) -> index`; an overlay
  with a crosshair and a box positioned through the camera, using theme tokens. In `📐️Canvas2dHost/🟦️.tsx` wire pointer
  move and leave. On a focused surface with a readout, Left/Right/Home/End step the stops before `keyboardCursor`
  gets them, `announceV1` speaks the lines, Escape closes.
- Native: the same `readout_at` in `R/📐️Canvas2dHost/🎯️targets/🧊️wgpu` and `R/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d`.
- Caller: `A/✏️editor/📊️results/📑️report` fills `sample_labels` (month, date and hour).

**Tests.** A neutral fixture (stops, pointer x, expected index) used by Rust and TypeScript; `d3-array` `bisector` as
the third-party oracle. Chart kit fixture with the meta record in both decimal styles. React mounted test: move shows
the box, arrows step it, leave hides it. Check the surface's size limit with the longest run.

**Shared files:** chart kit (results worker), `Canvas2dHost` and the wgpu canvas (all renderer work).

## 3. Bind an imported EPW file to `weatherLink`

**Finding.** No `kernel::Effect` creates an artifact or returns a new artifact id. `RequestFileOpen` only hands the
bytes to the guest. The shell's Open File (`openNaturalFile`, `R/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope`) does
create and keep the document (`keepProgramDocument`, which learns `parent_document_id`), then switches to the new
editor. `performShellOwnedTransferV1` passes no arguments. `applyLoadDocumentEffect` is unrelated.

**Design: arguments on the shell verb, no kernel or WIT change.**
- `openArtifactFile` accepts hidden args `bindAction` and `extensions` (the same pattern as `openExtensions`).
- `R/🏛️ShellHost/📨️program-invocation`: `performShellOwnedTransferV1(verb, transfer, args)`; pass the args from
  `🖱️shell-actions/🧭️input-funnel` and `🔎️command-bar`.
- `openNaturalFile(dropped?, bind?)`: the picker offers only `bind.extensions`. In `commit`, keep the document but do
  not publish or focus it; close its attachment (`closeDocumentRef`) and `destroyApp`. Then dispatch `bindAction` to the
  invoking session with `{ value: "<documentId>!<artifact coordinate>" }` (`ArtifactRef::to_uri` form,
  `artifactRefUri` in TypeScript; for EPW `…!s.stdio.epw@energyplus/*`). Capture the invoking session before the picker
  opens. If it is gone, keep the document and tell the user.
- `A/…/⚡️simulation/🦀️.rs`: `import_weather_action` declares both args; the tree item sends
  `bindAction = select-weather-file`, `extensions = .epw`. `select-weather-file` already validates the dialect and binds
  through `bind_weather_file` (undoable). Fix the now outdated hint in `🔀️file-transfer` `read_model` for `.epw`.
- Native wgpu shell (`🧭️natural-route.rs`): the same two args.

**Tests.** Neutral fixture `{args, pickedName, documentId} -> {published:false, dispatched:{action,value}}` run by the
TypeScript shell test and the Rust shell. Address round trip through `weather_link`. Cancel and refusal dispatch
nothing.

**To verify first:** that a run resolves a link to a locally kept document (today's "paste the address" path relies on it).

**Shared files:** `ShellHost`, `ShellHelpers` (all shell workers); simulation window (weather worker).

## 4. Doors and interior windows in gbXML import

**Finding: the engine supports neither.**
- `Fenestration` is glazing only. The window arm in `S/🌰️kernel/🧮️zone-balance` always uses outdoor air, sky and wind,
  whatever the host's boundary is. A window on an interzone surface would exchange heat with outdoors.
- There is no opaque subsurface. Precompute subtracts only window area from the host (`S/🧠️precompute`, ~line 383).
  An `shgc = 0` window as a door would drop exterior solar absorption and storage; do not do that.
- gbXML drops doors (`opening.skipped`) and every interior opening (`opening.interior-skipped`). epJSON line ~514 also
  treats `Door` specially. The IDF dictionary already knows `Door`.

**Doors (opaque subsurface):**
- Schema first: `Surface.base_surface_id: Option<EntityId>` (same zone, coplanar, inside the base ring).
  `Model::validate` and live problems check this; an interzone door pairs through `OutsideBoundary::Interzone`
  like any surface.
- Precompute: subtract the door area from the base's `area_m2`, as for windows; beam patches cut the door ring out.
  Conduction, storage and solar absorption then come from the normal surface path.
- gbXML: `NonSlidingDoor`, unglazed `SlidingDoor` become such a surface with the door's construction; interior ones as
  a mirrored pair. epJSON/IDF import and export map `Door`. 3D scene and `Building` treat them like apertures.
- Cost: the new field passes through `Surface` codecs, create/change mutations, diffs, proto, GraphQL, TypeScript,
  fixtures and the Python second implementation. This is the largest item here.

**Interior windows:**
- Model: one `Fenestration` on each surface of the pair (mirrored ring). Validation: interzone host requires the partner window.
- Kernel window arm: with an interzone host, replace the exterior boundary with the partner zone (interior glazing
  convection and linearised radiation to the partner window's inner face); no wind or sky.
- Transmitted solar through the interior pane: add a coverage finding `interzone-window-solar` (Approximated) first.
  Also report a window on an adiabatic host (today it exchanges with outdoors).

**Tests.** Engine: two zones with equal temperatures give zero flux through door and window; steady state matches
`UA·ΔT`, computed independently in Python. Area: net wall + door = gross. gbXML fixtures read by the existing Python
oracle. An EnergyPlus comparison is still missing (not installed).

**Shared files:** kernel, precompute, coverage (HVAC and validation workers), model schema and mutations (authoring),
gbXML, epJSON, IDF (import/export), scene (3D editing).

## 5. Cache the problems computation per document revision

`problems_section` (`A/✏️editor/📌️panels/🔍️inspection/🗂️entities`) calls `problems::problems(view)` and
`catalogue::coverage_findings` on every render of the unselected inspector.

- In `🔎️problems`: `problems_for(key, view) -> Arc<[Problem]>` with
  `key = (parent_document_id, canonical_base_revision, provisional_generation)`; a `static Mutex` LRU of 4 entries.
  `canonical_base_revision` is the store's content revision. `Problem` holds both languages, so locale is not in the key.
  No key (`doc.render_operation()` is `None`) means compute uncached.
- The same for coverage findings (locale in the key).
- Thread the key from `inspection_panel::render` (`🖥️editor-impl` passes `doc`).
- In `rules`, `ids(view, "materials" | "glazing_materials" | "gas_materials")` is rebuilt per construction: build the
  sets once in `Scan` (the `known` map). Line ~86 finds the host surface linearly per window: index it once.

**Tests.** Same key returns the same `Arc`; a changed revision or generation recomputes; output equals the uncached
function on the fixtures.

**Shared files:** problems, entities panel, inspector (authoring worker).

## 6. Gesture preview cost on large models

**Already good:** a pointer move dirties only the 3D window body (`quiet` in `🧵️gesture-reduce`).

**Cost per move (read, not measured; n = surfaces + windows):**
- `gesture_emit` builds `rows` and `Building` before knowing whether the gesture commits.
- `render_editing` runs `Building::of` again. It and `energy_model_scene_parts` call `model_fenestration_polygon`,
  which scans all surfaces and all windows per window: O(windows × n).
- `zone_hull_points` scans all surfaces per zone, then a convex hull: O(zones × surfaces).
- All mesh and instance JSON is rebuilt although only the preview and selection lanes change.
- `is_selected` and `grabbable` search vectors per entity.

**Changes, in this order:**
1. `S/🎬️scene`: build `HashMap<surface id, (surface, windows)>` and zone → surfaces once per scene;
   `model_fenestration_polygon` takes it. Selected and hovered ids as sets. `Building::of` uses the same index.
2. Cache `(meshes_json, instances_json)` keyed by document revision key (as in 5) + selection + hover + result
   publication + field + period. A move then only computes `engage`.
3. Cache `Building` by the revision key, shared by reduce and render.
4. Then measure. If refusal checks (`plan::draw_zone`, `dragged`) still dominate, test only zones whose bounding box
   meets the gesture's.

**Tests.** A generated model (for example 500 zones) with a count law: polygon placement is called once per window per
revision, and a second preview render builds no mesh. Scene output is byte-identical to the current fixtures; `trimesh`
or Python checks the hull as today. A bench through `repo` for move latency.

**Shared files:** `S/🎬️scene` (also the read-only viewer), `M/🦀️.rs`, gesture-reduce, `🏗️building` (3D editing worker);
`🔎️indexed` with item 1.
