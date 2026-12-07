# FEM 3D independent defects (2026-12-06)

Scope: the three 3D defects of `browser-failure-triage-2026-12-06.md` (gumball options, copy/paste, House example switch).
Evidence route: native vite (`native-fem-dev.sh serve3d`, existing published wasm, no wasm build) driven by headless Playwright probes in `matrix-v3/` (`gumopt-probe.mjs`, `gumopt2-probe.mjs`, `clip-probe.mjs`, `house-switch-probe.mjs`); logs under `🗑️generated/3d-defects-1206/` (delete when the ticket closes).

## 1. `3d.util.option-rotate` / `option-scale-axes` / `option-uniform-scale`

Not a product defect; the 3D gizmo renders and reacts to all five options. Root cause is two harness bugs in `matrix-v3` plus a load race.

Product path (verified by reading and by probe): `setTransformGumballFlag` -> `Fem3dGumballConfig::set_flag` -> window config -> `fem3d_selection_json` (`gumballConfig` with `moveAxes`, `movePlanes`, `rotate`, `scaleAxes`, `scaleUniform`, `scalePlanes:false`) -> `World3dHost` `SceneGumball` -> `UnifiedGumball` (three.js, `gumballHandleEnabled` per handle family). The browser renders the React/three gumball (scale cubes, rotate tori); the native wgpu host (`append_gumball_geometry`) draws only move axes, rotate rings and move planes and is not the browser path.

Fresh headless session, current wasm, Element selected, Transform armed:
- `gumopt-probe.mjs`: each of Rotate, Scale Axes, Uniform Scale off -> `data-selection-json.gumballConfig.<flag>=false` within 4 s, gizmo screenshot hash differs from the all-on hash, the Rotate off screenshot shows no rings (`gumopt/shots/off-Rotate.png` vs `0-start.png`).
- `gumopt2-probe.mjs` (the exact check sequence): all five `imageChanged=true` (changed after 108 to 142 ms).

Harness defects fixed:
1. `Ctx.changed(h0, fn, ms, clip)` was called as `changed(h0, gumClip, 15000)`: the clip landed in the unused `fn` slot, so the wait watched `modelClip` (x 320..790, y 60..920) instead of `gumClip` (x 0..800, y 60..780). A change in the bottom strip (view cube, y 780..920) or only in the left part (rotate rings, scale cubes at x < 320) returned or timed out on the wrong region, then `stable()` could settle on the pre-change image while the config round trip was still in flight (the loaded machine). Fixed in `matrix-v3/checks-core.mjs` (option test) and `matrix-v3/lib.mjs` (`handleOf`).
2. The option test captured `h0` with the pointer still hovering the picked element, so after toggling the hover highlight was gone and `h0 === h2` failed (`restored=false` in `gumopt2`). The check now hovers the checkbox before capturing `h0`.

Product pin added: `each_transform_option_reaches_the_host_gumball_config_under_its_own_key` in the 3D gumball unit tests (every option maps to its own key and only that key; `scalePlanes` stays false; the gumball stays armed).

## 2. `3d.clip.copy-paste`

Not reproducible in a fresh session: `clip-probe.mjs` copy (1.5 s, 0 console errors) then paste (effect after 1.4 s) adds one element (16 -> 17). 2D and 3D share the framework `EditorClipboardWork` (`📋️clipboard` in the plugin declaration crate); the 3D hooks (`fem3d_copy_fragment`, `fem3d_paste_operations`, `ArtifactEditor` impl in `🖥️play-app`) mirror 2D and have unit tests.

In the matrix the copy itself reports `console errors 0`; the `shell.documentTransfer.export-failed` line is the Export Document task of the preceding `io.export` checks failing with `plugin.command-stalled: command 393 ... stayed pending for 16384 turns`, logged inside the clip check window; the paste then waits behind the same wedged lane (`noteShellCommand` / `canvasPointerUp` held lane). That is the framework reactor command-ingress stall (other agent). No separate 3D clipboard defect found.

## 3. House example switch, 25 `runtime live cleanup faulted`

Not reproducible from a clean state: `house-switch-probe.mjs` (House, Demo, House, Demo, Concrete Forest, Demo, House, Demo, after a nodal-load edit) shows House effect after 18 to 21 s, Demo restore after 3 to 4 s, Concrete Forest 8 s, and 0 console errors in all 8 switches.

Mechanism of the 25 lines: `plugin_step_live_cleanup_cell` raises `plugin.internal.prior-outcome` once per `RUNTIME_LIVE_PRIOR_OUTCOME_LIMIT = 8` consecutive faulted live cleanup jobs and resets the counter, so 25 lines mean about 200 consecutive faulted jobs, i.e. a persistent per-turn maintenance fault (`CleanupTurn::OriginalFailure`/`Fault`), not one transient. In the matrix this occurs after the earlier command-ingress stalls in the same segment (`act.setResultDisplay`, `noteShellCommand` stall); the maintenance jobs of a wedged instance keep failing, the House load (151 s, store replacement) runs in that state, and the Demo restore waits 1002 s behind the held lane. Same wedge family as `vcs-read-slot-leak.md` (record 159 then 160 prior-outcome). Fix belongs to the command-ingress stall work.
