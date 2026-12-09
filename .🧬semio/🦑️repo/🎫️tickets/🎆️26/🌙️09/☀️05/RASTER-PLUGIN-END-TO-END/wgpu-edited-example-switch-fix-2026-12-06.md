# WGPU edited example switch (status 2026-12-06)

Status: root cause NOT yet established; no fix made.

Read so far: wgpu shell-hit arm, dispatch funnel, Raster `set-active-example` handler (only refuses on a locked layer; an edited document is not refused), deferred-load pipeline in `queue_host_effects` / `poll_deferred_document_effects`.
No source branch refuses an edited-but-unlocked document, so the failure is likely downstream (typed-operation load publication or guest archive load after history exists) and needs execution to locate.

Added regression test `mounted_example_switch_replaces_a_document_edited_by_a_stroke` in
`editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs` (boot demo, PaintStroke, setActiveExample emblem-study, assert snapshot equals the study). It has NOT been run.

Blocker: `repo cargo` (CLI and MCP) fails before compiling: "Actual single evaluated immutable loader required" (sealed front door exit 75), from other agents' in-flight edits to repo tooling. Earlier attempt failed on a missing export `memorySafetyActiveV1`.
Next: rerun `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-mounted-tests mounted_example_switch`.

## Update after tooling was reported fixed

Reran `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-mounted-tests mounted_example_switch` (CLI and MCP, three attempts, about 4 to 11 minutes each including capacity waits).
Every attempt fails before compiling with `Internal error: Native Cargo owner preparation failed ... Preparation defining root differs from its owner` (`admitCargoPreparationObservationV1`, `🛠️preparation/🧾️custody/🟦️.ts:147`), a repo-tooling fault independent of the test.
`repo test-file` on the mounted entry reports "the repo tool of this machine cannot run (exit 2) ... managed tools rust ... not verified"; on the included boot-laws file it reports no Cargo test target.
A run on `semio-s-artifact-raster-raster-editor-tests` timed out at 170 s waiting for capacity.

Therefore still unverified: whether the mounted test passes, the WGPU shell-level reproduction, the root cause, and moving `active_example_id` assignment after load confirmation in `shell-hit` (not yet done).

## Update 20:40

Made the WGPU shell stop claiming the pick early: in `shell-hit/🦀️.rs` the `shell.example.*` arm now assigns `plugins.active_example_id` only after `dispatch_action(setActiveExample)` returned `Ok` (and only when a session exists), so a refused or failed dispatch no longer leaves the picker on the unloaded example. Not compiled or run yet.

The mounted test run (`repo cargo ... test -p semio-s-artifact-raster-raster-editor-mounted-tests mounted_example_switch`) was started at about 20:09 and only printed "Joined the identical build that is already queued or running" for 30 minutes (heavy capacity contention from other agents). Output goes to `🗑️generated/switch-test.txt` (ends with an `EXIT <code>` line). Root cause and the WGPU shell-level test remain open.
