# Brief: bring lowpoly to a compiling, tested state

Goal: `check-full GOOD` in `T/🗑️generated/lane.txt`, then a successful browser build `wasm-*`, then the lowpoly tests. No new features. Work economically: read only what an error needs, no reports in between, no subagents, no reading of whole notes.

T = this ticket folder, E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. You own every lowpoly file and `🧰️framework/🔨️modules/🧊️3d/🥽️mesh`. Several agents were stopped in the middle of edits (texture size per object, layer panel, UV window, gizmo, core caches): where a half-finished feature breaks the build and is not finished in a few minutes, take it out cleanly, schema mirrors included, and list it in `T/green.md`.

Loop:
1. `T/check-loop.sh` runs the full check by itself after sources rest for 45 s and publishes `T/🗑️generated/check-latest.txt`. Wait for it with one background command that ends when `lane.txt` gets a new `check-full EXIT`; do not poll in short steps.
2. Fix all errors of that run at once, also the ones the compiler will find next in the same file. Framework errors outside lowpoly: fix small ones in live and in `~/.l/lp`, the frozen copy that is really built (only the folders in `T/frozen-sync.txt` are copied from live).
3. When libraries compile, start `T/build-component.sh wasm-4` in the background. `wasm-3` is already first in the lane and shows the browser-only errors of the state of 22:02.
4. Then tests, one crate per run, `T/lowpoly-native.sh <name> artifact test -p <crate>`: model, mutations, mut-geometry, mut-objects, mut-paint, engine, commands, editor, io, viewer; and `semio-framework-3d` in the workspace `🧰️framework`. Fix causes, never weaken a test.
Rules: `CLAUDE.md`; no git commands; compile only through the lane script; Bash in the background, never the Terminal panel; do not touch XLSX folders or processes.
Final reply: at most 150 words: state of check, browser build, tests with counts, what was taken out.
