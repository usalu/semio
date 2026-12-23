## Lowpoly editor audit (read-only)

Nothing was built or changed. Paths are relative to the subset root `S = /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. Ticket docs are under `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/`. Items marked "inference" are not confirmed by running code.

### Ranked findings

**1. High: unbounded brush radius hangs or overflows.** `✏️editor/🧭️view/🦀️.rs:224-226` accepts any finite `brushSize`. `🧬️schema/🧬️mutations/🖌️apply-paint-stroke/🦀️.rs:39` only checks radius > 0 and finite. `🧬️schema/🦀️.rs:230-231` loops over `(2r)²` pixels with i32 bounds. Input: `setUtilityParam brushSize=1e9`, then one `paintAt`. The loop never finishes, and for radii near i32::MAX `cy - r_i` overflows (debug panic, release wrap). Fix: clamp to the texture side in the invariant and in the param reader; use checked arithmetic.

**2. High: fill is synchronous, uncancellable, and refuses valid textures.** `✏️editor/🎮️commands/🖌️paint/🦀️.rs:49-60` materialises the layer, clones it, runs `flood_fill` (`🧬️schema/🦀️.rs:259-294`, unbounded traversal), then `pixel_runs_from_diff` (L314-331) over the full buffer. The same branch serves `paintAt`, `paintStroke` and `canvasPointerDown` in fill mode (`✏️editor/🦀️.rs:292`). The run cap is `🧵️retained-commands/🦀️.rs:19` and `📬️store-preparation/🦀️.rs:57`: 4,096 runs. `flood-kernel.md` shows a valid 256² comb needs 32,641, so the fill is refused after all the work. Fix: bounded cursor; cap = ceil(N/2) = 32,768 derived from the extent.

**3. High: every retained command is one synchronous step.** `🧵️retained-commands/🦀️.rs:351-353` returns extent 2, and `step` (L355-386) runs the whole reducer at L384. Cancellation is seen only between turns (`bounded-work.md` L5). The 7,500 contract at L107 is not honoured. Fix: staged, work-unit cursors per command.

**4. High: pointer move republishes the whole transient.** `✏️editor/🖌️session/🦀️.rs:362` `with_paint` clones the full mesh cache; L430 clones it again. `continue_stream` (L494) clones the whole stroke leaf each tick. `apply-paint-stroke/🦀️.rs:72-75` `then` copies every dab. `persist` (L629-630) re-encodes the leaf. The transient is published as a full `Snapshot` (L247). Per-move cost is O(total mesh bytes + stroke length), so it is quadratic over a stroke. Fix: keep mesh state out of the transient; append-only stroke; emit deltas.

**5. High: each render rebuilds everything.** `🕹️play-app/🦀️.rs:322` makes a fresh `LowpolyScratch` per body render, so the texture cache always misses. `session` L251-264 composites every layer, PNG-encodes and base64s every object; L53 clones the cache. L323 replays every open stroke over a cloned document (`session` L367-372), and each replay clones and diffs the full layer (`apply-paint-stroke` L59-68). This repeats for MAIN, UV and ARTIFACT (L55). `⚙️engine/🦀️.rs:108-119` `reload_meshes` rebuilds every object's half-edge mesh each time, and `try_build_doc` (`🧭️view` L73-75) clones the snapshot. Frame cost scales with total mesh and pixel count, not with what changed. Fix: revision-keyed document and texture caches; repaint only dirty bodies.

**6. High: each edit does a full clone chain.** `mesh_edit` (`session` L149-165) clones the snapshot and mesh map (L75, L153, L157), mesh state (L154, L158-159), then sync re-serialises and hashes the whole mesh (`⚙️engine` L127-130; `📸️snapshot` L130-136). Store prep validates the full snapshot twice (`📬️store-preparation` L89-96), and `apply` clones (`🔺️diff` L395). Topology edits store the whole mesh in `CreateMesh` (`🕸️create-mesh/🦀️.rs:22-23`) and again in its inverse. Fix: hash diffs; emit sparse topology.

**7. High: admission limits block whole documents.** `🧵️retained-commands` L122-131 refuses any snapshot with more than 64 objects or 8 layers per object, and L134 applies that to every command, camera included. `📬️store-preparation` L89-91 refuses every artifact mutation once the base exceeds 16 MiB. The byte count (L18-26) omits `mesh_state`, the largest per-object field, so the envelope is probably undercounted (inference). Fix: derive limits from the store's own accounting, per operation.

**8. High: multi-user conflicts (inference: no rebase for these).** Inverses write absolute values: `set-vertex-positions/↩️inverse/🦀️.rs:14-22` and the selection-motion inverse (L30-38) restore base positions; `apply-paint-stroke` inverse writes back old pixels; fill emits absolute bytes (`paint/🦀️.rs` L58). Undo or fill by one user overwrites another's later edit on the same vertices or pixels. Ids are local: `⚙️engine` L55 and L263-264, and duplicate (`🗑️object/🦀️.rs` L83-84), derive `obj-N` from the local snapshot, so two users can mint the same id. `create-object/↩️inverse` L11 then silently does nothing. Paint gestures store `base_revision` (`session` L282) but `resume` (L593-600) never compares it.

**9. High: failures are silent.** `session` L550-556 `lowpoly_tool_once` turns any failure into no edit (`.ok()?`). `session` L628 `persist` drops the gesture if its transaction is not Open. `⚙️engine` L444-447 returns an empty `MeshData` on any error, so export can write an empty mesh. `⚙️engine` L45 `let _ = mesh.unwrap_uv()` discards errors. `🧭️view` L67-69 and `add-primitive` L26 return `Emit::default()`. Fix: propagate Faults.

**10. Medium-high (inference): `delete_faces` loses data.** `⚙️engine` L278-312 rebuilds from face loops only, dropping seams, normal channels, per-face smooth flags and materials. L306 re-unwraps UVs, so painted layers likely misalign. Deleting every face calls `from_faces` with no loops; the result is unverified.

**11. Medium: deleting the active object retargets edits.** `🗑️object/🦀️.rs` L46-47 emits only `DeleteObject` and leaves `config.active_object_id` pointing at the deleted id. `🧭️view` L46-52 silently falls back to `objects.first()`. Stale selection ids after undo are passed raw (`⚙️engine` L161-173); the kernel errors are `Result`s, and I did not confirm they never panic.

**12. Medium: undo gap.** `set-vertex-positions/↩️inverse` L20 restores only channels already in base. A Normal channel created by the forward edit is not removed on undo (inference). The selection inverses use `unwrap_or_default` (L36-37), so a failed computation silently yields no undo.

**13. Medium: checkpoint policy mismatch.** `play-app` L214 passes `false`, but the factory declares `checkpoint_resume: true` (`retained-commands` L457). `fill-runtime-plan.md` L55 predicts restore refuses before any work (inference).

**14. Medium: quadratic merge and weak decoding.** `🔺️diff` L155 and L158 compare each row against every later row (O(V·M)). `🕸️mesh/🦀️.rs` L62-80 `into_mesh` checks names and seams but not topology indices, so a corrupt imported state reaches the kernel unchecked (inference; the kernel is outside S).

**15. Low: other panic and NaN notes.** `session` L41-44 turns NaN UVs into NaN, and sampling then reads index 0 silently. The `expect`s at `session` L113 and `store-preparation` L194 and L284 are guarded by preceding checks. `selection.rs` L646 indexes `state.vertices` unchecked; its callers filter first.

### Ticket status against source

- **bounded-work.md**: still open. The reducer is monolithic (L384), fill is not cooperative, and there is no paid fill workspace.
- **fill-runtime-plan.md**: still open. The 4,096 cap (`store-prep` L57), the stage-only LPC3 checkpoint (`retained` L392-423), the `false` flag (`play-app` L214), the materialise, clone and diff tick (`paint` L49-54), and all gesture entry points still reaching the old fill (`paint` L292).
- **flood-kernel.md**: the kernel exists in the framework (outside S) but is not integrated; the subset still calls the synchronous `flood_fill`.
- **lowpoly-texture-contract.md**: largely resolved in code. `🧬️schema/🎨️texture/🦀️.rs` L9-10 accepts only empty or 262,144 bytes; `ensure_all_paint_buffers` validates before replacing (engine L83-91); composite, flood and sample validate; stroke uses the fixed side. Still open: the published schema's `pixels` only uses `anyOf` (`🔣.json` L149-153), and the fixed-256 decision is implemented but not recorded as approved.
