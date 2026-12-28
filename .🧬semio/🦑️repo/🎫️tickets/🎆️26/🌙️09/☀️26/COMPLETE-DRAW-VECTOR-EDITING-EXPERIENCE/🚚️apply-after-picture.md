# 🚚️ The one step after the running start

`python3 -I -B apply-after-picture.py --dry-run | --apply | --back [--root <folder>] [--group tool|site|batch00]`

| group | lists, in order | edits / files |
|---|---|---|
| tool | emitter-mount, component-reuse-driver, component-reuse-stages, playground-check | 18 / 4 |
| site | static-site, browser-store-lane, new-drawing, browser-store-library, -durability, -topbar, -session, after-picture-fixes, language-switch | 146 / 58 |
| batch00 | limit-refusal, history-room, history-room-gaps, history-room-open | 179 / 93 |

Static site build: set `VITE_S_BROWSER_STORE=1`.

## Seen on a copy of the tree (2026-12-24), with all three groups applied

- TypeScript (changed files and their importers, compiled against the unchanged tree): no new error, two gone.
- `ts-imports.py`: the same 42 findings as the unchanged tree.
- Rust: every changed file parses (`rustc -Zparse-crate-root-only`); nothing compiled.
- Playground check `draw react prototype`: exit 0; two more size warnings (`semio-os-store-engine-core` bytes, `…drawing-editor-commands` 28 of 32 files).
- Joint check (`check-all-plans.py`, with `after-picture-fixes` added): exit 0, no missed find.

## Found on the copy and repaired

- `emitter-mount` put the image mount into `ensureFreshDescriptorEmitterV1`, which the prerequisite test forbids. Now in its own function; 28 tests pass.
- `new-drawing` needs, on today's tree, the geometry crate declared in the draw crate manifest, and `openKeptDocumentRef` in the natural-scope test harness (43 of 44 tests failed). Both are in `after-picture-fixes`; 44 pass.

## Not proven

- The test files that fail in a copy fail the same way there without the lists (compared by pass and fail counts per file). Those failures, among them `stage-custody`, the driver-stages and most component-pass suites and `saved-state/canvas`, say nothing about the lists either way and need a run in the tree.
- Not run: tests that call Cargo, three component-pass files that may, 12 files the runner skips on this host, and `📇️registry/🧪️tests/🧩️composition` (its generate step does not start in a copy).
- Lock files: the copy warns that lock rows are out of date; a locked build may refuse until they are refreshed.
- `new-drawing` (12 open items), `static-site` (3) and `browser-store-lane`/`-library` are marked incomplete by their lists.
