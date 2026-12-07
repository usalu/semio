# Puzzle 2D-Only Browser Module, Pointer 2026-12-05

Option 2 of `puzzle-component-carve-2026-12-04.md` is designed and staged as a generator, edit-only, nothing compiled or landed. Play's `puzzle-wasm` job keeps `@semio-tech/puzzle-wasm` (2D `BoardSession`) and now links only `semio-s-artifact-puzzle-2d-snapshot` on the browser target; 3D and 5D move into Storybook-only modules `@semio-tech/puzzle-3d-wasm` and `@semio-tech/puzzle-5d-wasm` that no Play job builds.

Notes, design, test list, risks and the post-release verification sequence (stage lock, tests, timed stage cargo and wasm-bindgen peaks, land):
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/PUZZLE-BROWSER-MODULES-PER-DIMENSION/puzzle-2d-module-2026-12-05.md`

Generator (dry run passes: 37 files, 23 edited): `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/PUZZLE-BROWSER-MODULES-PER-DIMENSION/puzzle-modules-stage.py`. Run it only after the Play release finishes (it needs `repo land checkout`).
