# Retained WFC shared-runtime comparison

Read-only source comparison, 2026-12-28. Cut `150b2e7cf007243bb52422643073ca4c2c37b4b0a88ff85a8926ab087d1f1fc8`. Regular production `.rs`, `.ts`, `.tsx`, `.mjs`, `.json` and `.wgsl` files in the listed roots were hashed; tests, fixtures, symlinks, generated output and other roots were not included. Live files were checked for size and timestamp changes across each read; this is not an atomic tree snapshot.


## `🧰️framework/🔨️modules/🖱️ui/🎬️scene`

Cut 101, live 101, matching 101, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.

## `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution`

Cut 17, live 17, matching 17, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`

Cut 51, live 51, matching 51, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`

Cut 126, live 125, matching 125, changed 0, cut-only 1, live-only 0, unstable/unreadable 0.

Cut-only:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🚦️held-input/🟦️.ts`

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard`

Cut 5, live 5, matching 5, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.

## `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait`

Cut 1, live 1, matching 1, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.


## `🧰️framework/🔨️modules/🖼️canvas/🎬️scene`

Cut 16, live 16, matching 16, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.

## `🧰️framework/🔨️modules/🧵️job/⏱️context`

Cut 71, live 71, matching 71, changed 0, cut-only 0, live-only 0, unstable/unreadable 0.


## Interpretation

The eight selected roots had 387 byte-matching production files and one cut-only file at observation. The actual Canvas scene and Job context roots include the previously repaired scene target gate and overrun-budget owner; the WGPU execution root includes both previously repaired present leaves. The clipboard declaration and artifact-editor trait roots match. This does not verify dependencies outside these roots, generated outputs, toolchain inputs, or successful compilation.

The cut-only `🌐️World3dHost/🚦️held-input/🟦️.ts` exists in the retained cut, but was absent live when read. The unchanged live `World3dHost/🟦️.tsx:99` still imports that exact path. A fresh live browser build can therefore fail module resolution; the retained cut is not missing this leaf. The leaf holds and replays viewport pointer events during input barriers, so a substitution or omission also risks 3D interaction ordering. This source comparison does not prove a 3D runtime defect in the retained build. A separate owner was informed to check custody and repair the live tree; no source was changed in this audit. Actual production acceptance still requires the exact built receipt and browser journeys.
