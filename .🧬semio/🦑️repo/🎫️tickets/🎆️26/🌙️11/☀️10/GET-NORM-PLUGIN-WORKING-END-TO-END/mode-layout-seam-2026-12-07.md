# Mode-aware handcrafted layouts: shell seam (2026-12-07)

## Problem
`ShellLayoutRequest` carried no mode, so every resize, modality or selection answered with the default mode's layout. A mode switch never asked the hook, and DIN/VDI/ISO apps were ignored by the hook (variant list was en1990..en1999 only).

## Changes
Framework (`🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/📱️shell-hooks`):
- `ShellLayoutRequest.mode_id: String`; new `ShellHookCause::Mode`. Schema-first: `🧬️schema/🛰️.proto` (`mode_id = 7`, `SHELL_HOOK_CAUSE_MODE = 4`) and TS twin `🧬️schema/🟦️.ts` (`modeId`, `"mode"`). No other TS producer/consumer exists.
- `ShellHookTracker::observe(signal, has_selection, mode_id)` (no longer `Copy`); cause order: start, resize, inputModality, mode, selection.
- `ShellHookDriver::note_mode(mode_id)` + field `mode_id`; `observe` stamps it on the request.
- Shell: `⚓️dock/🧩️session-and-topology/🦀️.rs::observe_device_hooks` feeds `note_mode(active_mode_id or default_mode_id)` each frame, so navbar, chord (`apply_mode_step`) and boot-mode switches all ask the hook on the next frame plan.
- Fixture: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎭️mode-layout/🔣️.json` (next to the platform-prefs fixture; the crate source boundary allows 32 files) (wire text, observation rows, layout rows).

Norm (`✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface`):
- `workspace_layout_choice(variant, viewer, mode, device)`; unknown/empty mode keeps the default mode; id stays `<variant>-<mode>-<device>`. `register_workspace(viewer, &workspace)` unchanged (keyed by viewer, variant).
- `Workspace::resolved_mode_id`, `Workspace::app_disagreement(viewer, default_mode_id, modes, named_layouts)` (law: mode defs, default mode, named layouts and the hook answer agree), `registered_workspace_variant`, `registered_workspace_variant_of_window`.
- `NormShellHooks::choose_layout` passes `request.mode_id`; `variant_of`/`variant_of_window` also accept registered variants (din4108, din16798, din18599, iso16757, vdi3805).

## Registration in production
`NormShellHooks` is installed by the five hub compositions (`🌎️hub/🧩️compositions/📕️norm/**`, `.shell_hooks(...)`), which also call every `create_*_app()`/`create_*_viewer()` while `plugin()` assembles. So the single call, documented in the module docstring of `🖐️handcrafted-workspace/🦀️.rs`, belongs at the top of each create function:

    let workspace = <crate>::workspace(viewer);
    semio_s_plugin_norm_app_surface::register_workspace(viewer, &workspace);
    // builder: .mode_defs(workspace.mode_definitions()).default_mode_id(workspace.default_mode_id()).default_layout(workspace.default_layout()).named_layouts(workspace.named_layouts())

(editor `viewer=false`, viewer `true`.) Streams already doing this: en1990, en1992 (both), en1995, en1993 editor, din4108, din18599, en1997, iso16757. Each stream test should add:
`assert_eq!(workspace.app_disagreement(viewer, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);`

## Required follow-up in artifact crates (not edited by me)
`workspace_layout_choice` gained the mode argument; three tests must pass `""` (default mode) or a mode id before `device`:
- en1992 viewer `🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs:44`
- en1992 editor `🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs:55`
- en1993 editor `🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs:56`

## Tests
Framework: tracker (mode cause), driver (mode switch asks the hook, resize/modality/selection keep mode), wire spelling, fixture rows. Norm: `workspace` tests (mode-follow, unknown mode, variants), `shell-hooks` tests module `modes` (hook per mode/device, driver mode switch, `app_disagreement`). Results below.
