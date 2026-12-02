# House plan activation stall: static inspection

Observed by the browser run: archive ready 1727, history succeeds, the first post-load `bim-edit-plan` surface reaches worker admission and bridge wire admission, and its `reactor.poll(slice)` does not return. This inspection did not establish the active stack, measure node cost, or prove an infinite loop.

## Synchronous inference before plan rendering

`✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs:69` wraps the body dispatch in `with_view_inference` before selecting the plan branch. `🧬️schema/💡️inferences/🕸️model-graph/🧳️instance/🦀️.rs:72` calls `session.try_sync(doc.snapshot)` for both committed and preview paths before executing the render closure. `🧬️schema/💡️inferences/🕸️model-graph/📡️session/🦀️.rs:302` calls `complete`, whose `step_cold` uses `usize::MAX` fuel at line 347. Thus a cold graph update can perform all its node computations synchronously in one caller turn without yielding to reactor polling; this is a concrete per-poll work-budget gap, but not proof that this run is inside inference or that any node is infinite. Session reuse depends on the mounted instance and its current cached graph; the browser observation alone does not establish a cold cache.

The apparent stepped `Analysis` is not a drop-in repair: the original funded graph `step` and `finish` currently return unsupported-owner failures in the session implementation. A proper fix needs funded/resumable producers and publication and must preserve retained owner and cancellation rules.

## Synchronous plan scene construction

After inference, plan `render_over` (`✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:136`) clones the selected drawing linework, filters all regions, polylines and text, builds all records and framing, and calls `canvas_surface`. `🖌️render/🗺️plan/🦀️.rs:165` sorts and builds records; its flattening calls the geometry bulge routine. The latter clamps segments per arc to 65,536 (`🧰️framework/🔨️modules/📐️geometry/🌙️bulge/🦀️.rs:310`), so one arc is bounded but total work depends on input. `✏️editor/🧰️kit/🦀️.rs:224` clones the records and serializes the whole scene synchronously. These are plausible long-turn costs, not evidence that the House run reaches them or has pathological arcs.

## Next diagnostic and regression

Capture a paused worker stack or sampling profile during the outstanding poll. In particular distinguish `try_sync`/graph node evaluation from `render_over`/flattening/JSON serialization. If stack names are unavailable, narrowly instrument entry and exit of `with_view_inference`, graph node kind, `render_over`, and scene serialization, with linework counts; do not infer a cause from surface admission alone.

Once the active stage is known, exercise the actual House fixture on a cold mounted session. A meaningful regression should assert that each reactor turn returns within a bounded work budget and eventually publishes the expected plan, and that cancellation between turns works. If one graph node dominates, separately test incremental progress within that node, since merely limiting node count does not bound an individual node. If scene construction dominates, test large linework/arc inputs and incremental serialization with the same semantic scene output. Existing cold `Analysis` stepping tests can help verify graph semantics, but they do not prove funded original-turn scheduling or browser responsiveness. No build or live source edit was performed during this inspection.
