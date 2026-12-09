# BIM Pointer Preview, Render and Transport (risks 5, 6, 8 of `tool-interactivity-audit.md`)

E = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## What changed

### 1. The preview is typed state, never text
- `E/🫧️transient`: `BimWindowTransient.preview` is a typed `Preview` (marks), no longer the JSON text of one. Schema first: `🧬️schema/🔣️.json`, `🟦️.ts`, `🛰️.proto`, `🔗️.graphql` carry the nested `BimPreview`/`BimMark`.
- `E/🖍️marks`: `Preview::to_text` and `from_text` are deleted. Nothing encodes or decodes a preview per move or per render.
- `E/🧵️gestures/🦀️.rs` `settle_taken`: compares the new preview with the window's current one structurally (`PartialEq`, early out on the first differing mark) and writes the transient only when it differs. The generation bumps only then.
- `E/🖥️play-app` `render_with_request_context` reads `transient::current(..).preview` as a value.
- Remaining encode: `window_transient_transfer!` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🦀️.rs:672-676`) sizes every published root with `to_json_string(transient).len()` for the ephemeral transfer admission. That is one JSON encode per published transient (previously a JSON-in-JSON string, now the plain value). Removing it needs a framework footprint estimator for `transient_root!`; it is not done here because it changes a macro every plugin uses.

### 2. Incremental plan render (cached static layer plus overlay)
- Framework check: the Canvas2d scene carries `layersJson` as one string, shipped as one lane (`framework.scene.canvas2d.layers`, `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`). There is no retained display list or second layer lane, and the host session re-reads the whole string. A framework overlay lane means a scene schema change pinned by fixtures on both sides (Rust and TS), so it is not done here; the plugin keeps the split on its side of that boundary.
- `E/🎭️modes/✏️edit/🪟️windows/🗺️plan`: `static_layer` builds the linework records once and keeps them encoded (`StaticLayer`, keyed by `LayerKey`: committed revision, shown view, options, worksets, selection, hover, utility, locale; the camera is deliberately no part of the key). `compose` splices the cached items and the freshly encoded overlay items into the layers JSON. `render_over` is now `static_layer` plus `compose`, so one code path serves both.
- `E/🧰️kit`: `canvas_surface_json` (layers already encoded); `canvas_surface` delegates to it.
- `E/🧵️gestures/🦀️.rs`: `GestureOwner` keeps one `(LayerKey, Arc<StaticLayer>)` per window and a `RenderCensus {built, reused}`; `plan_layer` is the cache entry point (a busy owner builds without keeping, a render never waits). The close ladder clears it.
- `E/🖥️play-app`: `plan_body` (public so a law can drive it). On a hit it skips `with_view_inference` completely, so a pointer-move render does no snapshot deep compare and no linework rebuild; it only builds the overlay (`overlay::plan_records`) and encodes it. The options switcher still reads the inference, but only for models that have option groups or worksets.
- Not done: section, sheet and world bodies still rebuild per render (they already take the typed preview). Their overlays are the same shape; the plan is the window authors draw in.
- Cost left per move on the render side: one memcpy of the static JSON into the new layers string, and the host's own JSON parse of the whole string (framework side).

### 3. Pointer transport
- Lane (`🧰️framework/.../Canvas2dHost/👆️pointer-lane/🟦️.ts`) already coalesced moves into one owed batch with at most one send in flight and sent `samples`/`worldSamples`. What was missing: a stalled batch past `maxBatch` (256) opened more owed batches, so a long stall queued stale moves. `createGestureSampleLaneV1` (`🏛️ShellHost/🎯️input-ledger`) gets an additive `overflow: "split" | "newest"` port (default `split`, so every other host is unchanged); the canvas lane uses `newest`: the batch keeps the newest 256 samples and the guest sees where the pointer is.
- Guest: `canvasPointerMove` declares `samples: Vec<[f64; 2]>` (same shape as the draw and layout commands). `gestures::run_trail` feeds the newest `TRAIL_MAXIMUM` (8) samples to the tool in order (`ToolSession::advance_path`), projects the preview once and writes the transient once. An absent `samples` is exactly the old single move.
- The lane's one-in-flight gate is kept on purpose: it is what makes batching and latest-wins possible without a second queue.

### 4. Budget and latency record
- Every gesture step is wrapped in `semio_framework_trace::StepTimer` under `bim.gesture.step.move|press|release|other` (`STEP_SITE_*`); `gestures::step_latency(site)` reads the p50/p95/p99 ring. The mounted-app law asserts the move site has samples.
- Declared budget: not changed. `bim_bounded_contract` (`E/🗃️io-and-retained-commands`) is one contract for all 115 tools (commits clone the snapshot), the interactive lane is 1 ms, and the step still starts with `with_inference` (deep snapshot compare, inference session, owned by the inference agent). Declaring 1 ms without a measured move on a large model would be a claim, not a fact. The latency record above is the evidence to set it from; the ignored release benchmark below asserts the 1 ms lane.

## Tests (written, NOT yet run: verification blocked by repo tooling)
Written:
- `E/🧵️gestures/🧪️tests/🔬️unit`: `the_preview_is_typed_state_that_equal_moves_share_and_a_default_one_shows_nothing`, `a_coalesced_batch_follows_every_sample_and_shows_what_the_last_one_shows`.
- `E/🧵️gestures/🧪️tests/🧷️app`: `a_move_batch_follows_every_coalesced_sample_and_each_move_paints_only_the_overlay` (document pack bytes unchanged, static prefix identical across two renders, move site has latency samples); ignored release benchmark `a_wall_rubber_band_move_fits_the_one_millisecond_interactive_lane_at_the_95th_percentile`.
- `E/🧪️tests/🔬️unit`: `a_pointer_move_re_renders_only_the_overlay_and_the_plan_layer_is_built_once_per_revision` (RenderCensus 1/0 then 1/2, rebuild on a revision change) and the extended bridge test (`canvasPointerMove` with `samples`).
- `E/🫧️transient/🧪️tests/🔬️unit`: typed preview busy/default and structural diff.
- `H/📐️Canvas2dHost/🧪️tests/🖱️gesture-sample-lane`: newest-wins overflow (300 queued moves keep the newest 256).

Blocker: every `repo cargo ... test --locked --manifest-path <crate>` dies in `build:source-admission` with `Cargo workspace path escapes repository: ../../.l/3f08/s/repo-N/<crate>/Cargo.toml` (logs `🗑️generated/perf-gest-test.log`, `perf-gest-test2.log`, `perf-bim-test*.log`), also when started from the model directory after the peer's heavy-cwd fix in `snapshot-lane-fix.md`. `repo test-file` for the TS test refuses with "File is outside the checkout". Nothing here is compile-verified. First things to check on a green build: `Locale: PartialEq + Clone` for `LayerKey`, the `Preview` serde casing against the hand-edited schema, borrow shapes in `plan_body`.
