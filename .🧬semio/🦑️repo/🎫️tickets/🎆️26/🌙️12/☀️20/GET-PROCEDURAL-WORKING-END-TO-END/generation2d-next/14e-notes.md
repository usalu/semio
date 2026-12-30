# 🔂️ 14e — page deadlines, retries and adapted tests

Apply after the whole `apply-all.sh` list (`14e-page-retries-and-tests.patch`, `patch -p1 -F0`). Verified: applies with no reject to a copy of the tree after the current list, `flow:` entries included; the edited Rust parses with `rustfmt`. **Nothing was compiled or run.** `apply-all.sh` was not edited.

## Behaviour
- A page request waits 5 s, is asked again twice (3 requests in all), then the drawing shows the reason (en, de) and "run the preview again to retry" (en, de). A settled evaluation and a repeated export ask again.
- Deadline = `DispatchAction flowEvalResolve` with `delay_ms`, armed by editor, viewer, export and both flow play app jobs. No timer of its own.
- A settled evaluation also resumes a half-read drawing (a chain lost with its window).
- A late page after giving up still shows the drawing; a doubled page asks nothing; a newer revision forgets the old read.
- Exports wait in a registry (`await_drawing_export` / `take_drawing_exports`) instead of a tag on the request chain, so one download per wait.
- The wgpu shell ignored `delay_ms` (every delayed action ran at once). It now holds delayed actions and wakes on the earliest. The headless MCP driver dispatches delayed hops only once nothing else is pending.

## New tests
- `🖍️drawing/📨️scene-pages/🧫️fixtures/📨️replies.json` (+ `🧬️.json`): 8 cases (all arrive, dropped, doubled, late, stale deadline, every request lost, late after giving up, newer revision).
- `dropped_doubled_and_late_replies_never_leave_a_drawing_reading` (scene-pages Rust; the flow play app's path).
- `every_reply_case_ends_without_a_drawing_left_reading` (preview-eval `📨️scene-replies`; editor, viewer, export path through `flowEvalResolve`).
- `📨️scene-pages/🧪️tests/📨️replies/🟦️.test.ts`: independent model over the same cases, Ajv schema check, and "every reader of the scene arms a deadline for its page requests" (source check of the five senders).

## Adapted tests (by name)
- `mounted_demo_viewer_evaluates_draws_and_closes`: Draw host is the registered bundle (serves `readScene`), delayed actions are not fired, new assertion that pages were read.
- `committed_demo_history_exports_current_svg_bytes`: same Draw host and delayed-action filter; assertions unchanged.
- `authored_text_graph_reaches_registered_preview_canvas`: admits `readScene`, delayed-action filter; assertions unchanged.

## Searched, not changed (by reading)
- `📤️svg-file/🧪️tests` (`export_command_offers_exactly_the_contract_formats`, `export_rides_the_bounded_retained_route_without_a_media_port`) and `👣️steps/🧪️tests` never run the export work: nothing in 14 changes them. 14's "export must receive pages first" is the mounted SVG law above.
- No preview-eval or flow law lists a settled hop's invocations for a graph with drawings (their demos are uncontributed).
- Viewer window law `published_evaluation_projects_a_portable_rectangle`: the unread rectangle still comes from its projection.

## Open
- No test for the wgpu delayed queue or the headless ordering.
- A deadline is lost if its window closes; the next settled evaluation resumes the read.
- The mounted text law's layer now comes from the scene, not the `readText` reply; whether it matches exactly needs the run.
- Run: `semio-os-flow-drawing`, preview-eval, the three composition laws, `bun test` on `📨️scene-pages/🧪️tests`, wgpu shell and MCP check.

## Second read (by another reader)
- **Fixed (behaviour):** the wgpu shell's drain did `mem::take` of the whole `DeferredActions`, so every delayed action was dropped on the next flush (no deadline ever fired). The drain now uses `take_ready()`, which leaves delayed ones waiting. Added `a_delayed_action_waits_until_due_and_survives_a_drain` to `wgpu-media-frames` (shell-tests-docs-3).
- Read for signatures and callers (scene pages, flow jobs, preview-eval, viewer, export, headless MCP driver, wake deadline, composition laws): nothing else found. `DispatchAction` with a delay has one handler in the wgpu shell and one in the headless driver.
- Edge, left as is: a fault answering an already replaced page request refuses the drawing until the next settled evaluation asks again.
- Verified again: applies with `-F0` after the list (without the in-progress `181-stepped-import-export`, which rejected on `🛟️direct-route.rs` at review time). Still nothing compiled or run.
- Later run: the whole list including `181*` applies, and 14e after it.
