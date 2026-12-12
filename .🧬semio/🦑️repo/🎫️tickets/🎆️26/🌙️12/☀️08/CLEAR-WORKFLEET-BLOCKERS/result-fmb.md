# Lane FMB result (12/12 ~00:20)

## Done
- Root cause of `select` 119 turns / 93 reserved turns: every framework interaction verb (`INTERACTION_ACTION_IDS`) still spawned a reserved job plus commit queue in `dispatch_framework_reserved_action`. The 12/10 inline interaction route (GET-FEM `fem-inline-one-shot-2026-12-10.md` item 3 + round 2) was absent from the tree. Re-landed:
  - `🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`: new `dispatch_inline_interaction_action` (answered in the dispatch turn, no lease/job/commit; authors through its own admitted receipt under the turn's work loan, never the handed identity); interaction branch in `commit_framework_shared_host_route` removed; interaction check precedes the proof lookup.
  - `🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`: `dispatch_interaction_action`/`apply_interaction_verb` lose the permit (`host: bool`), docs updated.
  - `🕹️interaction/🧭️topology/🦀️.rs`: `INLINE_INTERACTION_MAX_DECODED_ITEMS` (4096), `INLINE_INTERACTION_MAX_OUTPUT_BYTES` (65536).
- Audit rows in my scope: view cache (`SurfaceContexts::view_cache`, `is_bound_to`, `advance_shared`) and the page-ingress law (`a_select_command_page_copies_a_bounded_amount_independent_of_the_mounted_surfaces`, hub fem) ARE in the tree (audit row 9 searched a different law name). `#[retire_owned(leaf)]` and `coalesce_cold` NOT re-landed: their own notes record no editor gain (no consumer / identical counts).

## Verified by (FMA's build of the shared tree, log `🗑️generated/fma/3d-c.log`; my own runs were memory-refused/cancelled)
3D `command_cost`: 5 pass / 4 fail. Now PASS: `an_interaction_verb_answers_in_its_dispatch_turn_without_a_job` (pick has 0 reserved turns), `a_command_after_the_first_admits...`, one-shot laws. The pick no longer fails its turn/host-turn/bytes ceilings.

## Not done (still red)
- `a_selection_pick_copies_no_document...`: only `select items grew with the document: 299 -> 349` (bound 344); the document-proportional part is per-pick topology/revalidation (`app_interaction_topology` clone, `build_full_interaction_topology`), not chased.
- `a_camera_commit...`: setCamera 25 settle turns (ceiling 20), 115 host turns (95): window-config store publication ladder (`window-config.preparing` 46 units, `window-config.refresh` 57 units, one unit per host turn via `single(...)` in `🧾️typed-operations/.../📬️typed-operation-unit/🦀️.rs` ~l.231 and `advance_mounted_window_config_refresh`). Fix direction: chain the WindowConfig publication/refresh units inside one turn like the Artifact/Config/Draft `store_unit_run` path. Not done.
- `command_cost_profile_3d` and `a_single_entity_edit...` (addNode): settlement livelock "stopped after 4097 turns ... stage 18, grant maximum_items 18, close owner Begin" in 3d-c; addNode previously ran 84 turns, so this regression appeared with the concurrent chaining edits (FMA scope), not the interaction route.
- 2D command_cost (hover/pointer-down 104-105 vs 99, press bytes) not run: one runner at a time, builds were capacity-refused. The inline route also applies to 2D hover; re-measure.
- Ceilings not raised.

INSTALL REQUEST (FMB): runtime code (reserved-routes, interaction render) changed; include in next wasm/install after FMA/FMB re-verify.
