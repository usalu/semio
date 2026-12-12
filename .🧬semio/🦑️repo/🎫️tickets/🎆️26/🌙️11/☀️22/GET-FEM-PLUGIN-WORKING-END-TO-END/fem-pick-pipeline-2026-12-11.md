# FEM pick pipeline: per-phase profile, fixes, role switch root cause (2026-12-11)

Harness: `command_cost::` laws of both editors (native, lane `C:\t\pk`, deterministic retained-clone items/bytes and turns; wall times are debug-build indications only). New test-only attribution in the 2D `command-cost` test: `phase_of` groups the settle turns of a command by the operation stage its trace row names (`SEMIO_COMMAND_COST_TRACE`), `measure_render` prices one body render, `measure_pick` prices a whole pick (select away, press, renders). Scripts kept: `pk-test.sh`, `pk-check.sh`, `matrix-v3/pk-role-probe.mjs`.

## Finding 1: a 2D pick is ONE guest command, plus the refresh the pick declares

The reactor folds the `interactionSelect` effect of the press inline (`fold_inline_interaction_verbs`), so the host never sees a second command. What follows the press is the refresh of the bodies named by its scope. That scope was 2 canvases + 4 panels (`inspection`, `artifact`, `results-panel`, `framework.body.history`); `results-panel` and History read no selection.

## Finding 2: every canvas hover carried `Full`

`canvas-gesture::pointer_move` returned `Emit { effects: [interactionHover], ..Default::default() }`; `Emit::default()` is `UiDirtyScope::Full`, which absorbs the narrow scope the applied hover declares. Every pointer move over the canvas asked the shell to refresh every window, panel, utility and tool. The pick's first effect queues behind such a refresh pass. Fixed: `ui_scope: UiDirtyScope::None`.

## Per-phase profile of the 2D pick press (selection changes; native, items / turns)

| phase | turns | items | bytes | share of items |
| --- | --- | --- | --- | --- |
| admission (latest-wins ingress) | 1 | 26 | 10 182 | 3 % |
| reducer (worker steps, hit test, inline select) | 10 | 284 | 67 871 | 32 % (57 % of native wall) |
| publication preparation | 1 | 70 | 28 689 | 8 % |
| page presentation + acknowledgement | 2 | 133 | 54 396 | 15 % |
| retirement | 1 | 64 | 21 460 | 7 % |
| settle sweep | 1 | 57 | 12 577 | 6 % |
| total press | 16 (78 host) | 887 | 496 021 | |
| renders after the press (4 bodies rendered natively) | | 3 each | 0 | |

The 63 to 64 item turns (publication, retirement, page) are the interactive grant (64 items per turn) saturating: turns follow items. The typed-command floor (no-op hover: 783 items, 18 turns) is the same pipeline with an empty reducer; the framework verb `interactionSelect` costs 296 to 343 items. A fast path for typed operations that emit nothing but an effect is a framework change (not done here).

## Before / after (what changed)

| item | before | after |
| --- | --- | --- |
| hover scope | `Full` (every body, panel, utility, tool) | `None` (the applied hover declares its own narrow scope) |
| bodies a pick refreshes (2D and 3D) | 2 canvases + 4 panels | 2 canvases + Inspection + Artifact tree |
| press items / bytes / turns / host turns | 887 / 496 021 / 16 / 78 (unchanged: the guest command itself was not shortened) | same |
| command_cost ceilings | measured +15 to +60 % (camera host 130, select host 112, edit host 83) | measured +15 % |

Honest status: the guest pipeline of the press itself is NOT shortened; the remaining floor is framework-internal (typed-operation publication, page acknowledgement, retirement). The gains of this round are in what the shell asks the guest to do around a pick (no Full refresh per pointer move, two fewer body renders per pick). The browser effect has not been measured (needs the republished wasm).

## Laws (all new ones pass; both editor_app suites)

- `canvas-gesture::a_hover_move_asks_for_no_refresh_of_its_own` (unit; fails on the old `Default` carrier).
- 2D `command_cost::a_hover_move_costs_a_bounded_command_and_requests_no_full_refresh`.
- 2D `command_cost::a_pick_refreshes_only_the_bodies_that_read_a_selection_and_spends_each_phase_inside_its_ceiling` (scope bodies, press ceiling, per-phase turn/item ceilings at measured +15 %).
- 3D `command_cost::a_pick_refreshes_only_the_bodies_that_read_a_selection`.
- `semio-s-fem-app-surface` unit `the_interaction_scope_leaves_the_panels_that_read_no_selection_alone` (written; NOT run: that crate lives in the FEM host workspace, a separate cold build).
- New shared helper `semio_s_fem_app_surface::fem_interaction_scope`, used by both apps' `ArtifactEditor::interaction_scope` (a new path dependency `semio-framework` in that crate's manifest).

Ceilings now (turns / host turns / items / bytes), measured +15 %:

| law | 2D | 3D |
| --- | --- | --- |
| camera (measured 17 / 82 / 1080 / 921 520 and 17 / 82 / 1085 / 944 170) | 20 / 95 / 1245 / 1 060 000 | 20 / 95 / 1250 / 1 086 000 |
| select (measured 21 / 98 / 343 / 157 586 and 21 / 97 / 330 / 153 463) | 25 / 113 / 395 / 181 300 | 25 / 112 / 380 / 176 500 |
| document edit (measured 7 / 42 / 508 / 674 451) | 9 / 49 / 585 / 775 400 | 9 / 49 / 585 / 775 700 |
| pointer down (measured 18 / 86 / 887 / 496 021) | 21 / 99 / 1020 / 570 400 | |
| pointer up no-op | 21 / 99 / 871 / 554 400 | |

## Role switch: root cause, NOT fixed

`pk-role-probe.mjs` (3D, worker requests named) shows the role switch is not a guest command at all. It is an actor succession: `activate` of a fresh plugin component instance (module instantiate and first open, three serial guest turns: 593 + 335 + 575 ms and 524 + 350 + 553 ms in the two switches), then `startJob` (document archive transfer, 2 to 3 turns of 20 to 270 ms), `original-succession-result`, `dispose` of the predecessor, `stepJob`. TS side: `switchAppSession` (`ShellHost/🛫️spawned-session/🟠️switch-plugin-app`) creates the target app, reads the predecessor archive, loads it, attaches the document, retires the predecessor, then runs a full `refreshUi`. A single bounded command would need the viewer app to be created inside the already running guest instance and to share the document store instead of transferring an archive: a change of the surface-switch protocol (TS orchestration, actor succession in the framework), not a handler fix. No native role-switch law was added: the editor_app harness cannot mount a second app; the hub page-ingress fixture could, but needs the viewer descriptor, the archive read/load exports and a cold hub build.

## Other findings (not done)

- 3D `interactionSelect` is sent twice per pick by the shell in the earlier probe (`fem-pick-latency`); `World3dHost` pointer-up sends one; locating the second sender is a TS task.
- Each pick still pays a typed-operation floor of 783 items; the framework has no short path for empty typed emissions.

## Suites

- 3D `editor_app`: 131 passed, 0 failed.
- 2D `editor_app`: 154 passed, 1 failed: `model_window::the_model_body_draws_the_gumball_its_window_config_describes` (`layers json: Error("expected , or ]")` at `🧱️model/🧪️tests/🔬️unit:370`). Not caused by this work: it parses the model body layers that a peer is rewriting (uncommitted peer edits in `🧱️model/🖼️structure-and-live-layers` and its unit test and the model `🎚️config`); none of this report's files is on that path.
- The `semio-s-fem-app-surface` unit law was not run (separate FEM host workspace).

NOT READY: the 2D editor_app suite has one failing law in the peers' in-flight model-window layer work (not this change), the role switch is not fixed (actor succession, see above), and the guest press itself is not shortened.
