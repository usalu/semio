# Paint mode, 24 December 2026

Not compiled, not seen in the browser. Run by the author: the mode-shared utility law (vitest) and `left-press-orbit.test.ts` (bun test). Everything else is source-checked only.

## Changes

- Shared paint tools: a utility whose `group` names a mode of the app is that mode's shared tool (`modeUtilityWrites` in `🛂️manifest/🪛️utilities/🌅️initial/🟦️.ts`, run by `ShellHost/🎮️focus-and-input`). Choosing or releasing it applies to every window offering it, entering the mode arms the last one (else the brush), leaving releases it. The guest is never told about utility switches or mode changes, so lowpoly cannot do this with `setActiveUtility` effects. The last tool is remembered in the page session only.
- Orbit in Paint mode: a left drag that starts off every instance orbits; one that starts on the model paints and no longer paints when it began off the model (`World3dHost`). The wgpu host is unchanged: there the left button never orbits.
- Group names: `group_label` on every lowpoly utility. The frozen framework lacked the field, so `frozen-sync.txt` now lists `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🧰️utilities-commands-and-tools` (its only difference was that field). It reaches the copy with a `check-full`, `wasm` or `SYNC=1` run.
- UV window: measures are the UV groups and the brush, eraser and fill settings; the option bar is vertex, edge, face, islands, checker, pixel snap, fit view. Fit view is `cameraView {view:"fitUv"}`; `uvFit` counts so the canvas sees a new framing.
- Layers: one blend-mode select; mode names lost their "Blend:" prefix.
- `joined_points` is public and takes `surface`.

## Tests added

`🔌️mounted/sequences.rs` (fast flat drag, `joined_points`, UV fit), `🔌️mounted/panels.rs` (every control named for every example in en and de, typed fields commit on blur, blend select), UV window option test. New dev-dependency of the editor package: `semio-ui-contract-validation`.

## Observed

`~/.lp/src` holds a newer `World3dHost/🟦️.tsx` (held input) than the live tree; a mirror replaces it with the live one.
